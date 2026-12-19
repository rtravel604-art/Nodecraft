//! Tool properties panel: shows the active tool's settings form.

use eframe::egui::{self, Color32, RichText};
use nc_ui_model::i18n::Msg;
use nc_ui_model::tools::{
    CurveType, EraseMode, FillMode, GapTolerance, HandleMode, PointSelection, Rgba, SelectionMode, ToolId, descriptor,
};

use crate::app::PanelCtx;
use crate::style::c;

fn colour_edit(ui: &mut egui::Ui, value: &mut Rgba, label: egui::Id) {
    let [r, g, b, a] = value.0;
    let mut col = Color32::from_rgba_unmultiplied(r, g, b, a);
    if ui.color_edit_button_srgba(&mut col).labelled_by(label).changed() {
        value.0 = col.to_srgba_unmultiplied();
    }
    ui.label(RichText::new(format!("#{r:02X}{g:02X}{b:02X}")).monospace());
}

fn segmented<T: PartialEq + Copy>(ui: &mut egui::Ui, value: &mut T, options: &[(T, &str)]) {
    ui.horizontal(|ui| {
        for (v, label) in options {
            ui.selectable_value(value, *v, *label);
        }
    });
}

/// A setting the canvas does not perform yet: shown, but disabled, with the
/// reason on hover, as for the main toolbar's unavailable commands.
fn unavailable_checkbox(ui: &mut egui::Ui, value: &mut bool, label: &str, reason: &str) {
    ui.add_enabled(false, egui::Checkbox::new(value, label))
        .on_disabled_hover_text(reason);
}

/// An empty first-column cell. Unlike an empty label it adds nothing to the
/// accessibility tree.
fn empty_cell(ui: &mut egui::Ui) {
    let _ = ui.allocate_space(egui::Vec2::ZERO);
}

/// Shows a drop-down list named by the row's visible label. Choosing an option
/// closes the list; egui closes it on pointer clicks only, so keyboard and
/// assistive-technology choices would otherwise leave it open.
fn choice<T: PartialEq + Copy>(ui: &mut egui::Ui, salt: &str, label: egui::Id, value: &mut T, options: &[(T, &str)]) {
    let selected = options.iter().find(|(v, _)| *v == *value).map_or("", |(_, text)| *text);
    egui::ComboBox::from_id_salt(salt)
        .selected_text(selected)
        .show_ui(ui, |ui| {
            for (v, text) in options {
                if ui.selectable_value(value, *v, *text).clicked() {
                    ui.close();
                }
            }
        })
        .response
        .labelled_by(label);
}

pub fn ui(ui: &mut egui::Ui, ctx: &mut PanelCtx<'_>) {
    let theme = *ctx.theme;
    let lang = ctx.lang;
    let t = |m: Msg| m.text(lang);
    let d = descriptor(ctx.tools.active);
    ui.add_space(theme.sizes.space_3);
    ui.horizontal(|ui| {
        ui.heading(d.label.text(lang));
        ui.label(RichText::new(format!("({})", d.shortcut)).color(c(theme.colors.text_muted)));
    });
    ui.label(RichText::new(d.help.text(lang)).color(c(theme.colors.text_muted)));
    if ctx.tools.active == ToolId::Select {
        let mode = &mut ctx.tools.settings.select.mode;
        let before = *mode;
        ui.label(t(Msg::SelectionMode));
        ui.horizontal_wrapped(|ui| {
            for (value, label) in [
                (SelectionMode::Lasso, Msg::Lasso),
                (SelectionMode::PolygonalLasso, Msg::PolygonalLasso),
                (SelectionMode::Rectangle, Msg::Rectangle),
            ] {
                ui.selectable_value(mode, value, t(label));
            }
        });
        if before != *mode {
            ctx.canvas.gesture = None;
        }
        let hint = match mode {
            SelectionMode::Lasso => Some(Msg::LassoHint),
            SelectionMode::PolygonalLasso => Some(Msg::PolygonalLassoHint),
            SelectionMode::Rectangle => None,
        };
        if let Some(hint) = hint {
            ui.add(egui::Label::new(t(hint)).wrap());
        }
    }
    if ctx.tools.active == ToolId::ContourEdit {
        let mode = &mut ctx.tools.settings.point_edit.mode;
        let before = *mode;
        ui.label(t(Msg::SelectionMode));
        ui.horizontal_wrapped(|ui| {
            for (value, label) in [(SelectionMode::Lasso, Msg::Lasso), (SelectionMode::Rectangle, Msg::Rectangle)] {
                ui.selectable_value(mode, value, t(label));
            }
        });
        if before != *mode {
            ctx.canvas.points.cancel_drag();
        }
        ui.add(egui::Label::new(t(crate::point_edit::mode_hint(*mode))).wrap());
        ui.add(egui::Label::new(t(Msg::PointEditHint)).wrap());
    }
    ui.separator();

    let compact_paint = ui.available_width() < ui.spacing().slider_width + theme.sizes.space_5 * 7.0;
    let s = &mut ctx.tools.settings;
    egui::Grid::new(("tool_props", d.key))
        .num_columns(2)
        .spacing([theme.sizes.space_4, theme.sizes.space_3])
        .show(ui, |ui| {
            match ctx.tools.active {
                ToolId::Select => {
                    crate::select::properties(ui, ctx.scene, ctx.canvas, &mut s.select, ctx.intents, lang);
                }
                ToolId::Pencil => {
                    let l = ui.label(t(Msg::StrokeSize)).id;
                    ui.add(egui::Slider::new(&mut s.pencil.size, 0.5..=200.0).logarithmic(true).suffix(" px"))
                        .labelled_by(l);
                    ui.end_row();
                    let l = ui.label(t(Msg::Colour)).id;
                    ui.horizontal(|ui| colour_edit(ui, &mut s.pencil.colour, l));
                    ui.end_row();
                    let l = ui.label(t(Msg::Opacity)).id;
                    ui.add(egui::Slider::new(&mut s.pencil.opacity_pct, 0.0..=100.0).suffix(" %"))
                        .labelled_by(l);
                    ui.end_row();
                    let l = ui.label(t(Msg::Smoothing)).id;
                    ui.add(egui::Slider::new(&mut s.pencil.smoothing, 0.0..=100.0)).labelled_by(l);
                    ui.end_row();
                    empty_cell(ui);
                    // No tablet input exists yet, so pressure cannot change size.
                    unavailable_checkbox(ui, &mut s.pencil.pressure, t(Msg::PenPressure), t(Msg::NotInPrototype));
                    ui.end_row();
                }
                ToolId::Eraser => {
                    let l = ui.label(t(Msg::Size)).id;
                    ui.add(egui::Slider::new(&mut s.eraser.size, 1.0..=400.0).logarithmic(true).suffix(" px"))
                        .labelled_by(l);
                    ui.end_row();
                    let l = ui.label(t(Msg::EraseMode)).id;
                    // The canvas erases whole strokes only, so the mode is shown, not offered.
                    let mode = match s.eraser.mode {
                        EraseMode::WholeStroke => Msg::EraseWholeStroke,
                    };
                    ui.label(t(mode)).labelled_by(l);
                    ui.end_row();
                    empty_cell(ui);
                    unavailable_checkbox(ui, &mut s.eraser.pressure, t(Msg::PenPressure), t(Msg::NotInPrototype));
                    ui.end_row();
                }
                ToolId::Paint => {
                    let l = ui.label(t(Msg::FillColour)).id;
                    if compact_paint {
                        ui.end_row();
                    }
                    let [r, g, b, a] = s.paint.colour.0;
                    let mut rgb = [r, g, b];
                    ui.horizontal(|ui| {
                        ui.color_edit_button_srgb(&mut rgb).labelled_by(l);
                        let [r, g, b] = rgb;
                        ui.label(RichText::new(format!("#{r:02X}{g:02X}{b:02X}")).monospace());
                    });
                    let [r, g, b] = rgb;
                    s.paint.colour.0 = [r, g, b, a];
                    ui.end_row();
                    let [r, g, b, a] = s.paint.colour.0;
                    let mut alpha = a;
                    let l = ui.label(t(Msg::PaintOpacity)).id;
                    if compact_paint {
                        ui.end_row();
                    }
                    if ui.add(egui::Slider::new(&mut alpha, 0..=255)).labelled_by(l).changed() {
                        s.paint.colour.0 = [r, g, b, alpha];
                    }
                    ui.end_row();
                    let l = ui.label(t(Msg::SelectionMode)).id;
                    if compact_paint {
                        ui.end_row();
                    }
                    choice(
                        ui,
                        "paint_selection",
                        l,
                        &mut s.paint.selection,
                        &[
                            (SelectionMode::Lasso, t(Msg::PaintFreehandLasso)),
                            (SelectionMode::Rectangle, t(Msg::Rectangle)),
                            (SelectionMode::PolygonalLasso, t(Msg::PolygonalLasso)),
                        ],
                    );
                    ui.end_row();
                    let l = ui.label(t(Msg::PaintMode)).id;
                    if compact_paint {
                        ui.end_row();
                    }
                    choice(
                        ui,
                        "fill_mode",
                        l,
                        &mut s.paint.mode,
                        &[
                            (FillMode::Both, t(Msg::ToolPaint)),
                            (FillMode::Recolour, t(Msg::PaintRecolour)),
                            (FillMode::Empty, t(Msg::PaintEmpty)),
                        ],
                    );
                    ui.end_row();
                    let l = ui.label(t(Msg::GapTolerance)).id;
                    if compact_paint {
                        ui.end_row();
                    }
                    choice(
                        ui,
                        "gap_tolerance",
                        l,
                        &mut s.paint.gap,
                        &[
                            (GapTolerance::None, t(Msg::GapNone)),
                            (GapTolerance::Small, t(Msg::GapSmall)),
                            (GapTolerance::Medium, t(Msg::GapMedium)),
                            (GapTolerance::Large, t(Msg::GapLarge)),
                        ],
                    );
                    ui.end_row();
                }
                ToolId::ContourEdit => {
                    ui.label(t(Msg::PointSelection));
                    segmented(
                        ui,
                        &mut s.point_edit.selection,
                        &[
                            (PointSelection::Single, t(Msg::PointSingle)),
                            (PointSelection::Add, t(Msg::PointAdd)),
                        ],
                    );
                    ui.end_row();
                    ui.label(t(Msg::CurveType));
                    segmented(
                        ui,
                        &mut s.point_edit.curve,
                        &[(CurveType::Smooth, t(Msg::CurveSmooth)), (CurveType::Corner, t(Msg::CurveCorner))],
                    );
                    ui.end_row();
                    ui.label(t(Msg::HandleEditing));
                    segmented(
                        ui,
                        &mut s.point_edit.handles,
                        &[
                            (HandleMode::Linked, t(Msg::HandleLinked)),
                            (HandleMode::Independent, t(Msg::HandleIndependent)),
                        ],
                    );
                    ui.end_row();
                    let l = ui.label(t(Msg::Smoothing)).id;
                    ui.add(egui::Slider::new(&mut s.point_edit.smoothing, 0.0..=100.0)).labelled_by(l);
                    ui.end_row();
                }
            }
        });
    if ctx.tools.active == ToolId::Paint {
        let mode = ctx.tools.settings.paint.selection;
        let hint = match mode {
            SelectionMode::Lasso => Msg::PaintLassoHint,
            SelectionMode::Rectangle => Msg::PaintRectangleHint,
            SelectionMode::PolygonalLasso => Msg::PaintPolygonHint,
        };
        ui.add(egui::Label::new(t(hint)).wrap());
        if ui
            .button(t(Msg::PaintKeyboardTarget))
            .on_hover_text(t(Msg::PaintKeyboardHint))
            .clicked()
        {
            ctx.canvas.paint.focus_requested = true;
            // The canvas may already have drawn in this dock pass. Schedule
            // the focus handoff even if the window receives no further input.
            ui.ctx().request_repaint();
        }
        ctx.canvas.paint.finish_control = None;
        if mode == SelectionMode::PolygonalLasso {
            let finish = ui.add_enabled(ctx.canvas.paint.has_polygon(), egui::Button::new(t(Msg::PaintFinishPolygon)));
            ctx.canvas.paint.finish_control = Some((finish.id, finish.rect));
            if finish.clicked() {
                ctx.canvas.paint.finish_requested = true;
                ui.ctx().request_repaint();
            }
        }
        if ui.button(t(Msg::PaintCancelGesture)).clicked() && ctx.canvas.paint.cancel() {
            ctx.intents.push(crate::app::Intent::Status(Msg::PaintCancelled));
        }
        ui.add(egui::Label::new(t(Msg::PaintGapHint)).wrap());
        crate::paint::gap_properties(ui, ctx);
    }
    ui.add_space(theme.sizes.space_5);
    ui.add(
        egui::Label::new(
            RichText::new(t(Msg::PrototypeSettingsNote))
                .small()
                .color(c(theme.colors.text_muted)),
        )
        .wrap(),
    );
}
