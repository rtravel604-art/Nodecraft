mod ignore;
mod rules;

use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

type Result<T> = std::result::Result<T, &'static str>;
const MAX_LINE: usize = 16 * 1024;
const MAX_OBJECT: usize = 4 * 1024 * 1024;
const MAX_LIST: usize = 16 * 1024 * 1024;
const MAX_HISTORY: usize = 10_000;
const MAX_ENTRIES: usize = 100_000;
const MAX_BYTES: usize = 128 * 1024 * 1024;

fn git(args: &[&str], limit: usize) -> Result<Vec<u8>> {
    let mut child = Command::new("git")
        .args(args)
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .env("GIT_NO_LAZY_FETCH", "1")
        .env_remove("GIT_GRAFT_FILE")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "git-start")?;
    let read = child
        .stdout
        .take()
        .ok_or("git-output")
        .and_then(|stdout| read_bounded(stdout, limit));
    if read.is_err() {
        let _ = child.kill();
    }
    let status = child.wait().map_err(|_| "git-wait")?;
    if !status.success() && read.is_ok() {
        return Err("git-command-or-object-unavailable");
    }
    read
}

fn read_bounded(input: impl Read, limit: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    input
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "read-failed")?;
    if bytes.len() > limit {
        return Err("scan-limit");
    }
    Ok(bytes)
}

fn text(bytes: &[u8]) -> Result<&str> {
    std::str::from_utf8(bytes).map_err(|_| "git-output-format")
}

fn object_id(value: &str) -> Result<&str> {
    if matches!(value.len(), 40 | 64) && value.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(value)
    } else {
        Err("invalid-object-id")
    }
}

fn zero(value: &str) -> bool {
    value.bytes().all(|byte| byte == b'0')
}

#[derive(Default)]
struct Scan {
    identities: HashSet<String>,
    policy_paths: BTreeMap<String, String>,
    findings: BTreeMap<&'static str, usize>,
    blobs: HashSet<String>,
    commits: HashSet<String>,
    tags: HashSet<String>,
    trees: HashSet<String>,
    subtrees: HashSet<(Vec<u8>, String)>,
    historical_entries: HashSet<(Vec<u8>, String, String)>,
    path_bytes: usize,
    entries: usize,
    bytes: usize,
    refs: usize,
}

impl Scan {
    fn finding(&mut self, rule: &'static str, object: Option<&str>, line: Option<usize>) {
        let count = self.findings.entry(rule).or_default();
        *count += 1;
        if *count <= 10 {
            eprintln!(
                "privacy: {rule}, object {}, line {}",
                object.unwrap_or("-"),
                line.map_or_else(|| "-".into(), |value| value.to_string())
            );
        }
    }

    fn inspect(&mut self, value: &str, object: Option<&str>) {
        let mut lines = value.lines().enumerate().peekable();
        while let Some((line, value)) = lines.next() {
            if value.len() > MAX_LINE {
                self.finding("oversize-line", object, Some(line + 1));
                continue;
            }
            let next = lines
                .peek()
                .map(|(_, value)| *value)
                .filter(|value| value.len() <= MAX_LINE);
            for rule in rules::content_with_next(value, next, &self.identities) {
                self.finding(rule, object, Some(line + 1));
            }
        }
    }

    fn identity(&mut self, value: &str, object: Option<&str>) -> Result<()> {
        let (identity, date) = value.rsplit_once('>').ok_or("invalid-identity")?;
        let (name, email) = identity.rsplit_once(" <").ok_or("invalid-identity")?;
        if !rules::identity_shape(name, email) || date.split_whitespace().count() != 2 {
            return Err("invalid-identity");
        }
        let approved = format!("{identity}>");
        if !self.identities.contains(&approved) {
            self.finding("unapproved-identity", object, None);
        }
        for rule in rules::content(name, &self.identities) {
            self.finding(rule, object, None);
        }
        for rule in rules::content(email, &self.identities) {
            if rule != "email" {
                self.finding(rule, object, None);
            }
        }
        Ok(())
    }

    fn read_object(&mut self, kind: &str, oid: &str) -> Result<Vec<u8>> {
        if self.bytes >= MAX_BYTES {
            return Err("scan-byte-budget");
        }
        let bytes = git(
            &["cat-file", kind, oid],
            MAX_OBJECT.min(MAX_BYTES - self.bytes),
        )?;
        self.bytes += bytes.len();
        Ok(bytes)
    }

    fn blob(&mut self, oid: &str) -> Result<()> {
        if self.blobs.insert(oid.into()) {
            let bytes = self.read_object("blob", oid)?;
            match std::str::from_utf8(&bytes) {
                Ok(value) if rules::plain_text(value) => self.inspect(value, Some(oid)),
                _ => self.finding("opaque-content", Some(oid), None),
            }
        }
        Ok(())
    }

    fn path(&mut self, path: &[u8], oid: &str) -> Result<()> {
        self.entries += 1;
        if self.entries > MAX_ENTRIES {
            return Err("scan-entry-budget");
        }
        match std::str::from_utf8(path) {
            Ok(path) if !path.chars().any(char::is_control) => {
                let key = ignore::path_key(path)?;
                if !self.policy_paths.contains_key(&key) {
                    self.retain_path(key.as_bytes())?;
                    self.policy_paths.insert(key, oid.to_owned());
                }
                self.inspect(path, Some(oid));
            }
            _ => self.finding("unreviewable-path", Some(oid), None),
        }
        Ok(())
    }

    fn entry(&mut self, path: &[u8], mode: &str, oid: &str) -> Result<()> {
        self.path(path, oid)?;
        match mode {
            "100644" | "100755" => self.blob(oid),
            "120000" => {
                self.finding("symlink", Some(oid), None);
                self.blob(oid)
            }
            "160000" => {
                self.finding("submodule", Some(oid), None);
                Ok(())
            }
            _ => Err("unsupported-tree-entry"),
        }
    }

    fn index(&mut self) -> Result<()> {
        for variable in ["GIT_AUTHOR_IDENT", "GIT_COMMITTER_IDENT"] {
            let value = git(&["var", variable], 4096)?;
            self.identity(text(&value)?.trim_end_matches(['\r', '\n']), None)?;
        }
        let entries = git(&["ls-files", "--stage", "-z"], MAX_LIST)?;
        for entry in records(&entries)? {
            let (header, path) = split_entry(entry)?;
            let mut fields = header.split(' ');
            let mode = fields.next().ok_or("invalid-index-entry")?;
            let oid = object_id(fields.next().ok_or("invalid-index-entry")?)?;
            if fields.next() != Some("0") || fields.next().is_some() {
                return Err("unmerged-or-invalid-index");
            }
            self.entry(path, mode, oid)?;
        }
        Ok(())
    }

    fn tree(&mut self, oid: &str) -> Result<()> {
        if !self.trees.insert(oid.into()) {
            return Ok(());
        }
        let mut pending = vec![(Vec::new(), oid.to_owned())];
        while let Some((prefix, tree)) = pending.pop() {
            let entries = git(&["ls-tree", "-z", &tree], MAX_LIST)?;
            for entry in records(&entries)? {
                let (header, name) = split_entry(entry)?;
                let mut fields = header.split(' ');
                let mode = fields.next().ok_or("invalid-tree-entry")?;
                let kind = fields.next().ok_or("invalid-tree-entry")?;
                let oid = object_id(fields.next().ok_or("invalid-tree-entry")?)?;
                if fields.next().is_some() || name.is_empty() || name.contains(&b'/') {
                    return Err("invalid-tree-entry");
                }
                let mut path = prefix.clone();
                if !path.is_empty() {
                    path.push(b'/');
                }
                path.extend_from_slice(name);
                if path.len() > MAX_LINE {
                    return Err("scan-path-limit");
                }
                match (kind, mode) {
                    ("tree", "040000") => {
                        if self.subtrees.insert((path.clone(), oid.into())) {
                            self.retain_path(&path)?;
                            self.path(&path, oid)?;
                            pending.push((path, oid.into()));
                        }
                    }
                    ("blob", "100644" | "100755" | "120000") | ("commit", "160000") => {
                        if self
                            .historical_entries
                            .insert((path.clone(), mode.into(), oid.into()))
                        {
                            self.retain_path(&path)?;
                            self.entry(&path, mode, oid)?;
                        }
                    }
                    _ => return Err("invalid-tree-entry"),
                }
            }
        }
        Ok(())
    }

    fn retain_path(&mut self, path: &[u8]) -> Result<()> {
        self.path_bytes += path.len();
        if self.path_bytes > MAX_LIST {
            return Err("scan-path-budget");
        }
        Ok(())
    }

    fn commit_message(&mut self, path: &Path) -> Result<()> {
        let file = File::open(path).map_err(|_| "commit-message-unavailable")?;
        let bytes = read_bounded(file, MAX_OBJECT)?;
        let value = text(&bytes)?;
        if !rules::plain_text(value) {
            return Err("unreviewable-commit-message");
        }
        self.inspect(value, None);
        Ok(())
    }

    fn metadata(&mut self, oid: &str, kind: &str) -> Result<String> {
        let bytes = self.read_object(kind, oid)?;
        let value = text(&bytes)?;
        let (headers, message) = value.split_once("\n\n").ok_or("invalid-object-metadata")?;
        let mut target = None;
        let mut author = 0;
        let mut committer = 0;
        let mut tagger = 0;
        for header in headers.lines() {
            match header.split_once(' ') {
                Some(("author", identity)) if kind == "commit" => {
                    self.identity(identity, Some(oid))?;
                    author += 1;
                }
                Some(("committer", identity)) if kind == "commit" => {
                    self.identity(identity, Some(oid))?;
                    committer += 1;
                }
                Some(("tagger", identity)) if kind == "tag" => {
                    self.identity(identity, Some(oid))?;
                    tagger += 1;
                }
                Some(("tree", tree)) if kind == "commit" => {
                    target = Some(object_id(tree)?.to_owned());
                }
                Some(("object", object)) if kind == "tag" => {
                    target = Some(object_id(object)?.to_owned());
                }
                _ => self.inspect(header, Some(oid)),
            }
        }
        if (kind == "commit" && (author != 1 || committer != 1)) || (kind == "tag" && tagger != 1) {
            return Err("missing-or-duplicate-identity");
        }
        self.inspect(message, Some(oid));
        target.ok_or("missing-object-target")
    }

    fn history_available(&self) -> Result<()> {
        if text(&git(&["rev-parse", "--is-shallow-repository"], 32)?)?.trim() != "false" {
            return Err("shallow-history");
        }
        // Grafts alter ancestry without changing the commit object.
        let graft = git(&["rev-parse", "--git-path", "info/grafts"], 8192)?;
        match std::fs::symlink_metadata(text(&graft)?.trim_end_matches(['\r', '\n'])) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            _ => Err("git-grafts-present-or-unreadable"),
        }
    }

    fn range(&mut self, before: Option<&str>, head: &str) -> Result<()> {
        let mut candidate = head.to_owned();
        for _ in 0..64 {
            let kind = git(&["cat-file", "-t", &candidate], 32)?;
            match text(&kind)?.trim() {
                "commit" => return self.commit_range(before, &candidate),
                "tree" => return self.tree(&candidate),
                "blob" => return self.blob(&candidate),
                "tag" => {
                    let target = self.metadata(&candidate, "tag")?;
                    self.tags.insert(candidate);
                    candidate = target;
                }
                _ => return Err("unsupported-object"),
            }
        }
        Err("tag-depth-limit")
    }

    fn commit_range(&mut self, before: Option<&str>, head: &str) -> Result<()> {
        let exclusion = before.map(|before| format!("^{before}^{{commit}}"));
        let limit = format!("--max-count={}", MAX_HISTORY + 1);
        let mut args = vec!["rev-list", &limit, head];
        if let Some(exclusion) = &exclusion {
            args.push(exclusion);
        }
        let list = git(&args, MAX_LIST)?;
        let list = text(&list)?;
        if list.lines().count() > MAX_HISTORY {
            return Err("scan-history-budget");
        }
        for line in list.lines() {
            let oid = object_id(line)?;
            if self.commits.insert(oid.into()) {
                if self.commits.len() > MAX_HISTORY {
                    return Err("scan-history-budget");
                }
                let tree = self.metadata(oid, "commit")?;
                self.tree(&tree)?;
            }
        }
        Ok(())
    }

    fn push(&mut self, remote: &str) -> Result<()> {
        self.history_available()?;
        let safe_authority = concat!("ssh://git", "@github.com");
        let inspect = match remote.strip_prefix(safe_authority) {
            Some(rest) if rest.is_empty() || rest.starts_with('/') => rest,
            _ => remote,
        };
        for rule in rules::content(inspect, &self.identities) {
            if matches!(rule, "credential" | "authenticated-url") {
                self.finding(rule, None, None);
            }
        }
        let input = read_bounded(io::stdin().lock(), MAX_LIST)?;
        for line in text(&input)?.lines() {
            self.refs += 1;
            if self.refs > 1024 {
                return Err("scan-reference-budget");
            }
            let mut fields = line.split(' ');
            let local_ref = fields.next().ok_or("invalid-push-input")?;
            let head = object_id(fields.next().ok_or("invalid-push-input")?)?;
            let remote_ref = fields.next().ok_or("invalid-push-input")?;
            let before = object_id(fields.next().ok_or("invalid-push-input")?)?;
            if fields.next().is_some() || !remote_ref.starts_with("refs/") {
                return Err("invalid-push-input");
            }
            self.inspect(local_ref, None);
            self.inspect(remote_ref, None);
            if !zero(head) {
                // Ref updates outside branches may point to arbitrary object types.
                let base =
                    (!zero(before) && remote_ref.starts_with("refs/heads/")).then_some(before);
                if !zero(before) {
                    git(&["cat-file", "-t", before], 32)?;
                }
                self.range(base, head)?;
            }
        }
        Ok(())
    }

    fn audit(&mut self) -> Result<()> {
        self.history_available()?;
        let list = git(
            &["for-each-ref", "--format=%(objectname) %(refname)"],
            MAX_LIST,
        )?;
        for line in text(&list)?.lines() {
            self.refs += 1;
            if self.refs > 1024 {
                return Err("scan-reference-budget");
            }
            let (oid, name) = line.split_once(' ').ok_or("invalid-reference")?;
            self.inspect(name, None);
            self.range(None, object_id(oid)?)?;
        }
        // Include detached HEAD and an unborn HEAD in an empty repository.
        let symbolic = git(&["symbolic-ref", "-q", "HEAD"], 8192);
        if let Ok(value) = symbolic {
            self.inspect(text(&value)?.trim_end(), None);
        } else {
            let head = git(&["rev-parse", "--verify", "HEAD"], 128)?;
            self.range(None, object_id(text(&head)?.trim())?)?;
        }
        Ok(())
    }

    fn report(&self) {
        eprintln!(
            "privacy: scanned {} refs, {} commits, {} annotated tags, {} distinct root trees, {} unique file blobs, {} path entries",
            self.refs, self.commits.len(), self.tags.len(), self.trees.len(),
            self.blobs.len(), self.entries
        );
        for (category, count) in &self.findings {
            eprintln!("privacy: {category}: {count}");
        }
    }
}

fn records(bytes: &[u8]) -> Result<impl Iterator<Item = &[u8]>> {
    if !bytes.is_empty() && !bytes.ends_with(&[0]) {
        return Err("unterminated-git-output");
    }
    Ok(bytes
        .split(|byte| *byte == 0)
        .take(bytes.iter().filter(|&&byte| byte == 0).count()))
}

fn split_entry(entry: &[u8]) -> Result<(&str, &[u8])> {
    let tab = entry
        .iter()
        .position(|&byte| byte == b'\t')
        .ok_or("invalid-path-record")?;
    let (header, path) = entry.split_at(tab);
    Ok((text(header)?, path.get(1..).ok_or("invalid-path-record")?))
}

fn identities() -> Result<HashSet<String>> {
    let dump = git(&["config", "--local", "--null", "--list"], MAX_OBJECT)?;
    let mut values = Vec::new();
    for record in records(&dump)? {
        let (key, value) = text(record)?.split_once('\n').unwrap_or(("", ""));
        if key.eq_ignore_ascii_case("privacy.approvedidentity") {
            values.push(value);
        }
    }
    if values.is_empty() {
        return Err("missing-identity-policy");
    }
    let raw = values.join("\n");
    if raw.len() > 64 * 1024 {
        return Err("identity-policy-limit");
    }
    raw.lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (name, email) = line
                .strip_suffix('>')
                .and_then(|line| line.rsplit_once(" <"))
                .ok_or("malformed-identity-policy")?;
            if !rules::identity_shape(name, email) {
                return Err("malformed-identity-policy");
            }
            Ok(line.to_owned())
        })
        .collect()
}

fn run(scan: &mut Scan) -> Result<()> {
    scan.identities = identities()?;
    let args = env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "invalid-argument"))
        .collect::<Result<Vec<_>>>()?;
    let args = args.iter().map(String::as_str).collect::<Vec<_>>();
    let policy = if matches!(args.as_slice(), ["commit-msg", _]) {
        None
    } else {
        Some(ignore::approved_policy()?)
    };
    match args.as_slice() {
        ["staged"] => scan.index(),
        ["commit-msg", path] => scan.commit_message(Path::new(path)),
        ["pre-push", remote] => scan.push(remote),
        ["audit"] => scan.audit(),
        ["range", before, head] | ["range", before, head, _] => {
            scan.history_available()?;
            let head = object_id(head)?;
            let tag_head;
            if let Some(reference) = args.get(3) {
                scan.inspect(reference, None);
                if reference.starts_with("refs/tags/") && !zero(head) {
                    let tag = git(&["show-ref", "--verify", "--hash", reference], 128)?;
                    let tag_id = object_id(text(&tag)?.trim())?;
                    if tag_id != head {
                        let peeled = format!("{tag_id}^{{}}");
                        let target = git(&["rev-parse", "--verify", &peeled], 128)?;
                        if text(&target)?.trim() != head {
                            return Err("tag-event-revision-mismatch");
                        }
                    }
                    tag_head = tag_id.to_owned();
                } else {
                    tag_head = head.to_owned();
                }
            } else {
                tag_head = head.to_owned();
            }
            let head = tag_head.as_str();
            let before = object_id(before)?;
            scan.refs = 1;
            if !zero(before) {
                git(&["cat-file", "-t", before], 32)?;
            }
            if zero(head) {
                return Ok(());
            }
            // Tags/non-commit bases deliberately get a full traversal.
            let base = if !zero(before)
                && git(&["cat-file", "-t", before], 32)? == b"commit\n"
                && git(&["cat-file", "-t", head], 32)? == b"commit\n"
            {
                Some(before)
            } else {
                None
            };
            scan.range(base, head)
        }
        _ => Err(
            "usage: staged | commit-msg FILE | pre-push REMOTE | range BEFORE HEAD [REF] | audit",
        ),
    }?;
    if let Some(policy) = policy {
        let paths = std::mem::take(&mut scan.policy_paths);
        for oid in ignore::prohibited(&policy, &paths)? {
            scan.finding("prohibited-path", Some(oid), None);
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let mut scan = Scan::default();
    let result = run(&mut scan);
    if let Err(code) = result {
        eprintln!("privacy: scan incomplete ({code}); inspect locally before retrying");
    }
    scan.report();
    if result.is_err() {
        ExitCode::from(2)
    } else if scan.findings.is_empty() {
        ExitCode::SUCCESS
    } else {
        eprintln!("privacy: blocked; use the object ID to inspect findings privately");
        ExitCode::from(1)
    }
}
