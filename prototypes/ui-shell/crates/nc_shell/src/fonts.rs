//! Runtime loading of user-installed fonts.
//!
//! No font files ship with the prototype (AGENTS.md §3 requires an ADR before
//! adding fonts). egui's bundled fonts are disabled; this module looks for an
//! user-installed sans serif instead, or the file named by
//! `NODECRAFT_UI_FONT`.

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

fn first_readable(paths: &[&str]) -> Option<Vec<u8>> {
    paths.iter().find_map(|p| std::fs::read(p).ok())
}

#[cfg(windows)]
fn platform_font() -> Option<Vec<u8>> {
    let windows = std::env::var_os("WINDIR").map(PathBuf::from)?;
    ["DejaVuSans.ttf", "NotoSans-Regular.ttf", "segoeui.ttf"]
        .iter()
        .find_map(|name| std::fs::read(windows.join("Fonts").join(name)).ok())
}

#[cfg(not(windows))]
fn platform_font() -> Option<Vec<u8>> {
    None
}

/// Builds font definitions from installed fonts.
pub fn load_system_fonts() -> Result<FontDefinitions, String> {
    let override_path = std::env::var_os("NODECRAFT_UI_FONT");
    let proportional = match &override_path {
        Some(path) => {
            Some(std::fs::read(path).map_err(|error| format!("Could not read the font set by NODECRAFT_UI_FONT: {:?}.", error.kind()))?)
        }
        None => None,
    }
    .or_else(|| first_readable(PROPORTIONAL))
    .or_else(platform_font)
    .ok_or_else(|| {
        "No usable user-installed font was found. Install an open-licensed sans serif \
         (for example DejaVu Sans or Noto Sans) or set NODECRAFT_UI_FONT to a .ttf file."
            .to_owned()
    })?;

    let mut defs = FontDefinitions::empty();
    defs.font_data.insert("ui".to_owned(), Arc::new(FontData::from_owned(proportional)));
    let mut mono_family = Vec::new();
    if let Some(mono) = first_readable(MONOSPACE) {
        defs.font_data.insert("mono".to_owned(), Arc::new(FontData::from_owned(mono)));
        mono_family.push("mono".to_owned());
    }
    mono_family.push("ui".to_owned());
    defs.families.insert(FontFamily::Proportional, vec!["ui".to_owned()]);
    defs.families.insert(FontFamily::Monospace, mono_family);
    Ok(defs)
}
