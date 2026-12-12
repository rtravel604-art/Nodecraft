use crate::{git, object_id, read_bounded, records, text, Result, MAX_LIST, MAX_OBJECT};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

// Names that the root ignore policy does not prohibit.
const SCANNER_ONLY: &str = "\n.gitmodules\n*.pdf\n*.doc\n*.docx\n*.xls\n*.xlsx\n*.ppt\n*.pptx\n*.odt\n*.ods\n*.rtf\n*.psd\n";

struct Workspace(PathBuf);

impl Workspace {
    fn new() -> Result<Self> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "ignore-workspace")?
            .as_nanos();
        let path = env::temp_dir().join(format!("nodecraft-ignore-{}-{stamp}", std::process::id()));
        fs::create_dir(&path).map_err(|_| "ignore-workspace")?;
        Ok(Self(path))
    }

    fn git(&self) -> Command {
        let mut command = Command::new("git");
        for (key, _) in env::vars_os() {
            if key
                .to_string_lossy()
                .to_ascii_uppercase()
                .starts_with("GIT_")
            {
                command.env_remove(key);
            }
        }
        command
            .current_dir(&self.0)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", self.0.join("unused-config"))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .stdin(Stdio::null());
        command
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn approved_policy() -> Result<Vec<u8>> {
    let raw = git(
        &["config", "--local", "--get-all", "privacy.ignoreBlob"],
        256,
    )?;
    let oid = object_id(text(&raw)?.trim_end_matches(['\r', '\n']))?;
    let mut policy = git(&["cat-file", "blob", oid], MAX_OBJECT)?;
    if policy.is_empty() || policy.contains(&0) {
        return Err("invalid-ignore-policy");
    }
    policy.extend_from_slice(SCANNER_ONLY.as_bytes());
    Ok(policy)
}

pub fn path_key(path: &str) -> Result<String> {
    let path = path.to_ascii_lowercase().replace('\\', "/");
    if path.split('/').any(|part| matches!(part, "" | "." | "..")) {
        return Err("invalid-ignore-path");
    }
    // A trailing slash also checks a file named exactly like an ignored directory.
    Ok(format!("./{path}/"))
}

pub fn prohibited<'a>(policy: &[u8], paths: &'a BTreeMap<String, String>) -> Result<Vec<&'a str>> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let workspace = Workspace::new()?;
    if !workspace
        .git()
        .args(["init", "--quiet", "--template="])
        .status()
        .map_err(|_| "ignore-init")?
        .success()
    {
        return Err("ignore-init");
    }
    fs::write(workspace.0.join(".gitignore"), policy).map_err(|_| "ignore-policy-write")?;
    let mut matcher = workspace
        .git()
        .args([
            "-c",
            "core.ignoreCase=true",
            "check-ignore",
            "--no-index",
            "--stdin",
            "-z",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| "ignore-matcher-start")?;
    let mut input = matcher.stdin.take().ok_or("ignore-matcher-input")?;
    let stdout = matcher.stdout.take().ok_or("ignore-matcher-output")?;
    let bytes = thread::scope(|scope| {
        let writer = scope.spawn(move || {
            for path in paths.keys() {
                input.write_all(path.as_bytes())?;
                input.write_all(&[0])?;
            }
            Ok::<_, std::io::Error>(())
        });
        let output = read_bounded(stdout, MAX_LIST);
        if output.is_err() {
            let _ = matcher.kill();
        }
        let status = matcher.wait().map_err(|_| "ignore-matcher-wait")?;
        writer
            .join()
            .map_err(|_| "ignore-matcher-input")?
            .map_err(|_| "ignore-matcher-input")?;
        let output = output?;
        match (status.code(), output.is_empty()) {
            (Some(0), false) | (Some(1), true) => Ok(output),
            _ => Err("ignore-matcher-failed"),
        }
    })?;
    let matches = records(&bytes)?
        .map(|record| {
            paths
                .get(text(record)?)
                .map(String::as_str)
                .ok_or("ignore-matcher-unexpected-path")
        })
        .collect();
    matches
}
