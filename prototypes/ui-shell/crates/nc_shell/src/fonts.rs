//! Runtime loading of user-installed fonts.
//!
//! No font files ship with the prototype (AGENTS.md §3 requires an ADR before
//! adding fonts). egui's bundled fonts are disabled; this module looks for an
//! user-installed sans serif instead, or the file named by
//! `NODECRAFT_UI_FONT`.

use std::path::Path;
#[cfg(windows)]
use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{FontData, FontDefinitions, FontFamily};

/// Candidate proportional fonts, most preferred first.
const PROPORTIONAL: &[&str] = &[
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    "/usr/local/share/fonts/DejaVuSans.ttf",
    "/Library/Fonts/NotoSans-Regular.ttf",
    "/System/Library/Fonts/Supplemental/Arial.ttf",
];

/// Candidate monospace fonts.
const MONOSPACE: &[&str] = &[
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    "/usr/share/fonts/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
];

/// Why font data cannot be used for interface text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontCheck {
    /// The data does not start with a TrueType/OpenType header.
    NotAFont,
    /// A header or table record points past the end of the data.
    Truncated,
    /// A table needed to show text is missing.
    MissingTable([u8; 4]),
}

impl std::fmt::Display for FontCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FontCheck::NotAFont => f.write_str("it is not a TrueType or OpenType font"),
            FontCheck::Truncated => f.write_str("the font file is truncated or damaged"),
            FontCheck::MissingTable(tag) => write!(f, "the font has no '{}' table", String::from_utf8_lossy(tag)),
        }
    }
}

/// Tables every font used for interface text must have: character mapping,
/// font header, horizontal header and metrics, and maximum profile.
const REQUIRED_TABLES: [[u8; 4]; 5] = [*b"cmap", *b"head", *b"hhea", *b"hmtx", *b"maxp"];

fn be_u16(data: &[u8], at: usize) -> Option<u16> {
    let bytes: [u8; 2] = data.get(at..at.checked_add(2)?)?.try_into().ok()?;
    Some(u16::from_be_bytes(bytes))
}

fn be_u32(data: &[u8], at: usize) -> Option<u32> {
    let bytes: [u8; 4] = data.get(at..at.checked_add(4)?)?.try_into().ok()?;
    Some(u32::from_be_bytes(bytes))
}

/// Checks the structure of font data before it reaches the text renderer,
/// which stops the program on data it cannot parse.
///
/// Follows the public OpenType specification, "OpenType font file",
/// version 1.9.1 (<https://learn.microsoft.com/en-us/typography/opentype/spec/otff>,
/// consulted 2026-12-13): sections "Table directory", "TTC header" and
/// "Required tables". The data must start with a table directory whose
/// sfntVersion is 0x00010000 or 'OTTO' (older Apple TrueType files using
/// 'true' are also accepted, which the specification discourages for new
/// OpenType fonts), or with a 'ttcf' collection header whose first entry
/// points at one; every table record must lie inside the data; and the
/// tables in [`REQUIRED_TABLES`] must be present.
pub fn check_font_data(data: &[u8]) -> Result<(), FontCheck> {
    const TRUETYPE: u32 = 0x0001_0000;
    let tag = be_u32(data, 0).ok_or(FontCheck::NotAFont)?;
    let directory = if tag == u32::from_be_bytes(*b"ttcf") {
        let fonts = be_u32(data, 8).ok_or(FontCheck::Truncated)?;
        if fonts == 0 {
            return Err(FontCheck::NotAFont);
        }
        usize::try_from(be_u32(data, 12).ok_or(FontCheck::Truncated)?).map_err(|_| FontCheck::Truncated)?
    } else {
        0
    };
    let version = be_u32(data, directory).ok_or(FontCheck::Truncated)?;
    if ![TRUETYPE, u32::from_be_bytes(*b"OTTO"), u32::from_be_bytes(*b"true")].contains(&version) {
        return Err(FontCheck::NotAFont);
    }
    let count = usize::from(be_u16(data, directory.checked_add(4).ok_or(FontCheck::Truncated)?).ok_or(FontCheck::Truncated)?);
    let mut found = [false; REQUIRED_TABLES.len()];
    for i in 0..count {
        let record = i
            .checked_mul(16)
            .and_then(|r| r.checked_add(12))
            .and_then(|r| r.checked_add(directory))
            .ok_or(FontCheck::Truncated)?;
        let tag = data.get(record..record.saturating_add(4)).ok_or(FontCheck::Truncated)?;
        let offset = be_u32(data, record.saturating_add(8)).ok_or(FontCheck::Truncated)?;
        let length = be_u32(data, record.saturating_add(12)).ok_or(FontCheck::Truncated)?;
        let end = u64::from(offset) + u64::from(length);
        if end > data.len() as u64 {
            return Err(FontCheck::Truncated);
        }
        for (seen, required) in found.iter_mut().zip(REQUIRED_TABLES.iter()) {
            *seen |= tag == required.as_slice();
        }
    }
    match REQUIRED_TABLES.iter().zip(found).find(|(_, seen)| !seen) {
        Some((tag, _)) => Err(FontCheck::MissingTable(*tag)),
        None => Ok(()),
    }
}

/// Reads a file and keeps it only if it passes [`check_font_data`].
fn read_usable(path: &Path) -> Option<Vec<u8>> {
    std::fs::read(path).ok().filter(|data| check_font_data(data).is_ok())
}

fn first_usable(paths: &[&str]) -> Option<Vec<u8>> {
    paths.iter().find_map(|p| read_usable(Path::new(p)))
}

#[cfg(windows)]
fn platform_font() -> Option<Vec<u8>> {
    let windows = std::env::var_os("WINDIR").map(PathBuf::from)?;
    ["DejaVuSans.ttf", "NotoSans-Regular.ttf", "segoeui.ttf"]
        .iter()
        .find_map(|name| read_usable(&windows.join("Fonts").join(name)))
}

#[cfg(not(windows))]
fn platform_font() -> Option<Vec<u8>> {
    None
}

/// Builds font definitions from installed fonts, or from the file named by
/// `NODECRAFT_UI_FONT`.
pub fn load_system_fonts() -> Result<FontDefinitions, String> {
    let override_path = std::env::var_os("NODECRAFT_UI_FONT");
    load_fonts(override_path.as_deref().map(Path::new))
}

/// Builds font definitions. An override that cannot be read or is not a
/// usable font is an error; it is never silently replaced.
pub fn load_fonts(override_path: Option<&Path>) -> Result<FontDefinitions, String> {
    let proportional = match override_path {
        Some(path) => {
            let data =
                std::fs::read(path).map_err(|error| format!("Could not read the font set by NODECRAFT_UI_FONT ({}).", error.kind()))?;
            check_font_data(&data).map_err(|problem| format!("The file set by NODECRAFT_UI_FONT cannot be used: {problem}."))?;
            Some(data)
        }
        None => None,
    }
    .or_else(|| first_usable(PROPORTIONAL))
    .or_else(platform_font)
    .ok_or_else(|| {
        "No usable user-installed font was found. Install an open-licensed sans serif \
         (for example DejaVu Sans or Noto Sans) or set NODECRAFT_UI_FONT to a .ttf file."
            .to_owned()
    })?;

    let mut defs = FontDefinitions::empty();
    defs.font_data.insert("ui".to_owned(), Arc::new(FontData::from_owned(proportional)));
    let mut mono_family = Vec::new();
    if let Some(mono) = first_usable(MONOSPACE) {
        defs.font_data.insert("mono".to_owned(), Arc::new(FontData::from_owned(mono)));
        mono_family.push("mono".to_owned());
    }
    mono_family.push("ui".to_owned());
    defs.families.insert(FontFamily::Proportional, vec!["ui".to_owned()]);
    defs.families.insert(FontFamily::Monospace, mono_family);
    Ok(defs)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A synthetic table directory with the given tables, each 4 bytes long.
    fn font_like(version: &[u8; 4], tags: &[&[u8; 4]]) -> Vec<u8> {
        let count = u16::try_from(tags.len()).unwrap_or(u16::MAX);
        let mut data = Vec::new();
        data.extend_from_slice(version);
        data.extend_from_slice(&count.to_be_bytes());
        data.extend_from_slice(&[0; 6]);
        let mut offset = 12 + 16 * u32::from(count);
        for tag in tags {
            data.extend_from_slice(*tag);
            data.extend_from_slice(&[0; 4]);
            data.extend_from_slice(&offset.to_be_bytes());
            data.extend_from_slice(&4u32.to_be_bytes());
            offset += 4;
        }
        data.resize(offset as usize, 0);
        data
    }

    const ALL: [&[u8; 4]; 5] = [b"cmap", b"head", b"hhea", b"hmtx", b"maxp"];

    #[test]
    fn font_check_accepts_structure_and_rejects_damage() {
        assert_eq!(check_font_data(&font_like(&[0, 1, 0, 0], &ALL)), Ok(()));
        assert_eq!(check_font_data(&font_like(b"OTTO", &ALL)), Ok(()));
        assert_eq!(check_font_data(b"plain text, not a font"), Err(FontCheck::NotAFont));
        assert_eq!(check_font_data(&[]), Err(FontCheck::NotAFont));
        assert_eq!(
            check_font_data(&font_like(&[0, 1, 0, 0], &[b"head", b"hhea", b"hmtx", b"maxp"])),
            Err(FontCheck::MissingTable(*b"cmap"))
        );
        // A table record that points past the end of the data.
        let mut cut = font_like(&[0, 1, 0, 0], &ALL);
        cut.truncate(cut.len() - 2);
        assert_eq!(check_font_data(&cut), Err(FontCheck::Truncated));
        // A directory that claims more records than the data holds.
        let mut short = font_like(&[0, 1, 0, 0], &ALL);
        short.truncate(40);
        assert_eq!(check_font_data(&short), Err(FontCheck::Truncated));
        // A collection header pointing at a valid directory, and one pointing nowhere.
        let inner = font_like(&[0, 1, 0, 0], &ALL);
        let mut ttc = b"ttcf".to_vec();
        ttc.extend_from_slice(&[0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 16]);
        let base = ttc.len() as u32;
        let mut shifted = inner.clone();
        // Table offsets are relative to the start of the file.
        for i in 0..ALL.len() {
            let at = 12 + 16 * i + 8;
            let old = u32::from_be_bytes([shifted[at], shifted[at + 1], shifted[at + 2], shifted[at + 3]]);
            shifted[at..at + 4].copy_from_slice(&(old + base).to_be_bytes());
        }
        ttc.extend_from_slice(&shifted);
        assert_eq!(check_font_data(&ttc), Ok(()));
        let mut dangling = ttc.clone();
        dangling[12..16].copy_from_slice(&u32::MAX.to_be_bytes());
        assert_eq!(check_font_data(&dangling), Err(FontCheck::Truncated));
    }

    #[test]
    fn unusable_font_override_is_a_clear_error_not_a_crash() {
        let path = std::env::temp_dir().join(format!("nodecraft-font-check-{}.ttf", std::process::id()));
        if let Err(e) = std::fs::write(&path, b"plain text, not a font") {
            panic!("could not write the synthetic test file: {e}");
        }
        let result = load_fonts(Some(&path));
        let _ = std::fs::remove_file(&path);
        match result {
            Ok(_) => panic!("a text file must not be accepted as the interface font"),
            Err(message) => {
                assert!(message.contains("NODECRAFT_UI_FONT"), "{message}");
                assert!(message.contains("not a TrueType or OpenType font"), "{message}");
            }
        }
        let missing = std::env::temp_dir().join(format!("nodecraft-font-missing-{}.ttf", std::process::id()));
        assert!(load_fonts(Some(&missing)).is_err_and(|m| m.contains("Could not read")));
    }
}
