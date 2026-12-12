use std::collections::HashSet;

pub fn plain_text(value: &str) -> bool {
    let value = value.trim_start_matches('\u{feff}').trim_start();
    !value
        .chars()
        .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\r' | '\t'))
        && !value.starts_with("%PDF-")
        && !value.starts_with("version https://git-lfs.github.com/spec/")
}

pub fn identity_shape(name: &str, email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !name.trim().is_empty()
        && name == name.trim()
        && !name.chars().any(|ch| ch.is_control() || "<>".contains(ch))
        && !local.is_empty()
        && local.bytes().all(email_local)
        && domain.contains('.')
        && domain.split('.').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == b'-')
        })
}

fn email_local(ch: u8) -> bool {
    ch.is_ascii_alphanumeric() || b"._+%-".contains(&ch)
}

pub fn prohibited(path: &str) -> bool {
    let path = path.to_ascii_lowercase().replace('\\', "/");
    let dirs = [
        "plan",
        "private",
        "personal",
        "research",
        "observations",
        "captures",
        "recordings",
        "evidence",
        "session-records",
        "transcripts",
        ".claude",
        ".cursor",
        ".codex",
        ".gemini",
        ".windsurf",
        ".continue",
        "shots",
        "screenshots",
        "screen-recordings",
        "reports",
        "secrets",
        "credentials",
        ".ssh",
        ".gnupg",
        ".vscode",
        ".idea",
        ".vs",
        ".appledouble",
        "$recycle.bin",
        "desktop",
        "documents",
        "downloads",
        "pictures",
        "videos",
        "music",
        "onedrive",
        "appdata",
        ".cache",
        "target",
        "__pycache__",
        ".venv",
        "venv",
        ".pytest_cache",
    ];
    let root = [
        "log",
        "temp",
        "tmp",
        "dist",
        "build",
        "out",
        "coverage",
        "corpus",
        "results",
        "artifacts",
        "exports",
        "output",
    ];
    let exact = [
        "clippy.txt",
        "test.txt",
        "build-output.txt",
        "test-output.txt",
        "audit-output.txt",
        ".env",
        "credentials.json",
        "credentials.toml",
        "secrets.json",
        "secrets.toml",
        ".netrc",
        ".npmrc",
        ".git-credentials",
        ".gitconfig",
        ".ds_store",
        ".lsoverride",
        "thumbs.db",
        "ehthumbs.db",
        "desktop.ini",
        ".gitmodules",
    ];
    let suffixes = [
        ".log",
        ".trace",
        ".dump",
        ".dmp",
        ".stackdump",
        ".profraw",
        ".profdata",
        ".pem",
        ".key",
        ".p12",
        ".pfx",
        ".jks",
        ".keystore",
        ".kdbx",
        ".local",
        ".local.json",
        ".local.toml",
        ".user",
        ".suo",
        ".swp",
        ".swo",
        ".tmp",
        ".bak",
        ".backup",
        ".orig",
        "~",
        ".exe",
        ".dll",
        ".so",
        ".dylib",
        ".pdb",
        ".rlib",
        ".rmeta",
        ".zip",
        ".7z",
        ".rar",
        ".tar",
        ".tar.gz",
        ".tgz",
        ".sqlite",
        ".sqlite3",
        ".db",
        ".pyc",
        ".pdf",
        ".doc",
        ".docx",
        ".xls",
        ".xlsx",
        ".ppt",
        ".pptx",
        ".odt",
        ".ods",
        ".rtf",
        ".psd",
    ];
    path.split('/').enumerate().any(|(depth, part)| {
        dirs.contains(&part)
            || (depth == 0
                && (root.contains(&part) || part == "result" || part.starts_with("result-")))
            || exact.contains(&part)
            || suffixes.iter().any(|suffix| part.ends_with(suffix))
            || (part.starts_with(".env.") && part != ".env.example")
            || part.starts_with(".aider")
            || part.starts_with("id_rsa")
            || part.starts_with("id_ed25519")
            || (part.starts_with("service-account") && part.ends_with(".json"))
    })
}

pub fn content(line: &str, approved: &HashSet<String>) -> Vec<&'static str> {
    let mut found = Vec::new();
    let lower = line.to_ascii_lowercase();
    let paths = lower
        .replace("\\\\", "\\")
        .replace('\\', "/")
        .replace("%5c", "/")
        .replace("%2f", "/");
    if [
        concat!("/us", "ers/"),
        concat!("/ho", "me/"),
        concat!("/export", "/home/"),
    ]
    .iter()
    .any(|prefix| {
        paths.match_indices(prefix).any(|(start, _)| {
            let previous = paths.as_bytes().get(start.wrapping_sub(1));
            let next = paths.as_bytes().get(start + prefix.len());
            let system =
                paths[..start].ends_with("/proc") || paths[..start].ends_with("github.com");
            !system
                && previous.is_none_or(|byte| !byte.is_ascii_alphanumeric())
                && next.is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
        })
    }) || paths.contains(concat!("/docu", "ments and settings/"))
        || has_drive_personal_path(&paths)
        || line.match_indices("\\\\").any(|(start, _)| {
            let Some(value) = line.get(start + 2..) else {
                return false;
            };
            let value = value.trim_start_matches('\\');
            let Some((server, share)) = value.split_once('\\') else {
                return false;
            };
            !server.is_empty()
                && server
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
                && share
                    .trim_start_matches('\\')
                    .starts_with(|ch: char| ch.is_ascii_alphanumeric())
        })
    {
        found.push("personal-path");
    }

    if line
        .split(|ch: char| !ch.is_ascii() || !(email_local(ch as u8) || ch == '@'))
        .any(|candidate| {
            let candidate = candidate.trim_matches('.');
            candidate.contains('@')
                && identity_shape("Contributor", candidate)
                && !approved.iter().any(|identity| {
                    identity
                        .rsplit_once(" <")
                        .and_then(|(_, suffix)| suffix.strip_suffix('>'))
                        == Some(candidate)
                })
        })
    {
        found.push("email");
    }

    if lower.split("://").skip(1).any(|after| {
        after
            .split(|ch: char| ch.is_whitespace() || "/\\?#\"'<>".contains(ch) || ch == '\u{60}')
            .next()
            .is_some_and(|authority| authority.contains('@') || authority.contains("%40"))
    }) {
        found.push("authenticated-url");
    }

    let prefixes = [
        concat!("github_", "pat_"),
        concat!("gh", "p_"),
        concat!("gh", "o_"),
        concat!("gh", "u_"),
        concat!("gh", "s_"),
        concat!("gh", "r_"),
        concat!("sk-", "proj-"),
        concat!("sk-", "live-"),
        concat!("xox", "b-"),
        "AIza",
        concat!("AK", "IA"),
        concat!("AS", "IA"),
    ];
    if line
        .split(|ch: char| !ch.is_ascii_alphanumeric() && !"_-/+".contains(ch))
        .any(|word| {
            prefixes.iter().any(|prefix| {
                word.strip_prefix(prefix)
                    .is_some_and(|value| value.len() >= 16)
            })
        })
        || lower
            .split_once(concat!("bear", "er "))
            .is_some_and(|(_, tail)| {
                tail.split(|ch: char| !ch.is_ascii_alphanumeric() && !"-._~+/=".contains(ch))
                    .next()
                    .is_some_and(|token| token.len() >= 16)
            })
        || (lower.contains(concat!("-----be", "gin "))
            && lower.contains(concat!("private ", "key-----")))
        || assigned(
            &lower,
            &[
                "password",
                "passwd",
                "api_key",
                "apikey",
                "access_token",
                "client_secret",
                "aws_secret_access_key",
                "private_key",
                "token",
            ],
        )
    {
        found.push("credential");
    }

    if assigned(
        &lower,
        &[
            "session_id",
            "conversation_id",
            "device_id",
            "computer_name",
            "hostname",
            "phone_number",
            "private_observation",
            "private_transcript",
        ],
    ) || lower.split_whitespace().any(|word| {
        word.trim_matches(|ch: char| !ch.is_alphanumeric() && ch != '+')
            .strip_prefix('+')
            .is_some_and(|number| {
                let count = number.bytes().filter(u8::is_ascii_digit).count();
                (10..=15).contains(&count)
                    && number
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || byte == b'-')
            })
    }) {
        found.push("private-identifier");
    }
    found
}

fn has_drive_personal_path(value: &str) -> bool {
    value
        .as_bytes()
        .windows(3)
        .enumerate()
        .any(|(index, window)| {
            window[0].is_ascii_alphabetic()
                && window[1..] == *b":/"
                && value
                    .as_bytes()
                    .get(index.wrapping_sub(1))
                    .is_none_or(|byte| !byte.is_ascii_alphanumeric())
                && value
                    .as_bytes()
                    .get(index + 3)
                    .is_some_and(|byte| *byte != b'/')
                && value.get(index + 3..).is_some_and(|tail| {
                    let tail = tail
                        .split(['"', '\'', '<', '>', '|', '\u{60}'])
                        .next()
                        .unwrap_or("");
                    tail.split('/').any(|part| {
                        matches!(
                            part,
                            "desktop"
                                | "documents"
                                | "downloads"
                                | "pictures"
                                | "onedrive"
                                | "appdata"
                        )
                    })
                })
        })
}

fn assigned(line: &str, keys: &[&str]) -> bool {
    keys.iter().any(|key| {
        line.match_indices(key).any(|(index, _)| {
            if line
                .as_bytes()
                .get(index.wrapping_sub(1))
                .is_some_and(u8::is_ascii_alphanumeric)
            {
                return false;
            }
            let tail = line[index + key.len()..].trim_start_matches(['"', '\'', ' ', '\t']);
            let Some(value) = tail.strip_prefix(['=', ':']) else {
                return false;
            };
            let value = value.trim_start_matches(['"', '\'', ' ', '\t']);
            let literal = value
                .split(|ch: char| ch.is_whitespace() || "\"',;)]}".contains(ch) || ch == '\u{60}')
                .next()
                .unwrap_or("");
            literal.len() >= 4
                && literal
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"_.+/-!".contains(&byte))
                && !matches!(
                    literal,
                    "none" | "null" | "true" | "false" | "string" | "self" | "value"
                )
        })
    })
}
