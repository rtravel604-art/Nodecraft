//! Design tokens for the Nodecraft UI prototype.
//!
//! The tokens are toolkit-free so they can be tested without a window. The
//! shell maps them onto the UI toolkit's style. All values are original to
//! Nodecraft; see `docs/design-system.md` in the prototype proposal.

#![forbid(unsafe_code)]

/// An sRGB colour with 8-bit channels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    /// Builds a colour from a `0xRRGGBB` value.
    pub const fn hex(value: u32) -> Self {
        Self {
            r: ((value >> 16) & 0xFF) as u8,
            g: ((value >> 8) & 0xFF) as u8,
            b: (value & 0xFF) as u8,
        }
    }

    /// Relative luminance as defined by WCAG 2.x.
    pub fn luminance(self) -> f64 {
        fn channel(c: u8) -> f64 {
            let c = f64::from(c) / 255.0;
            if c <= 0.039_28 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(self.r) + 0.7152 * channel(self.g) + 0.0722 * channel(self.b)
    }

    /// WCAG contrast ratio between two colours (1.0 to 21.0).
    pub fn contrast(self, other: Self) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
        (hi + 0.05) / (lo + 0.05)
    }
}

/// Which theme is active.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ThemeKind {
    #[default]
    Dark,
    Light,
}

impl ThemeKind {
    pub fn toggled(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

/// Colour tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colors {
    pub bg_app: Rgb,
    pub bg_panel: Rgb,
    pub bg_raised: Rgb,
    pub bg_hover: Rgb,
    pub bg_pressed: Rgb,
    pub bg_selected: Rgb,
    pub border: Rgb,
    pub border_strong: Rgb,
    pub text: Rgb,
    pub text_muted: Rgb,
    pub text_disabled: Rgb,
    pub accent: Rgb,
    pub accent_text: Rgb,
    pub focus: Rgb,
    pub danger: Rgb,
    pub canvas_paper: Rgb,
    pub canvas_outside: Rgb,
    pub timeline_exposure: Rgb,
    pub timeline_key: Rgb,
    pub prototype_badge: Rgb,
}

/// Size and spacing tokens, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sizes {
    pub space_1: f32,
    pub space_2: f32,
    pub space_3: f32,
    pub space_4: f32,
    pub space_5: f32,
    pub radius_sm: f32,
    pub radius_md: f32,
    pub control: f32,
    pub row_layer: f32,
    pub tool: f32,
    pub icon: f32,
    pub focus_ring: f32,
    pub panel_toolbar: f32,
    pub timeline_ruler: f32,
}

/// Typography tokens, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Typography {
    pub body: f32,
    pub small: f32,
    pub label: f32,
    pub heading: f32,
    pub mono: f32,
}

/// A complete theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub kind: ThemeKind,
    pub colors: Colors,
    pub sizes: Sizes,
    pub type_scale: Typography,
}

const SIZES: Sizes = Sizes {
    space_1: 2.0,
    space_2: 4.0,
    space_3: 8.0,
    space_4: 12.0,
    space_5: 16.0,
    radius_sm: 3.0,
    radius_md: 5.0,
    control: 24.0,
    row_layer: 28.0,
    tool: 36.0,
    icon: 18.0,
    focus_ring: 2.0,
    panel_toolbar: 30.0,
    timeline_ruler: 22.0,
};

const TYPE_SCALE: Typography = Typography {
    body: 13.0,
    small: 11.0,
    label: 12.0,
    heading: 14.0,
    mono: 12.0,
};

impl Theme {
    pub fn new(kind: ThemeKind) -> Self {
        match kind {
            ThemeKind::Dark => Self::dark(),
            ThemeKind::Light => Self::light(),
        }
    }

    pub fn dark() -> Self {
        Self {
            kind: ThemeKind::Dark,
            colors: Colors {
                bg_app: Rgb::hex(0x1B1D21),
                bg_panel: Rgb::hex(0x23262B),
                bg_raised: Rgb::hex(0x2C3036),
                bg_hover: Rgb::hex(0x343941),
                bg_pressed: Rgb::hex(0x3D434C),
                bg_selected: Rgb::hex(0x1A3F4F),
                border: Rgb::hex(0x3A3F47),
                border_strong: Rgb::hex(0x808995),
                text: Rgb::hex(0xE7E9EC),
                text_muted: Rgb::hex(0xA9AFB8),
                text_disabled: Rgb::hex(0x6D747D),
                accent: Rgb::hex(0x3FB6C9),
                accent_text: Rgb::hex(0x0D1A1E),
                focus: Rgb::hex(0xFFC94D),
                danger: Rgb::hex(0xF07067),
                canvas_paper: Rgb::hex(0xFFFFFF),
                canvas_outside: Rgb::hex(0x2A2D32),
                timeline_exposure: Rgb::hex(0x4C7FA8),
                timeline_key: Rgb::hex(0xE7E9EC),
                prototype_badge: Rgb::hex(0xE0A43A),
            },
            sizes: SIZES,
            type_scale: TYPE_SCALE,
        }
    }

    pub fn light() -> Self {
        Self {
            kind: ThemeKind::Light,
            colors: Colors {
                bg_app: Rgb::hex(0xEEF0F3),
                bg_panel: Rgb::hex(0xF8F9FA),
                bg_raised: Rgb::hex(0xFFFFFF),
                bg_hover: Rgb::hex(0xE4E8ED),
                bg_pressed: Rgb::hex(0xD6DCE3),
                bg_selected: Rgb::hex(0xCDE8F2),
                border: Rgb::hex(0xC5CBD3),
                border_strong: Rgb::hex(0x6E7782),
                text: Rgb::hex(0x1C1F23),
                text_muted: Rgb::hex(0x4D555F),
                text_disabled: Rgb::hex(0x8D949C),
                accent: Rgb::hex(0x0F7489),
                accent_text: Rgb::hex(0xFFFFFF),
                focus: Rgb::hex(0xB24E00),
                danger: Rgb::hex(0xB3261E),
                canvas_paper: Rgb::hex(0xFFFFFF),
                canvas_outside: Rgb::hex(0xC9CED5),
                timeline_exposure: Rgb::hex(0x3D72A3),
                timeline_key: Rgb::hex(0x1C1F23),
                prototype_badge: Rgb::hex(0x8A5A00),
            },
            sizes: SIZES,
            type_scale: TYPE_SCALE,
        }
    }

    /// Text/background pairs that must reach 4.5:1 (WCAG AA normal text).
    pub fn text_pairs(&self) -> Vec<(&'static str, Rgb, Rgb)> {
        let c = &self.colors;
        let mut pairs = Vec::new();
        for (bg_name, bg) in [
            ("bg.app", c.bg_app),
            ("bg.panel", c.bg_panel),
            ("bg.raised", c.bg_raised),
            ("bg.hover", c.bg_hover),
            ("bg.selected", c.bg_selected),
        ] {
            pairs.push((bg_name, c.text, bg));
            pairs.push((bg_name, c.text_muted, bg));
        }
        pairs.push(("accent", c.accent_text, c.accent));
        pairs
    }

    /// Meaningful non-text pairs that must reach 3:1 (WCAG 1.4.11).
    pub fn control_pairs(&self) -> Vec<(&'static str, Rgb, Rgb)> {
        let c = &self.colors;
        let mut pairs = Vec::new();
        for (bg_name, bg) in [
            ("bg.app", c.bg_app),
            ("bg.panel", c.bg_panel),
            ("bg.raised", c.bg_raised),
            ("bg.selected", c.bg_selected),
        ] {
            pairs.push((bg_name, c.focus, bg));
            pairs.push((bg_name, c.border_strong, bg));
        }
        for (bg_name, bg) in [("bg.app", c.bg_app), ("bg.panel", c.bg_panel)] {
            pairs.push((bg_name, c.accent, bg));
            pairs.push((bg_name, c.timeline_exposure, bg));
        }
        pairs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_matches_wcag_reference_points() {
        let black = Rgb::hex(0x000000);
        let white = Rgb::hex(0xFFFFFF);
        assert!((black.contrast(white) - 21.0).abs() < 1e-9);
        assert!((white.contrast(white) - 1.0).abs() < 1e-9);
        // Symmetric.
        let a = Rgb::hex(0x3FB6C9);
        assert!((a.contrast(black) - black.contrast(a)).abs() < 1e-12);
    }

    #[test]
    fn both_themes_meet_contrast_targets() {
        let mut failures = Vec::new();
        for theme in [Theme::dark(), Theme::light()] {
            for (bg, fg, bgc) in theme.text_pairs() {
                let ratio = fg.contrast(bgc);
                if ratio < 4.5 {
                    failures.push(format!("{:?} text on {bg}: {ratio:.2}", theme.kind));
                }
            }
            for (bg, fg, bgc) in theme.control_pairs() {
                let ratio = fg.contrast(bgc);
                if ratio < 3.0 {
                    failures.push(format!("{:?} control on {bg}: {ratio:.2}", theme.kind));
                }
            }
        }
        assert!(failures.is_empty(), "contrast failures: {failures:#?}");
    }
}
