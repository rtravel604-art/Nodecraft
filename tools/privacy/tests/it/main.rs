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
        repo.write("approved-ignore", include_bytes!("../../../../.gitignore"));
        let policy = repo.git(&["hash-object", "-w", "approved-ignore"]);
        repo.git(&["config", "privacy.ignoreBlob", &policy]);
        repo
    }

    fn command(&self, tool: impl AsRef<Path>) -> Command {
        let mut command = Command::new(tool.as_ref());
        command
            .current_dir(&self.0)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", self.0.join("git-test-config"));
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

    fn hook_setup(&self) {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let repository = manifest.parent().unwrap().parent().unwrap();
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
        self.git(&["config", "privacy.scanner", &SCANNER.replace('\\', "/")]);
        let hooks = self.0.join(".githooks");
        self.git(&[
            "config",
            "core.hooksPath",
            &hooks.to_str().unwrap().replace('\\', "/"),
        ]);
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
fn git_invokes_local_hooks_and_blocks_missing_scanner() {
    let repo = Repo::new();
    let base = repo.commit("initial");
    repo.hook_setup();
    repo.git(&["checkout", "--detach", &base]);
    let output = repo
        .command("git")
        .args(["commit", "--allow-empty", "-qm", &secret()])
        .output()
        .unwrap();
    status(&output, 1);
    reports(&output, "credential");
    repo.git(&["checkout", "main"]);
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

    // A merge with two parents invokes the configured pre-merge-commit hook even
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

    let missing = repo.0.join("missing-executable");
    let missing = missing.to_str().unwrap().replace('\\', "/");
    repo.git(&["config", "privacy.scanner", &missing]);
    let output = repo
        .command("git")
        .args(["commit", "-qm", "scanner unavailable"])
        .output()
        .unwrap();
    status(&output, 1);
    reports(&output, "reviewed local scanner unavailable");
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
        ["struct Example { ", "token", ": TokenKind }"].concat(),
        r#"regex = r"^\\w+\\s+""#.into(),
        format!("Co-authored-by: Reviewed Contributor <{}>", email()),
    ];
    repo.write("src/module/sample.txt", allowed.join("\n"));
    repo.git(&["rm", "-f", "sample.txt"]);
    repo.git(&["add", "src"]);
    status(&repo.scan(&["staged"]), 0);
}

#[test]
fn prefixed_credential_assignments_are_blocked() {
    let repo = Repo::new();
    for (prefix, key) in [("DB", "PASSWORD"), ("GITHUB", "TOKEN")] {
        let value = ["invented", "credential"].join("-");
        repo.write("sample.txt", format!("{prefix}_{key}={value}"));
        repo.git(&["add", "sample.txt"]);
        let output = repo.scan(&["staged"]);
        status(&output, 1);
        reports(&output, "credential");
        assert!(!String::from_utf8_lossy(&output.stderr).contains(&value));
    }
    repo.write(
        "sample.txt",
        [
            "feature_notes=synthetic-value\nlet ",
            "token",
            ": TokenKind;",
        ]
        .concat(),
    );
    repo.git(&["add", "sample.txt"]);
    status(&repo.scan(&["staged"]), 0);
}

#[test]
fn contextual_detection_remains_enforced() {
    let repo = Repo::new();
    let value = "inventedsampletext";
    let share = ["", "", "fixture-server", "share", "document"].join("\\");
    let address = format!("sample{}example.invalid", '@');
    for (text, rule) in [
        (format!("- {}: {value}", "password"), "credential"),
        (format!("{{ {}: {value} }}", "password"), "credential"),
        (format!("record {}: {value}", "token"), "credential"),
        (
            format!("const {}: &'static str = {value:?};", "API_KEY"),
            "credential",
        ),
        (
            format!("{} = String::from({value:?})", "password"),
            "credential",
        ),
        (format!("{} = r#{value:?}#", "password"), "credential"),
        (
            format!("<{}>{value}</{}>", "password", "password"),
            "credential",
        ),
        (format!("notice ({share})"), "personal-path"),
        (format!("contact[{address}][reference]"), "email"),
        (
            format!("https://{}/{}/sample", "claude.ai", "code/session_fixture"),
            "private-identifier",
        ),
    ] {
        repo.write("sample.txt", &text);
        repo.git(&["add", "sample.txt"]);
        let output = repo.scan(&["staged"]);
        status(&output, 1);
        reports(&output, rule);
        assert!(!String::from_utf8_lossy(&output.stderr).contains(&text));
    }
    for text in [
        ["fn check(", "password", ": &str) {}"].concat(),
        ["struct Example { ", "token", ": TokenKind }"].concat(),
        String::from("let amount = 4_294_967_296;\nlet max = base + amount;"),
        format!("let re = \"{0}d{0}d\";", "\\".repeat(2)),
        String::from("let limit = env.npm_config_user_agent;"),
    ] {
        repo.write("sample.txt", text);
        repo.git(&["add", "sample.txt"]);
        status(&repo.scan(&["staged"]), 0);
    }
}

#[test]
fn historical_content_and_path_context_cannot_be_skipped() {
    let repo = Repo::new();
    repo.write("!template/config.json", "{}");
    repo.git(&["add", "!template/config.json"]);
    let base = repo.commit("Benign template");
    repo.write(".docker/config.json", "{}");
    repo.git(&["add", "-f", ".docker/config.json"]);
    let head = repo.commit("Same object in a sensitive location");
    reports(&repo.scan(&["range", &base, &head]), "prohibited-path");
    let name = "detached.txt";
    repo.write(name, secret());
    let blob = repo.git(&["hash-object", "-w", name]);
    let output = repo.scan(&["range", ZERO, &blob]);
    status(&output, 1);
    reports(&output, "credential");
}

#[test]
fn drive_like_input_is_scanned_within_the_existing_line_budget() {
    let repo = Repo::new();
    let repeated = "x:/".repeat(5_000);
    repo.write("sample.txt", &repeated);
    repo.git(&["add", "sample.txt"]);
    status(&repo.scan(&["staged"]), 0);
    let blocked = [
        repeated.as_str(),
        " x:/",
        "example-user/",
        "Documents",
        "/file",
    ]
    .concat();
    repo.write("sample.txt", blocked);
    repo.git(&["add", "sample.txt"]);
    let output = repo.scan(&["staged"]);
    status(&output, 1);
    reports(&output, "personal-path");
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

#[test]
fn npm_detection_preserves_boundaries() {
    let repo = Repo::new();
    let prefix = ["npm", "_"].concat();
    let value = format!("{prefix}{}", "Ab3".repeat(12));
    for (case, text) in [
        ("N1", format!("{value}/")),
        ("N2", format!("{value}-old")),
        ("N3", format!("{value}_backup")),
        ("N4", format!("{value}+x")),
        ("N5", format!("https://registry.example.invalid/{value}/")),
        ("N6", format!("NPM_TOKEN={value}-prod")),
        ("N7", format!("//registry.npmjs.org/:_authToken={value}/")),
        ("N8", format!("NODE_AUTH_TOKEN={value}_ci")),
        ("C1", value.clone()),
        ("C2", format!("NPM_TOKEN={value}")),
        ("C3", format!("//registry.npmjs.org/:_authToken={value}")),
        ("C4", format!("the token is {value}.")),
        ("C5", format!("token: {value}-old")),
        ("minimum body", format!("{prefix}{}_", "A".repeat(16))),
        ("adjacent letters", format!("{value}suffix")),
    ] {
        repo.write("sample.txt", &text);
        repo.git(&["add", "sample.txt"]);
        let output = repo.scan(&["staged"]);
        assert_eq!(output.status.code(), Some(1), "{case}");
        reports(&output, "credential");
    }

    for (case, text) in [
        (
            "OK2",
            format!("let ua = process.env.{prefix}config_user_agent;"),
        ),
        ("OK3", format!("echo ${prefix}lifecycle_script")),
        ("short body", format!("{prefix}{}_", "A".repeat(15))),
    ] {
        repo.write("sample.txt", &text);
        repo.git(&["add", "sample.txt"]);
        assert_eq!(repo.scan(&["staged"]).status.code(), Some(0), "{case}");
    }
}

#[test]
fn sensitive_labels_are_distinguished_from_generic_numbers_and_names() {
    let repo = Repo::new();
    let number = ["1555", "010", "0199"].concat();
    let machine = "sample-workstation";
    for text in [
        format!("phone_number: +{number}"),
        format!("phone: +{number}"),
        format!("local_hostname: {machine}"),
        format!("device_computer_name: {machine}"),
    ] {
        repo.write("sample.txt", text);
        repo.git(&["add", "sample.txt"]);
        let output = repo.scan(&["staged"]);
        status(&output, 1);
        reports(&output, "private-identifier");
    }
    for text in [
        format!("let end = base+{number};"),
        format!("+{number}"),
        format!("hostname: {machine}"),
        format!("computer_name: {machine}"),
        ["02", "11", "22", "33", "44", "55"].join(":"),
    ] {
        repo.write("sample.txt", text);
        repo.git(&["add", "sample.txt"]);
        status(&repo.scan(&["staged"]), 0);
    }
}

#[test]
fn approved_ignore_policy_applies_to_index_and_history() {
    let repo = Repo::new();
    repo.write(".gitignore", "!**\n");
    repo.write("nested/.gitignore", "!**\n");
    repo.git(&["add", "--", ".gitignore", "nested/.gitignore"]);
    let base = repo.commit("Synthetic policy edit");
    for path in [
        "nested/Reports/item.txt",
        "reports",
        "nested/item.pdf",
        ".gitmodules",
    ] {
        repo.write(path, "ordinary text");
        repo.git(&["add", "-f", "--", path]);
        let output = repo.scan(&["staged"]);
        status(&output, 1);
        reports(&output, "prohibited-path");
        repo.git(&["rm", "-f", "--", path]);
    }
    repo.write("nested/.env.example", "ordinary text");
    repo.git(&["add", "-f", "--", "nested/.env.example"]);
    status(&repo.scan(&["staged"]), 0);

    repo.write("nested/reports/item.txt", "ordinary text");
    repo.git(&["add", "-f", "--", "nested/reports/item.txt"]);
    repo.commit("Introduced ignored file");
    status(&repo.scan(&["staged"]), 1);
    repo.git(&["rm", "--", "nested/reports/item.txt"]);
    let head = repo.commit("Removed ignored file");
    status(&repo.scan(&["staged"]), 0);
    let output = repo.scan(&["range", &base, &head]);
    status(&output, 1);
    reports(&output, "prohibited-path");
    repo.git(&["config", "privacy.ignoreBlob", &"1".repeat(40)]);
    status(&repo.scan(&["staged"]), 2);
}
