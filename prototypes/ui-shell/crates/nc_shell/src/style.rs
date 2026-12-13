//! Maps `nc_theme` tokens onto egui's style.

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle};
use nc_theme::{Rgb, Theme};

pub fn c(rgb: Rgb) -> Color32 {
    Color32::from_rgb(rgb.r, rgb.g, rgb.b)
}

pub fn apply(ctx: &egui::Context, theme: &Theme) {
    let col = &theme.colors;
    let s = &theme.sizes;
    let t = &theme.type_scale;
    let radius = CornerRadius::same(s.radius_sm as u8);
    ctx.global_style_mut(|style| {
        let mut v = if theme.kind == nc_theme::ThemeKind::Dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        v.override_text_color = Some(c(col.text));
        v.weak_text_color = Some(c(col.text_muted));
        v.panel_fill = c(col.bg_panel);
        v.window_fill = c(col.bg_panel);
        v.window_stroke = Stroke::new(1.0, c(col.border));
        v.faint_bg_color = c(col.bg_app);
        v.extreme_bg_color = c(col.bg_raised);
        v.text_edit_bg_color = Some(c(col.bg_raised));
        v.hyperlink_color = c(col.accent);
        v.error_fg_color = c(col.danger);
        v.warn_fg_color = c(col.prototype_badge);
        v.selection.bg_fill = c(col.bg_selected);
        v.selection.stroke = Stroke::new(1.0, c(col.text));
        v.window_corner_radius = CornerRadius::same(s.radius_md as u8);
        v.menu_corner_radius = CornerRadius::same(s.radius_md as u8);

        let w = &mut v.widgets;
        w.noninteractive.bg_fill = c(col.bg_panel);
        w.noninteractive.weak_bg_fill = c(col.bg_panel);
        w.noninteractive.bg_stroke = Stroke::new(1.0, c(col.border));
        w.noninteractive.fg_stroke = Stroke::new(1.0, c(col.text));
        w.noninteractive.corner_radius = radius;

        w.inactive.bg_fill = c(col.bg_raised);
        w.inactive.weak_bg_fill = c(col.bg_raised);
        w.inactive.bg_stroke = Stroke::new(1.0, c(col.border_strong));
        w.inactive.fg_stroke = Stroke::new(1.0, c(col.text));
        w.inactive.corner_radius = radius;

        w.hovered.bg_fill = c(col.bg_hover);
        w.hovered.weak_bg_fill = c(col.bg_hover);
        w.hovered.bg_stroke = Stroke::new(1.0, c(col.border_strong));
        w.hovered.fg_stroke = Stroke::new(1.5, c(col.text));
        w.hovered.corner_radius = radius;
        w.hovered.expansion = 0.0;

        w.active.bg_fill = c(col.bg_pressed);
        w.active.weak_bg_fill = c(col.bg_pressed);
        w.active.bg_stroke = Stroke::new(1.0, c(col.border_strong));
        w.active.fg_stroke = Stroke::new(1.5, c(col.text));
        w.active.corner_radius = radius;
        w.active.expansion = 0.0;

        w.open.bg_fill = c(col.bg_pressed);
        w.open.weak_bg_fill = c(col.bg_pressed);
        w.open.fg_stroke = Stroke::new(1.0, c(col.text));
        w.open.corner_radius = radius;

        style.visuals = v;
        style.spacing.item_spacing = egui::vec2(s.space_3, s.space_2 + 2.0);
        style.spacing.button_padding = egui::vec2(s.space_3, s.space_2);
        style.spacing.interact_size.y = s.control;
        style.text_styles = [
            (TextStyle::Small, FontId::new(t.small, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(t.body, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(t.body, FontFamily::Proportional)),
            (TextStyle::Heading, FontId::new(t.heading, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(t.mono, FontFamily::Monospace)),
        ]
        .into();
    });
}

/// Draws the visible focus ring around whichever widget has keyboard focus.
/// egui's own focus styling is subtle, so the shell adds a token-coloured
/// ring with an offset, as required by the accessibility rules.
pub fn paint_focus_ring(ctx: &egui::Context, theme: &Theme) {
    let Some(id) = ctx.memory(|m| m.focused()) else {
        return;
    };
    let Some(resp) = ctx.read_response(id) else {
        return;
    };
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("nc_focus_ring")));
    let ring = resp.rect.expand(theme.sizes.focus_ring);
    painter.rect_stroke(
        ring,
        CornerRadius::same(theme.sizes.radius_md as u8),
        Stroke::new(theme.sizes.focus_ring, c(theme.colors.focus)),
        egui::StrokeKind::Outside,
    );
}
