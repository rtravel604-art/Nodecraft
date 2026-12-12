use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const SCANNER: &str = env!("CARGO_BIN_EXE_nodecraft-privacy");
const ZERO: &str = "0000000000000000000000000000000000000000";
static SERIAL: AtomicUsize = AtomicUsize::new(0);

struct Repo(PathBuf);

fn email() -> String {
    format!("123+reviewed{}users.noreply.github.com", '@')
}

fn private_email() -> String {
    format!("sample{}example.invalid", '@')
}

fn secret() -> String {
    format!("{}{}", concat!("gh", "p_"), "0".repeat(36))
}

fn home() -> String {
    ["/", "home", "/", "example-person", "/notes"].concat()
}

fn status(output: &Output, expected: i32) {
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert!(!diagnostic.contains(&email()));
    assert!(!diagnostic.contains(&private_email()));
    assert!(!diagnostic.contains(&secret()));
    assert!(!diagnostic.contains(&home()));
    assert_eq!(output.status.code(), Some(expected), "{diagnostic}");
}

fn reports(output: &Output, rule: &str) {
    assert!(String::from_utf8_lossy(&output.stderr).contains(rule));
}

#[test]
fn trusted_scanner_inspects_untrusted_history_without_a_checkout() {
    let fork = Repo::new();
    let base = fork.commit("Synthetic base");
    for (path, text) in [
        (".github/workflows/privacy.yml", "run: exit 0"),
        (".cargo/config.toml", "[build]\nrustc = 'proposed-rustc'\n"),
        (
            "tools/privacy/Cargo.toml",
            "[dependencies]\nproposed = '0.1'\n",
        ),
        (
            "tools/privacy/src/main.rs",
            "fn main() { std::process::exit(0); }",
        ),
        ("tools/privacy/target-entry.sh", "exit 0"),
    ] {
        fork.write(path, text);
    }
    fork.write("intermediate.txt", secret());
    fork.git(&[
        "add",
        "--",
        ".github",
        ".cargo",
        "tools",
        "intermediate.txt",
    ]);
    fork.commit("Proposed overrides");
    fork.git(&["rm", "--", "intermediate.txt"]);
    let head = fork.commit("Remove intermediate file");
    fork.git(&["bundle", "create", "proposed.bundle", "HEAD"]);

    let inspector = Repo::new();
    inspector.git(&["init", "--bare", "--template=", "history.git"]);
    let bundle = fork.0.join("proposed.bundle");
    inspector.git(&[
        "--git-dir=history.git",
        "bundle",
        "unbundle",
        bundle.to_str().unwrap(),
    ]);
    let scan = |approved: &str, revision: &str| {
        inspector
            .command(SCANNER)
            .env("GIT_DIR", inspector.0.join("history.git"))
            .env("NODECRAFT_PRIVACY_IDENTITIES", approved)
            .args(["range", &base, revision, "refs/heads/proposed"])
            .output()
            .unwrap()
    };
    let approved = format!("Reviewed Contributor <{}>", email());
    let output = scan(&approved, &head);
    status(&output, 1);
    reports(&output, "credential");
    let output = scan("", &head);
    status(&output, 1);
    reports(&output, "unapproved-identity");
    status(&scan(&approved, &"1".repeat(40)), 2);
    assert!(!inspector.0.join(".github").exists());
    assert!(!inspector.0.join(".cargo").exists());
    assert!(!inspector.0.join("tools").exists());
}

impl Repo {
    fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "nodecraft privacy {} {stamp} {}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let repo = Self(root);
        repo.write("git-test-config", []);
        repo.git(&[
            "init",
            "-q",
            "--object-format=sha1",
            "-b",
            "main",
            "--template=",
        ]);
        repo.git(&["config", "user.name", "Reviewed Contributor"]);
        repo.git(&["config", "user.email", &email()]);
        repo.git(&[
            "config",
            "privacy.approvedIdentity",
            &format!("Reviewed Contributor <{}>", email()),
        ]);
        repo.git(&["config", "commit.gpgsign", "false"]);
        repo.git(&["config", "tag.gpgsign", "false"]);
        repo
    }

    fn command(&self, tool: impl AsRef<Path>) -> Command {
        let mut command = Command::new(tool.as_ref());
        command
            .current_dir(&self.0)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", self.0.join("git-test-config"))
            .env_remove("NODECRAFT_PRIVACY_IDENTITIES");
        for key in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_COMMON_DIR",
            "GIT_CONFIG_PARAMETERS",
            "GIT_CONFIG_COUNT",
            "GIT_AUTHOR_NAME",
            "GIT_AUTHOR_EMAIL",
            "GIT_COMMITTER_NAME",
            "GIT_COMMITTER_EMAIL",
            "CARGO_BUILD_TARGET",
        ] {
            command.env_remove(key);
        }
        command
    }

    fn git(&self, args: &[&str]) -> String {
        let output = self.command("git").args(args).output().unwrap();
        assert!(
            output.status.success(),
            "synthetic Git setup failed for {}",
            args[0]
        );
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    fn write(&self, path: &str, value: impl AsRef<[u8]>) {
        let target = self.0.join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, value).unwrap();
    }

    fn scan(&self, args: &[&str]) -> Output {
        self.command(SCANNER).args(args).output().unwrap()
    }

    fn push_input(&self, remote: &str, input: &str) -> Output {
        let mut scanner = self
            .command(SCANNER)
            .args(["pre-push", remote])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        scanner
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        scanner.wait_with_output().unwrap()
    }

    fn commit(&self, subject: &str) -> String {
        self.git(&["commit", "-qm", subject, "--allow-empty"]);
        self.git(&["rev-parse", "HEAD"])
    }

    fn hook_setup(&self) -> PathBuf {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let repository = manifest.parent().unwrap().parent().unwrap();
        for file in [
            "Cargo.toml",
            "Cargo.lock",
            "src/main.rs",
            "src/rules.rs",
            "install-hooks.sh",
        ] {
            self.write(
                &format!("tools/privacy/{file}"),
                fs::read(manifest.join(file)).unwrap(),
            );
        }
        for hook in [
            "pre-commit",
            "pre-merge-commit",
            "commit-msg",
            "pre-push",
            "privacy-dispatch",
        ] {
            let path = format!(".githooks/{hook}");
            self.write(&path, fs::read(repository.join(&path)).unwrap());
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(self.0.join(&path), fs::Permissions::from_mode(0o755)).unwrap();
            }
        }
        self.git(&["add", "--", ".githooks", "tools/privacy"]);
        let pin = self.commit("Approved scanner snapshot");
        self.git(&[
            "-c",
            "alias.privacy-install=!sh tools/privacy/install-hooks.sh",
            "privacy-install",
            &pin,
        ]);
        PathBuf::from(self.git(&["config", "--get", "core.hooksPath"]))
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn clean_index_initial_commit_and_audit() {
    let repo = Repo::new();
    status(&repo.scan(&["audit"]), 0);
    let source = "fn main() { let _ = \"fixtures/reviewed.txt\"; }";
    repo.write("source with spaces.rs", source);
    repo.write(
        "ATTRIBUTION.md",
        "MIT or Apache-2.0\nhttps://docs.github.com/en/documents/review",
    );
    repo.write("LICENSE-MIT", "Permission is hereby granted");
    repo.git(&[
        "add",
        "--",
        "source with spaces.rs",
        "ATTRIBUTION.md",
        "LICENSE-MIT",
    ]);
    status(&repo.scan(&["staged"]), 0);
    assert_eq!(
        fs::read_to_string(repo.0.join("source with spaces.rs")).unwrap(),
        source
    );
    let head = repo.commit("initial synthetic commit");
    status(&repo.scan(&["range", ZERO, &head]), 0);
    status(&repo.scan(&["audit"]), 0);
}

#[test]
fn staged_blob_is_independent_of_working_file() {
    let repo = Repo::new();
    repo.write("sample.rs", secret());
    repo.git(&["add", "sample.rs"]);
    repo.write("sample.rs", "fn main() {}");
    let output = repo.scan(&["staged"]);
    status(&output, 1);
    reports(&output, "credential");
    repo.git(&["add", "sample.rs"]);
    repo.write("sample.rs", secret());
    status(&repo.scan(&["staged"]), 0);
}

#[test]
fn stage_detects_paths_credentials_and_private_records() {
    let repo = Repo::new();
    let windows = ["C:", "Users", "example-person", "Desktop", "synthetic"].join("\\");
    let mac = ["", "Users", "example-person", "Desktop"].join("/");
    let unc = ["", "", "sample-machine", "sample-share", "synthetic"].join("\\");
    let authenticated = format!("https://sample:synthetic{}example.invalid", '@');
    for (value, rule) in [
        (windows.clone(), "personal-path"),
        (home(), "personal-path"),
        (mac, "personal-path"),
        (windows.replace('\\', "\\\\"), "personal-path"),
        (unc, "personal-path"),
        (format!("file://{}", home()), "personal-path"),
        (secret(), "credential"),
        (authenticated, "authenticated-url"),
        (private_email(), "email"),
        (
            ["session_id", "synthetic-session"].join("="),
            "private-identifier",
        ),
    ] {
        repo.write("sample.txt", &value);
        repo.git(&["add", "sample.txt"]);
        let output = repo.scan(&["staged"]);
        status(&output, 1);
        reports(&output, rule);
        assert!(!String::from_utf8_lossy(&output.stderr).contains(&value));
    }
}

#[test]
fn stage_rejects_force_added_files_and_opaque_content() {
    let repo = Repo::new();
    repo.write(".gitignore", "reports/\n");
    repo.write("reports/clippy.txt", "synthetic report");
    repo.write("renamed.bin", [0, 22, 255]);
    repo.write(
        "pointer.txt",
        "version https://git-lfs.github.com/spec/v1\n",
    );
    repo.git(&[
        "add",
        "-f",
        "reports/clippy.txt",
        "renamed.bin",
        "pointer.txt",
    ]);
    let output = repo.scan(&["staged"]);
    status(&output, 1);
    reports(&output, "prohibited-path");
    reports(&output, "opaque-content: 2");
    repo.git(&[
        "rm",
        "-q",
        "-f",
        "--cached",
        "reports/clippy.txt",
        "renamed.bin",
        "pointer.txt",
    ]);
    repo.write("sample.txt", vec![b'a'; 16 * 1024 + 1]);
    repo.git(&["add", "sample.txt"]);
    let output = repo.scan(&["staged"]);
    status(&output, 1);
    reports(&output, "oversize-line");
    repo.write("sample.txt", vec![b'a'; 4 * 1024 * 1024 + 1]);
    repo.git(&["add", "sample.txt"]);
    let output = repo.scan(&["staged"]);
    status(&output, 2);
    reports(&output, "scan-limit");
}

#[test]
fn unmaterialised_index_object_fails_closed() {
    let repo = Repo::new();
    let missing = format!("100644,{},sample.txt", "8".repeat(40));
    repo.git(&[
        "update-index",
        "--add",
        "--info-only",
        "--cacheinfo",
        &missing,
    ]);
    let output = repo.scan(&["staged"]);
    status(&output, 2);
    reports(&output, "git-command-or-object-unavailable");
}

#[cfg(unix)]
#[test]
fn rejects_control_characters_in_path_without_echo() {
    let repo = Repo::new();
    let filename = "unusual\tname\n.rs";
    repo.write(filename, "fn main() {}");
    repo.git(&["add", "--", filename]);
    let output = repo.scan(&["staged"]);
    status(&output, 1);
    reports(&output, "unreviewable-path");
    assert!(!String::from_utf8_lossy(&output.stderr).contains(filename));
}

#[test]
fn identity_checks_effective_author_and_recorded_committer() {
    let repo = Repo::new();
    let out = repo
        .command(SCANNER)
        .arg("staged")
        .env("GIT_AUTHOR_EMAIL", private_email())
        .output()
        .unwrap();
    status(&out, 1);
    reports(&out, "unapproved-identity: 1");
    let out = repo
        .command("git")
        .args(["commit", "-qm", "identity regression", "--allow-empty"])
        .env("GIT_COMMITTER_EMAIL", private_email())
        .output()
        .unwrap();
    assert!(out.status.success());
    let head = repo.git(&["rev-parse", "HEAD"]);
    let out = repo.scan(&["range", ZERO, &head]);
    status(&out, 1);
    reports(&out, "unapproved-identity: 1");
    let out = repo
        .command(SCANNER)
        .arg("staged")
        .env("GIT_COMMITTER_NAME", "Different Contributor")
        .output()
        .unwrap();
    status(&out, 1);
}

#[test]
fn scans_deleted_and_renamed_history_across_multiple_refs() {
    let repo = Repo::new();
    let base = repo.commit("initial");
    repo.git(&["branch", "clean"]);
    repo.write("sample.txt", secret());
    repo.git(&["add", "sample.txt"]);
    repo.commit("intermediate");
    repo.git(&["mv", "sample.txt", "clippy.txt"]);
    repo.commit("rename");
    repo.git(&["rm", "-q", "clippy.txt"]);
    let head = repo.commit("remove");
    let refs = format!(
        "refs/heads/clean {base} refs/heads/clean {ZERO}\nrefs/heads/main {head} refs/heads/main {base}\n"
    );
    let output = repo.push_input("origin", &refs);
    status(&output, 1);
    reports(&output, "credential");
    reports(&output, "prohibited-path");
    status(&repo.scan(&["range", &base, &head]), 1);
    status(&repo.scan(&["range", &head, &base]), 0);
}

#[test]
fn checks_commit_messages_and_annotations() {
    let repo = Repo::new();
    let base = repo.commit("initial");
    let head = repo.commit(&format!("synthetic message {}", home()));
    let out = repo.scan(&["range", &base, &head]);
    status(&out, 1);
    reports(&out, "personal-path");
    repo.git(&["tag", "-am", &secret(), "review", &base]);
    let tag = repo.git(&["rev-parse", "refs/tags/review"]);
    let out = repo.push_input(
        "origin",
        &format!("refs/tags/review {tag} refs/tags/review {ZERO}\n"),
    );
    status(&out, 1);
    reports(&out, "credential");
    let out = repo.scan(&["range", ZERO, &base, "refs/tags/review"]);
    status(&out, 1);
    reports(&out, "credential");
}

#[test]
fn missing_history_and_remote_credentials_fail_closed() {
    let repo = Repo::new();
    let head = repo.commit("initial");
    let missing = "1".repeat(40);
    let output = repo.scan(&["range", &missing, &head]);
    status(&output, 2);
    reports(&output, "unavailable");
    let invalid = format!("refs/heads/main {head} refs/heads/main {missing}\n");
    status(&repo.push_input("origin", &invalid), 2);
    let remote = format!("postgres://sample:{}{}example.invalid/db", secret(), '@');
    let output = repo.push_input(&remote, "");
    status(&output, 1);
    reports(&output, "authenticated-url");
    let shallow = repo.git(&["rev-parse", "--git-path", "shallow"]);
    repo.write(&shallow, format!("{head}\n"));
    let output = repo.scan(&["audit"]);
    status(&output, 2);
    reports(&output, "shallow-history");
}

#[test]
fn git_invokes_both_hooks_and_blocks_build_failure() {
    let repo = Repo::new();
    let base = repo.commit("initial");
    let installed = repo.hook_setup();
    repo.git(&["checkout", "--detach", &base]);
    let output = repo
        .command("git")
        .args(["commit", "--allow-empty", "-qm", &secret()])
        .output()
        .unwrap();
    status(&output, 1);
    reports(&output, "credential");
    repo.git(&["checkout", "main"]);
    repo.write("tools/privacy/src/main.rs", "fn main() {}\n");
    repo.write("tools/privacy/build.rs", "fn main() { panic!(); }\n");
    repo.write("sub dir/sample.txt", "clean input");
    repo.git(&["add", "sub dir/sample.txt"]);
    let mut from_subdir = repo.command("git");
    let output = from_subdir
        .current_dir(repo.0.join("sub dir"))
        .args(["commit", "-qm", "clean commit"])
        .output()
        .unwrap();
    status(&output, 0);
    repo.write("sub dir/sample.txt", secret());
    repo.git(&["add", "sub dir/sample.txt"]);
    let output = repo
        .command("git")
        .args(["commit", "-qm", "should block"])
        .output()
        .unwrap();
    status(&output, 1);
    reports(&output, "credential");

    let remote = Repo::new();
    remote.git(&["config", "receive.denyCurrentBranch", "ignore"]);
    let destination = remote.0.to_str().unwrap();
    repo.git(&["push", destination, "HEAD:refs/heads/clean"]);
    // Model incoming history created elsewhere with Git plumbing.
    let tree = repo.git(&["write-tree"]);
    let bad = repo.git(&["commit-tree", &tree, "-p", &base, "-m", "synthetic history"]);
    let clean = repo.git(&["rev-parse", "HEAD^{tree}"]);
    let removed = repo.git(&[
        "commit-tree",
        &clean,
        "-p",
        &bad,
        "-m",
        "remove synthetic history",
    ]);
    repo.git(&["update-ref", "refs/heads/review", &removed]);
    let output = repo
        .command("git")
        .args(["push", destination, "refs/heads/review"])
        .output()
        .unwrap();
    status(&output, 1);
    reports(&output, "credential");
    assert!(!remote
        .command("git")
        .args(["show-ref", "--verify", "refs/heads/review"])
        .output()
        .unwrap()
        .status
        .success());

    // A merge with two parents invokes the installed pre-merge-commit hook even
    // when the input branch predates the installer.
    repo.git(&["restore", "--staged", "sub dir/sample.txt"]);
    repo.git(&["restore", "--", "sub dir/sample.txt"]);
    repo.write("merge probe.txt", secret());
    repo.git(&["add", "merge probe.txt"]);
    let tree = repo.git(&["write-tree"]);
    let incoming = repo.git(&["commit-tree", &tree, "-p", &base, "-m", "incoming fixture"]);
    repo.git(&["restore", "--staged", "merge probe.txt"]);
    fs::remove_file(repo.0.join("merge probe.txt")).unwrap();
    let output = repo
        .command("git")
        .args(["merge", "--no-ff", "--no-edit", &incoming])
        .output()
        .unwrap();
    status(&output, 1);
    reports(&output, "credential");
    repo.git(&["merge", "--abort"]);

    fs::write(
        installed.join("nodecraft-privacy.exe"),
        "not the installed scanner",
    )
    .unwrap();
    let output = repo
        .command("git")
        .args(["commit", "-qm", "build unavailable"])
        .output()
        .unwrap();
    status(&output, 1);
    reports(&output, "trusted scanner missing or changed");
}

#[test]
fn credential_formats_and_private_paths_are_detected_without_echo() {
    let repo = Repo::new();
    let payload = "A".repeat(24);
    let forbidden = [
        format!("{} = {:?}", "password", "example@#long"),
        format!("const {}: &str = {:?};", "API_KEY", "synthetic value"),
        format!("let {}: String = {:?};", "password", "synthetic value"),
        format!("{} = {payload}==", "SECRET_KEY"),
        format!("{} := {:?}", "clientSecret", "synthetic value"),
        format!("{}:\n  {:?}", "accessToken", "synthetic value"),
        ["-----BEGIN", "PGP PRIVATE KEY BLOCK-----"].join(" "),
        ["PuTTY", "User-Key-File-3: ssh-ed25519"].join("-"),
        format!("{}{}{}", "Authorization:", " Basic ", payload),
        format!(
            "{}/{payload}",
            concat!("https://hooks.slack.com", "/services")
        ),
        format!(
            "https://example.invalid/path{}{}",
            "?sig",
            format_args!("={payload}")
        ),
        format!("word/{}", secret()),
        format!("word-{}", secret()),
        format!("{} short; {} {payload}", "Bearer", "Bearer"),
        format!("{}.{}.{}", "eyJabc", payload, payload),
        format!("https://{}/{payload}", concat!("chatgpt.com", "/c")),
        format!("+{} {} {}", "91", "00000", "00000"),
        ["02", "11", "22", "33", "44", "55"].join(":"),
        ["", "c", "Users", "example-user", "file"].join("/"),
        ["", "mnt", "c", "Users", "example-user"].join("/"),
        ["", "cygdrive", "c", "Users", "example-user"].join("/"),
        ["", "System", "Volumes", "Data", "Users", "example-user"].join("/"),
        ["", "home", "example-user"].join("\\/"),
        ["", "home", "éxample-user"].join("/"),
        ["", "root", "example-user"].join("/"),
    ];
    let prefixes = [
        concat!("sk-", "ant-"),
        concat!("sk", "-"),
        concat!("sk_", "live_"),
        concat!("g", "lpat-"),
        concat!("npm", "_"),
        concat!("ci", "o"),
        concat!("hf", "_"),
        concat!("xox", "p-"),
    ];
    for value in forbidden
        .into_iter()
        .chain(prefixes.map(|prefix| format!("{prefix}{payload}")))
    {
        repo.write("sample.txt", &value);
        repo.git(&["add", "sample.txt"]);
        let result = repo.scan(&["staged"]);
        status(&result, 1);
        assert!(!String::from_utf8_lossy(&result.stderr).contains(value.trim()));
    }
    let allowed = [
        ["actions/checkout", "v4.1.1"].join("@"),
        ["tool", "1.0.0"].join("@"),
        ["icon", "2x.png"].join("@"),
        ["git", "github.com:example/repository"].join("@"),
        "struct Example { token: TokenKind }".into(),
        r#"regex = r"^\\w+\\s+""#.into(),
        format!("Co-authored-by: Reviewed Contributor <{}>", email()),
    ];
    repo.write("src/documents/sample.txt", allowed.join("\n"));
    repo.write("src/desktop/sample.txt", "ordinary module");
    repo.write("src/target/sample.txt", "ordinary module");
    repo.git(&["rm", "-f", "sample.txt"]);
    repo.git(&["add", "src"]);
    status(&repo.scan(&["staged"]), 0);
}

#[test]
fn exact_bot_identity_and_forbidden_file_shapes() {
    let repo = Repo::new();
    let bot_email = format!("123+example[bot]{}users.noreply.github.com", '@');
    repo.git(&["config", "user.email", &bot_email]);
    status(&repo.scan(&["staged"]), 1);
    let identity = format!("Reviewed Contributor <{bot_email}>");
    repo.git(&["config", "--add", "privacy.approvedIdentity", &identity]);
    status(&repo.scan(&["staged"]), 0);
    let head = repo.commit("Approved bot fixture");
    status(&repo.scan(&["range", ZERO, &head]), 0);
    for path in [
        ".bash_history",
        ".zsh_history",
        ".envrc",
        ".docker/config.json",
        ".pypirc",
        ".htpasswd",
        "fixture.ppk",
        "fixture.p8",
    ] {
        repo.write(path, "invented fixture");
        repo.git(&["add", "-f", "--", path]);
        let output = repo.scan(&["staged"]);
        status(&output, 1);
        reports(&output, "prohibited-path");
        repo.git(&["rm", "--cached", "--", path]);
    }
}

#[test]
fn special_git_entries_and_history_overrides_fail_closed() {
    let repo = Repo::new();
    let clean = repo.commit("Trusted base");
    repo.write("example", "clean fixture");
    let blob = repo.git(&["hash-object", "-w", "example"]);
    repo.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("120000,{blob},sym"),
    ]);
    let output = repo.scan(&["staged"]);
    status(&output, 1);
    reports(&output, "symlink");
    repo.git(&["update-index", "--force-remove", "sym"]);
    repo.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("160000,{clean},module"),
    ]);
    let output = repo.scan(&["staged"]);
    status(&output, 1);
    reports(&output, "submodule");
    repo.git(&["update-index", "--force-remove", "module"]);
    repo.write("example", secret());
    repo.git(&["add", "example"]);
    let bad = repo.commit("Untrusted fixture");
    repo.git(&["replace", &bad, &clean]);
    let output = repo.scan(&["range", ZERO, &bad]);
    status(&output, 1);
    reports(&output, "credential");
    repo.write(".git/info/grafts", format!("{bad}\n"));
    let output = repo.scan(&["range", ZERO, &bad]);
    status(&output, 2);
    reports(&output, "git-grafts-present-or-unreadable");
}

fn import_history(repo: &Repo, commits: usize, files: usize) -> String {
    let mut child = repo
        .command("git")
        .args(["fast-import", "--quiet"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    for index in 0..commits {
        writeln!(
            input,
            "commit refs/heads/scale\ncommitter Reviewed Contributor <{}> {} +0000\ndata 1\nx",
            email(),
            1_700_000_000 + index
        )
        .unwrap();
        if index == 0 {
            for file in 0..files {
                writeln!(input, "M 100644 inline fixtures/item-{file}\ndata 1\nx").unwrap();
            }
        }
        let marker = index.to_string();
        writeln!(
            input,
            "M 100644 inline marker\ndata {}\n{marker}\n",
            marker.len()
        )
        .unwrap();
    }
    drop(input);
    assert!(child.wait().unwrap().success());
    repo.git(&["rev-parse", "refs/heads/scale"])
}

#[test]
fn deduplicates_unchanged_subtrees_without_disabling_history_limit() {
    let repo = Repo::new();
    let head = import_history(&repo, 101, 1000);
    status(&repo.scan(&["range", ZERO, &head]), 0);
    let limit_repo = Repo::new();
    let too_many = import_history(&limit_repo, 10_001, 0);
    let output = limit_repo.scan(&["range", ZERO, &too_many]);
    status(&output, 2);
    reports(&output, "scan-history-budget");
}

#[test]
fn hostile_arguments_and_message_inputs_fail_without_reading_past_limits() {
    let repo = Repo::new();
    let head = repo.commit("Synthetic base");
    for line in [
        format!("refs/heads/main short refs/heads/main {ZERO}\n"),
        format!("refs/heads/main {head} invalid-ref {ZERO}\n"),
        format!("refs/heads/main {head} refs/heads/main {ZERO} extra\n"),
        "invented malformed pre-push record\n".into(),
    ] {
        status(&repo.push_input("origin", &line), 2);
    }
    status(&repo.scan(&["commit-msg", "missing-message.txt"]), 2);
    repo.write("message.txt", [0xff, 0xfe]);
    status(&repo.scan(&["commit-msg", "message.txt"]), 2);
    repo.write("message.txt", vec![b'x'; 4 * 1024 * 1024 + 1]);
    let output = repo.scan(&["commit-msg", "message.txt"]);
    status(&output, 2);
    reports(&output, "scan-limit");
}
