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
    ui.separator();

    let s = &mut ctx.tools.settings;
    egui::Grid::new(("tool_props", d.key))
        .num_columns(2)
        .spacing([theme.sizes.space_4, theme.sizes.space_3])
        .show(ui, |ui| {
            match ctx.tools.active {
                ToolId::Select => {
                    ui.label(t(Msg::SelectionMode));
                    segmented(
                        ui,
                        &mut s.select.mode,
                        &[(SelectionMode::Lasso, t(Msg::Lasso)), (SelectionMode::Rectangle, t(Msg::Rectangle))],
                    );
                    ui.end_row();
                    // No selection exists in the prototype, so transform fields are
                    // disabled and say why instead of pretending to work.
                    ui.add_enabled_ui(false, |ui| {
                        ui.label(t(Msg::Position));
                    });
                    ui.add_enabled_ui(false, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(egui::DragValue::new(&mut s.select.position[0]).prefix("X ").suffix(" px"))
                                .accessible_name(format!("{} X", t(Msg::Position)));
                            ui.add(egui::DragValue::new(&mut s.select.position[1]).prefix("Y ").suffix(" px"))
                                .accessible_name(format!("{} Y", t(Msg::Position)));
                        })
                        .response
                        .on_disabled_hover_text(t(Msg::NothingSelected));
                    });
                    ui.end_row();
                    let rotation = ui.add_enabled_ui(false, |ui| ui.label(t(Msg::Rotation)).id).inner;
                    ui.add_enabled_ui(false, |ui| {
                        ui.add(egui::DragValue::new(&mut s.select.rotation_deg).range(-360.0..=360.0).suffix("°"))
                            .labelled_by(rotation);
                    });
                    ui.end_row();
                    ui.add_enabled_ui(false, |ui| {
                        ui.label(t(Msg::Scale));
                    });
                    ui.add_enabled_ui(false, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::DragValue::new(&mut s.select.scale_pct[0])
                                    .range(1.0..=10_000.0)
                                    .prefix("X ")
                                    .suffix(" %"),
                            )
                            .accessible_name(format!("{} X", t(Msg::Scale)));
                            ui.add(
                                egui::DragValue::new(&mut s.select.scale_pct[1])
                                    .range(1.0..=10_000.0)
                                    .prefix("Y ")
                                    .suffix(" %"),
                            )
                            .accessible_name(format!("{} Y", t(Msg::Scale)));
                            ui.checkbox(&mut s.select.lock_ratio, t(Msg::LockRatio));
                        });
                    });
                    ui.end_row();
                    empty_cell(ui);
                    ui.label(RichText::new(t(Msg::NothingSelected)).italics().color(c(theme.colors.text_muted)));
                    ui.end_row();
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
                    ui.horizontal(|ui| colour_edit(ui, &mut s.paint.colour, l));
                    ui.end_row();
                    let l = ui.label(t(Msg::FillMode)).id;
                    choice(
                        ui,
                        "fill_mode",
                        l,
                        &mut s.paint.mode,
                        &[
                            (FillMode::Empty, t(Msg::FillEmpty)),
                            (FillMode::Recolour, t(Msg::FillRecolour)),
                            (FillMode::Both, t(Msg::FillBoth)),
                        ],
                    );
                    ui.end_row();
                    let l = ui.label(t(Msg::GapTolerance)).id;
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
                }
            }
        });
    ui.add_space(theme.sizes.space_5);
    ui.label(
        RichText::new(t(Msg::PrototypeSettingsNote))
            .small()
            .color(c(theme.colors.text_muted)),
    );
}
