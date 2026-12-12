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
        && local
            .strip_suffix("[bot]")
            .unwrap_or(local)
            .bytes()
            .all(email_local)
        && local != "[bot]"
        && domain.contains('.')
        && domain.rsplit('.').next().is_some_and(|part| {
            part.len() >= 2 && part.bytes().any(|byte| byte.is_ascii_alphabetic())
        })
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
        "onedrive",
        "appdata",
        ".cache",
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
        "desktop",
        "documents",
        "downloads",
        "pictures",
        "videos",
        "music",
        "target",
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
        ".bash_history",
        ".zsh_history",
        ".envrc",
        ".pypirc",
        ".htpasswd",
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
        ".ppk",
        ".p8",
    ];
    path == ".docker/config.json"
        || path.ends_with("/.docker/config.json")
        || path.split('/').enumerate().any(|(depth, part)| {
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
    content_with_next(line, None, approved)
}

pub fn content_with_next(
    line: &str,
    next: Option<&str>,
    approved: &HashSet<String>,
) -> Vec<&'static str> {
    let mut found = Vec::new();
    let lower = line.to_ascii_lowercase();
    let paths = lower
        .replace("\\/", "/")
        .replace("\\\\", "\\")
        .replace('\\', "/")
        .replace("%5c", "/")
        .replace("%2f", "/");
    if [
        concat!("/us", "ers/"),
        concat!("/ho", "me/"),
        concat!("/export", "/home/"),
        concat!("/ro", "ot/"),
    ]
    .iter()
    .any(|prefix| {
        paths.match_indices(prefix).any(|(start, _)| {
            let previous = paths.as_bytes().get(start.wrapping_sub(1));
            let next = paths
                .get(start + prefix.len()..)
                .and_then(|tail| tail.chars().next());
            let before = paths.get(..start).unwrap_or("");
            let system = before.ends_with("/proc") || before.ends_with("github.com");
            let mount = *prefix == concat!("/us", "ers/")
                && (before.ends_with("/system/volumes/data") || mounted_drive(before));
            !system
                && (mount || previous.is_none_or(|byte| !byte.is_ascii_alphanumeric()))
                && next.is_some_and(|ch| ch.is_alphanumeric() || ch == '_')
        })
    }) || paths.contains(concat!("/docu", "ments and settings/"))
        || has_drive_personal_path(&paths)
        || line.match_indices("\\\\").any(|(start, _)| {
            if line
                .get(..start)
                .and_then(|before| before.chars().next_back())
                .is_some_and(|ch| {
                    !ch.is_whitespace() && !matches!(ch, '"' | '\'' | '`' | '=' | ':')
                })
            {
                return false;
            }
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
        .split(|ch: char| !ch.is_ascii() || !(email_local(ch as u8) || "@[]".contains(ch)))
        .any(|candidate| {
            let candidate = candidate.trim_matches(['.', '[', ']']);
            candidate.contains('@')
                && identity_shape("Contributor", candidate)
                && !asset_variant(candidate)
                && !(candidate == concat!("git", "@github.com")
                    && line.contains(concat!("git", "@github.com:")))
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
        concat!("sk_", "live_"),
        concat!("rk_", "live_"),
        concat!("sk-", "ant-"),
        concat!("sk", "-"),
        concat!("g", "lpat-"),
        concat!("npm", "_"),
        concat!("cio", ""),
        concat!("hf", "_"),
        concat!("xox", "b-"),
        concat!("xox", "p-"),
        "AIza",
        concat!("AK", "IA"),
        concat!("AS", "IA"),
    ];
    if line
        .split(|ch: char| !ch.is_ascii_alphanumeric() && !"_-/+".contains(ch))
        .any(|word| {
            word.char_indices().any(|(start, _)| {
                (start == 0 || matches!(word.as_bytes().get(start - 1), Some(b'/' | b'-')))
                    && prefixes.iter().any(|prefix| {
                        word.get(start..)
                            .and_then(|suffix| suffix.strip_prefix(prefix))
                            .is_some_and(|value| value.len() >= 16)
                    })
            })
        })
        || [concat!("bear", "er "), concat!("authorization: ba", "sic ")]
            .iter()
            .any(|prefix| {
                lower.match_indices(prefix).any(|(start, _)| {
                    let Some(tail) = lower.get(start + prefix.len()..) else {
                        return false;
                    };
                    tail.split(|ch: char| !ch.is_ascii_alphanumeric() && !"-._~+/=".contains(ch))
                        .next()
                        .is_some_and(|token| token.len() >= 16)
                })
            })
        || (lower.contains(concat!("-----be", "gin "))
            && (lower.contains(concat!("private ", "key-----"))
                || lower.contains(concat!("private ", "key block-----"))))
        || lower.starts_with(concat!("putty-user-key-", "file-"))
        || lower.contains(concat!("hooks.slack.com/", "services/"))
        || ["?sig=", "&sig="].iter().any(|key| {
            lower.split_once(key).is_some_and(|(_, value)| {
                value
                    .split(|ch: char| ch.is_whitespace() || "&\"'".contains(ch))
                    .next()
                    .is_some_and(|value| value.len() >= 8)
            })
        })
        || line
            .split(|ch: char| !ch.is_ascii_alphanumeric() && !"._-".contains(ch))
            .any(jwt)
        || assigned(
            line,
            next,
            &[
                "password",
                "passwd",
                "apikey",
                "accesstoken",
                "clientsecret",
                "awssecretaccesskey",
                "privatekey",
                "secretkey",
                "token",
            ],
        )
    {
        found.push("credential");
    }

    if assigned(
        line,
        next,
        &[
            "sessionid",
            "conversationid",
            "deviceid",
            "computername",
            "hostname",
            "phonenumber",
            "privateobservation",
            "privatetranscript",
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
    }) || lower.contains(concat!("chatgpt.com/", "c/"))
        || lower.contains(concat!("claude.ai/", "chat/"))
        || has_device_address(line)
        || line.match_indices('+').any(|(position, _)| {
            let Some(tail) = line.get(position + 1..) else {
                return false;
            };
            let count = tail
                .chars()
                .take(30)
                .take_while(|ch| ch.is_ascii_digit() || " ()-".contains(*ch))
                .filter(char::is_ascii_digit)
                .count();
            (10..=15).contains(&count) && tail.starts_with(|ch: char| ch.is_ascii_digit())
        })
    {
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

fn mounted_drive(prefix: &str) -> bool {
    let prefix = prefix
        .rsplit(|ch: char| ch.is_whitespace() || matches!(ch, '"' | '\'' | '='))
        .next()
        .unwrap_or("");
    let Some((mount, drive)) = prefix.rsplit_once('/') else {
        return false;
    };
    matches!(mount, "" | "/mnt" | "/cygdrive" | "file://")
        && drive.len() == 1
        && drive.bytes().all(|byte| byte.is_ascii_alphabetic())
}

fn asset_variant(candidate: &str) -> bool {
    candidate
        .split_once('@')
        .is_some_and(|(_, suffix)| matches!(suffix, "2x.png" | "3x.png" | "2x.webp" | "3x.webp"))
}

fn jwt(word: &str) -> bool {
    let mut segments = word.split('.');
    matches!(segments.next(), Some(header) if header.starts_with("eyJ") && header.len() >= 6)
        && segments.next().is_some_and(|payload| payload.len() >= 8)
        && segments
            .next()
            .is_some_and(|signature| signature.len() >= 8)
        && segments.next().is_none()
}

fn has_device_address(line: &str) -> bool {
    line.split(|ch: char| !ch.is_ascii_hexdigit() && !":-".contains(ch))
        .any(|word| {
            [':', '-'].iter().any(|separator| {
                let mut parts = word.split(*separator).peekable();
                (0..6).all(|_| {
                    parts.next().is_some_and(|part| {
                        part.len() == 2 && part.bytes().all(|ch| ch.is_ascii_hexdigit())
                    })
                }) && parts.next().is_none()
            })
        })
}

fn assigned(line: &str, next: Option<&str>, keys: &[&str]) -> bool {
    let line = line.trim_start();
    for (start, first) in line.char_indices() {
        if !first.is_ascii_alphabetic()
            || line
                .as_bytes()
                .get(start.wrapping_sub(1))
                .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
        {
            continue;
        }
        let Some(candidate) = line.get(start..) else {
            continue;
        };
        let end = candidate
            .find(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_')
            .unwrap_or(candidate.len());
        let Some(key) = candidate.get(..end) else {
            continue;
        };
        let normalized = key.to_ascii_lowercase().replace('_', "");
        if !keys.contains(&normalized.as_str()) {
            continue;
        }
        let Some(tail) = candidate.get(end..) else {
            continue;
        };
        let tail = tail.trim_start_matches(['"', '\'', ' ', '\t']);
        let (value, colon) =
            if let Some(value) = tail.strip_prefix(":=").or_else(|| tail.strip_prefix('=')) {
                (value, false)
            } else if let Some(annotation) = tail.strip_prefix(':') {
                if let Some((kind, value)) = annotation.split_once('=') {
                    if kind
                        .chars()
                        .all(|ch| ch.is_ascii_alphanumeric() || " &_:<>[]".contains(ch))
                    {
                        (value, false)
                    } else {
                        (annotation, true)
                    }
                } else {
                    (annotation, true)
                }
            } else {
                continue;
            };
        let mut value = value.trim_start();
        if value.is_empty() && colon && start == 0 {
            if let Some(next) = next.filter(|next| next.starts_with([' ', '\t'])) {
                value = next.trim();
            }
        }
        if let Some(quote) = value.chars().next().filter(|ch| matches!(ch, '"' | '\'')) {
            if value
                .get(1..)
                .and_then(|rest| rest.split_once(quote))
                .is_some_and(|(literal, _)| !literal.is_empty())
            {
                return true;
            }
        } else if !colon || start == 0 {
            let token = value
                .split(|ch: char| ch.is_whitespace() || ";,)]}".contains(ch))
                .next()
                .unwrap_or("");
            if token.len() >= 4
                && token
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"_.+/-!@#=".contains(&byte))
                && (!colon || token.bytes().any(|byte| !byte.is_ascii_alphabetic()))
                && !matches!(
                    token,
                    "none" | "null" | "true" | "false" | "string" | "self" | "value"
                )
            {
                return true;
            }
        }
    }
    false
}
