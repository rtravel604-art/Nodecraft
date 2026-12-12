//! Tool properties panel: shows the active tool's settings form.

use eframe::egui::{self, Color32, RichText};
use nc_ui_model::i18n::Msg;
use nc_ui_model::tools::{
    CurveType, EraseMode, FillMode, GapTolerance, HandleMode, PointSelection, Rgba, SelectionMode, ToolId, descriptor,
};

use crate::app::PanelCtx;
use crate::style::c;

fn colour_edit(ui: &mut egui::Ui, value: &mut Rgba) {
    let [r, g, b, a] = value.0;
    let mut col = Color32::from_rgba_unmultiplied(r, g, b, a);
    if ui.color_edit_button_srgba(&mut col).changed() {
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
                            ui.add(egui::DragValue::new(&mut s.select.position[0]).prefix("X ").suffix(" px"));
                            ui.add(egui::DragValue::new(&mut s.select.position[1]).prefix("Y ").suffix(" px"));
                        })
                        .response
                        .on_disabled_hover_text(t(Msg::NothingSelected));
                    });
                    ui.end_row();
                    ui.add_enabled_ui(false, |ui| {
                        ui.label(t(Msg::Rotation));
                    });
                    ui.add_enabled_ui(false, |ui| {
                        ui.add(egui::DragValue::new(&mut s.select.rotation_deg).range(-360.0..=360.0).suffix("°"));
                    });
                    ui.end_row();
                    ui.add_enabled_ui(false, |ui| {
                        ui.label(t(Msg::Scale));
                    });
                    ui.add_enabled_ui(false, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(egui::DragValue::new(&mut s.select.scale_pct[0]).range(1.0..=10_000.0).suffix(" %"));
                            ui.add(egui::DragValue::new(&mut s.select.scale_pct[1]).range(1.0..=10_000.0).suffix(" %"));
                            ui.checkbox(&mut s.select.lock_ratio, t(Msg::LockRatio));
                        });
                    });
                    ui.end_row();
                    ui.label("");
                    ui.label(RichText::new(t(Msg::NothingSelected)).italics().color(c(theme.colors.text_muted)));
                    ui.end_row();
                }
                ToolId::Pencil => {
                    ui.label(t(Msg::StrokeSize));
                    ui.add(egui::Slider::new(&mut s.pencil.size, 0.5..=200.0).logarithmic(true).suffix(" px"));
                    ui.end_row();
                    ui.label(t(Msg::Colour));
                    ui.horizontal(|ui| colour_edit(ui, &mut s.pencil.colour));
                    ui.end_row();
                    ui.label(t(Msg::Opacity));
                    ui.add(egui::Slider::new(&mut s.pencil.opacity_pct, 0.0..=100.0).suffix(" %"));
                    ui.end_row();
                    ui.label(t(Msg::Smoothing));
                    ui.add(egui::Slider::new(&mut s.pencil.smoothing, 0.0..=100.0));
                    ui.end_row();
                    ui.label("");
                    ui.checkbox(&mut s.pencil.pressure, t(Msg::PenPressure));
                    ui.end_row();
                }
                ToolId::Eraser => {
                    ui.label(t(Msg::Size));
                    ui.add(egui::Slider::new(&mut s.eraser.size, 1.0..=400.0).logarithmic(true).suffix(" px"));
                    ui.end_row();
                    ui.label(t(Msg::EraseMode));
                    egui::ComboBox::from_id_salt("erase_mode")
                        .selected_text(match s.eraser.mode {
                            EraseMode::WholeStroke => t(Msg::EraseWholeStroke),
                            EraseMode::Partial => t(Msg::ErasePartial),
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut s.eraser.mode, EraseMode::WholeStroke, t(Msg::EraseWholeStroke));
                            ui.selectable_value(&mut s.eraser.mode, EraseMode::Partial, t(Msg::ErasePartial));
                        });
                    ui.end_row();
                    ui.label("");
                    ui.checkbox(&mut s.eraser.pressure, t(Msg::PenPressure));
                    ui.end_row();
                }
                ToolId::Paint => {
                    ui.label(t(Msg::FillColour));
                    ui.horizontal(|ui| colour_edit(ui, &mut s.paint.colour));
                    ui.end_row();
                    ui.label(t(Msg::FillMode));
                    egui::ComboBox::from_id_salt("fill_mode")
                        .selected_text(match s.paint.mode {
                            FillMode::Empty => t(Msg::FillEmpty),
                            FillMode::Recolour => t(Msg::FillRecolour),
                            FillMode::Both => t(Msg::FillBoth),
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut s.paint.mode, FillMode::Empty, t(Msg::FillEmpty));
                            ui.selectable_value(&mut s.paint.mode, FillMode::Recolour, t(Msg::FillRecolour));
                            ui.selectable_value(&mut s.paint.mode, FillMode::Both, t(Msg::FillBoth));
                        });
                    ui.end_row();
                    ui.label(t(Msg::GapTolerance));
                    egui::ComboBox::from_id_salt("gap_tolerance")
                        .selected_text(match s.paint.gap {
                            GapTolerance::None => t(Msg::GapNone),
                            GapTolerance::Small => t(Msg::GapSmall),
                            GapTolerance::Medium => t(Msg::GapMedium),
                            GapTolerance::Large => t(Msg::GapLarge),
                        })
                        .show_ui(ui, |ui| {
                            for (v, m) in [
                                (GapTolerance::None, Msg::GapNone),
                                (GapTolerance::Small, Msg::GapSmall),
                                (GapTolerance::Medium, Msg::GapMedium),
                                (GapTolerance::Large, Msg::GapLarge),
                            ] {
                                ui.selectable_value(&mut s.paint.gap, v, t(m));
                            }
                        });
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
