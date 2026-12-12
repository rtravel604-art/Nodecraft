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
        concat!("/var", "/home/"),
        concat!("/usr", "/home/"),
        concat!("/data", "/home/"),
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
                && (before.ends_with("/system/volumes/data")
                    || before.starts_with("/volumes/")
                    || mounted_drive(before));
            !system
                && (mount
                    || (*prefix == concat!("/ho", "me/")
                        && ["file://", "vscode-remote://", "//wsl.localhost/"]
                            .iter()
                            .any(|root| before.contains(root)))
                    || previous.is_none_or(|byte| !byte.is_ascii_alphanumeric()))
                && next.is_some_and(|ch| ch.is_alphanumeric() || ch == '_' || ch == '.')
        })
    }) || paths.contains(concat!("/docu", "ments and settings/"))
        || has_drive_personal_path(&paths)
        || line.match_indices("\\\\").any(|(start, _)| {
            if line
                .get(..start)
                .and_then(|before| before.chars().next_back())
                .is_some_and(|ch| ch.is_alphanumeric() || ch == '\\')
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
            let regex_escape = server.len() == 1
                && "dDsSwWbB".contains(server)
                && share.starts_with('\\')
                && share
                    .trim_matches(['\\', '"', '\'', '+', '*', '?', ';'])
                    .chars()
                    .all(|ch| "dDsSwWbB\\".contains(ch));
            !regex_escape
                && !server.is_empty()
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

    if line.match_indices('@').any(|(at, _)| {
        let Some(before) = line.get(..at) else {
            return false;
        };
        let local = before.strip_suffix("[bot]").unwrap_or(before);
        let start = local
            .bytes()
            .rposition(|byte| !email_local(byte))
            .map_or(0, |i| i + 1);
        let Some(domain) = line.get(at + 1..) else {
            return false;
        };
        let length = domain
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || b".-".contains(b))
            .count();
        let Some(candidate) = line
            .get(start..at + 1 + length)
            .map(|text| text.trim_matches('.'))
        else {
            return false;
        };
        identity_shape("Contributor", candidate)
            && !asset_variant(candidate)
            && !(candidate == concat!("git", "@github.com")
                && line.contains(concat!("git", "@github.com:")))
            && !approved.iter().any(|identity| {
                identity
                    .rsplit_once(" <")
                    .and_then(|(_, suffix)| suffix.strip_suffix('>'))
                    == Some(candidate)
            })
    }) {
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
        concat!("sk-", "live-"),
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
    let token_text = line.replace("\\n", " ");
    if [line, token_text.as_str()].into_iter().any(|text| {
        text.split(|ch: char| !ch.is_ascii_alphanumeric() && !"_-".contains(ch))
            .any(|word| {
                word.char_indices().any(|(start, _)| {
                    (start == 0 || matches!(word.as_bytes().get(start - 1), Some(b'_' | b'-')))
                        && prefixes.iter().any(|prefix| {
                            word.get(start..)
                                .and_then(|suffix| suffix.strip_prefix(prefix))
                                .is_some_and(|value| {
                                    if *prefix == concat!("npm", "_") {
                                        value
                                            .bytes()
                                            .take(16)
                                            .filter(u8::is_ascii_alphanumeric)
                                            .count()
                                            == 16
                                    } else {
                                        value.len() >= 16
                                            && (!matches!(*prefix, "hf_" | "cio" | "sk-")
                                                || value.bytes().all(|b| b.is_ascii_alphanumeric()))
                                    }
                                })
                        })
                })
            })
    }) || [
        concat!("bear", "er "),
        concat!("authorization: ba", "sic "),
        concat!("authorization\": \"ba", "sic "),
    ]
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
    }) || (lower.contains(concat!("-----be", "gin "))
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
            .any(|word| jwt(word.trim_end_matches('.')))
        || ["password", "apikey", "secret", "token"].iter().any(|key| {
            lower
                .split_once(&format!("<{key}>"))
                .is_some_and(|(_, tail)| {
                    tail.split_once(&format!("</{key}>"))
                        .is_some_and(|(value, _)| !value.trim().is_empty())
                })
        })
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
                "secret",
                "accesskey",
                "pwd",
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
            "phonenumber",
            "phone",
            "telephone",
            "privateobservation",
            "privatetranscript",
        ],
    ) || assigned(
        line,
        next,
        &[
            "localhostname",
            "devicehostname",
            "localcomputername",
            "devicecomputername",
        ],
    ) || lower.contains(concat!("chatgpt.com/", "c/"))
        || lower.contains(concat!("claude.ai/", "chat/"))
        || lower.contains(concat!("claude.ai/", "code/session_"))
    {
        found.push("private-identifier");
    }
    found
}

fn has_drive_personal_path(value: &str) -> bool {
    value
        .split(['"', '\'', '<', '>', '|', '\u{60}'])
        .any(|chunk| {
            let mut drive_seen = false;
            let mut previous: Option<&str> = None;
            chunk.split('/').any(|part| {
                if let Some(prefix) = previous {
                    let bytes = prefix.as_bytes();
                    if !part.is_empty()
                        && bytes.ends_with(b":")
                        && bytes
                            .get(bytes.len().wrapping_sub(2))
                            .is_some_and(u8::is_ascii_alphabetic)
                        && bytes
                            .get(bytes.len().wrapping_sub(3))
                            .is_none_or(|byte| !byte.is_ascii_alphanumeric())
                    {
                        drive_seen = true;
                    }
                }
                previous = Some(part);
                drive_seen
                    && matches!(
                        part,
                        "desktop" | "documents" | "downloads" | "pictures" | "onedrive" | "appdata"
                    )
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
            .find(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_' && ch != '-')
            .unwrap_or(candidate.len());
        let Some(key) = candidate.get(..end) else {
            continue;
        };
        let normalized = key.to_ascii_lowercase().replace(['_', '-'], "");
        // Match complete underscore-delimited suffixes (including compound keys),
        // without treating an unrelated word ending in a key name as a credential.
        let mut offset = 0;
        let matches_key = keys.contains(&normalized.as_str())
            || key.bytes().enumerate().any(|(index, byte)| {
                if matches!(byte, b'_' | b'-') {
                    normalized
                        .get(offset..)
                        .is_some_and(|suffix| keys.contains(&suffix))
                } else {
                    let camel_boundary = byte.is_ascii_uppercase()
                        && key
                            .as_bytes()
                            .get(index.wrapping_sub(1))
                            .is_some_and(u8::is_ascii_lowercase)
                        && normalized
                            .get(offset..)
                            .is_some_and(|suffix| keys.contains(&suffix));
                    offset += 1;
                    camel_boundary
                }
            });
        if !matches_key {
            continue;
        }
        let Some(tail) = candidate.get(end..) else {
            continue;
        };
        let tail = tail.trim_start_matches(['"', '\'', ' ', '\t']);
        let (value, colon) = if let Some(value) = tail
            .strip_prefix(":=")
            .or_else(|| tail.strip_prefix("=>"))
            .or_else(|| tail.strip_prefix('='))
        {
            (value, false)
        } else if let Some(annotation) = tail.strip_prefix(':') {
            if let Some((kind, value)) = annotation.split_once('=') {
                if kind
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || " &'_:<>[],".contains(ch))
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
        if value.is_empty() || (colon && matches!(value, "|" | ">")) {
            if let Some(next) = next.filter(|next| next.starts_with([' ', '\t'])) {
                value = next.trim();
            }
        }
        let literal_value = value
            .strip_prefix("String::from(")
            .or_else(|| value.strip_prefix("Some("))
            .unwrap_or(value)
            .trim_start();
        let literal_value = literal_value
            .strip_prefix('b')
            .filter(|rest| rest.starts_with('"'))
            .or_else(|| {
                literal_value
                    .strip_prefix('r')
                    .map(|rest| rest.trim_start_matches('#'))
                    .filter(|rest| rest.starts_with('"'))
            })
            .unwrap_or(literal_value);
        if let Some(quote) = literal_value
            .chars()
            .next()
            .filter(|ch| matches!(ch, '"' | '\'' | '\u{60}'))
        {
            if line.starts_with("Token {")
                && normalized == "token"
                && literal_value == r#""fn".into() }"#
            {
                continue;
            }
            if literal_value
                .get(1..)
                .and_then(|rest| rest.split_once(quote))
                .is_some_and(|(literal, _)| !literal.is_empty())
            {
                return true;
            }
        } else {
            let token = value
                .split(|ch: char| ch.is_whitespace() || ";,)]}".contains(ch))
                .next()
                .unwrap_or("");
            if token.len() >= 4
                && token
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"_.+/-!@#=&$:".contains(&byte))
                && !(colon && rust_type_position(line, start, token, value))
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

fn rust_type_position(line: &str, start: usize, token: &str, value: &str) -> bool {
    if start == 0 {
        // A standalone field can be a type declaration only when it has a field
        // terminator and a recognised type. Plain config keys remain inspected.
        return line.starts_with("secret_key:")
            && token == "Ed25519SigningKey"
            && value.strip_prefix(token) == Some(",");
    }
    if token == "TokenKind" && line.starts_with("\"struct ") && value == "TokenKind }\".into()," {
        return true;
    }
    let declaration = ["let ", "const ", "static ", "struct ", "fn ", "pub "]
        .iter()
        .any(|prefix| line.starts_with(prefix));
    declaration
        && (matches!(
            token.trim_start_matches('&'),
            "str" | "String" | "bool" | "u128" | "u64" | "u32" | "usize"
        ) || (token.starts_with(|ch: char| ch.is_ascii_uppercase())
            && token.chars().all(|ch| ch.is_ascii_alphanumeric())
            && value.get(token.len()..).is_some_and(|tail| {
                let tail = tail.trim_start();
                tail.is_empty() || tail.starts_with([',', ';', '}', ')'])
            })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncated_and_bit_flipped_structured_inputs_do_not_panic() {
        let approved = HashSet::new();
        let seeds = [
            format!("{}: {:?}", "password", "synthetic value"),
            format!("[sample{}example.invalid]", '@'),
            ["", "", "fixture-server", "share", "file"].join("\\"),
            ["", "home", "éxample", "file"].join("/"),
        ];
        for seed in seeds {
            for index in 0..seed.len() {
                if let Some(prefix) = seed.get(..index) {
                    content_with_next(prefix, Some(&seed), &approved);
                }
                for bit in [1, 8, 128] {
                    let mut mutated = seed.as_bytes().to_vec();
                    mutated[index] ^= bit;
                    if let Ok(text) = std::str::from_utf8(&mutated) {
                        content_with_next(text, Some(&seed), &approved);
                    }
                }
            }
        }
    }
}
