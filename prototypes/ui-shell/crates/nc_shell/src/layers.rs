//! Layers panel. Shares row order, row height, active row and vertical
//! scroll with the timeline through `RowsView`.

use eframe::egui::{self, Rect, RichText, Sense, Stroke, vec2};
use nc_ui_model::i18n::Msg;
use nc_ui_model::scene::SceneCommand;

use crate::app::{Intent, PanelCtx};
use crate::icons::{ButtonState, Icon, icon_button};
use crate::style::c;

/// Height reserved under the rows so the visible area matches the timeline,
/// which has a horizontal scrollbar.
pub fn bottom_reserve(ui: &egui::Ui) -> f32 {
    ui.spacing().scroll.allocated_width()
}

pub fn ui(ui: &mut egui::Ui, ctx: &mut PanelCtx<'_>) {
    let theme = *ctx.theme;
    let col = theme.colors;
    let sizes = theme.sizes;
    let width = ui.available_width();

    // Toolbar row (same height as the timeline transport row).
    ui.allocate_ui_with_layout(
        vec2(width, sizes.panel_toolbar),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = sizes.space_1;
            let on = ButtonState {
                toggled: None,
                enabled: true,
            };
            let can_delete = ctx.scene.layers().len() > 1;
            let b = |ui: &mut egui::Ui, icon, m: Msg, state| {
                let label = m.text(ctx.lang);
                icon_button(ui, &theme, icon, label, label, sizes.control + 2.0, state)
            };
            if b(ui, Icon::Add, Msg::NewVectorLayer, on).on_hover_text("Ctrl+Shift+N").clicked() {
                ctx.intents.push(Intent::NewLayer);
            }
            if b(ui, Icon::Duplicate, Msg::DuplicateLayer, on).clicked() {
                ctx.intents.push(Intent::DuplicateActive);
            }
            if b(ui, Icon::Up, Msg::MoveLayerUp, on).clicked() {
                ctx.intents.push(Intent::MoveActive(-1));
            }
            if b(ui, Icon::Down, Msg::MoveLayerDown, on).clicked() {
                ctx.intents.push(Intent::MoveActive(1));
            }
            if b(
                ui,
                Icon::Delete,
                Msg::DeleteLayer,
                ButtonState {
                    toggled: None,
                    enabled: can_delete,
                },
            )
            .clicked()
            {
                ctx.intents.push(Intent::DeleteActive);
            }
        },
    );

    // Header row aligned with the timeline ruler.
    let (header, _) = ui.allocate_exact_size(vec2(width, sizes.timeline_ruler), Sense::hover());
    ui.painter().rect_filled(header, 0.0, c(col.bg_app));
    ui.painter().text(
        header.left_center() + vec2(sizes.space_3, 0.0),
        egui::Align2::LEFT_CENTER,
        ctx.t(Msg::PanelLayers),
        egui::FontId::proportional(theme.type_scale.small),
        c(col.text_muted),
    );

    let rows_h = ctx.rows.row_height;
    let height = (ui.available_height() - bottom_reserve(ui)).max(rows_h);
    let out = egui::ScrollArea::vertical()
        .id_salt("nc_layer_rows")
        .max_height(height)
        .auto_shrink([false, false])
        .vertical_scroll_offset(ctx.rows.scroll_y)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            for layer in ctx.scene.layers() {
                let (row, row_resp) = ui.allocate_exact_size(vec2(width, rows_h), Sense::click());
                let active = ctx.rows.active == Some(layer.id);
                if active {
                    ui.painter().rect_filled(row, 0.0, c(col.bg_selected));
                    ui.painter()
                        .rect_filled(Rect::from_min_size(row.min, vec2(3.0, rows_h)), 0.0, c(col.accent));
                } else if row_resp.hovered() {
                    ui.painter().rect_filled(row, 0.0, c(col.bg_hover));
                }
                ui.painter()
                    .hline(row.x_range(), row.bottom() - 0.5, Stroke::new(1.0, c(col.border)));

                let state_text = format!(
                    "{}, {}, {}",
                    layer.name,
                    if layer.visible { ctx.t(Msg::Visible) } else { ctx.t(Msg::Hidden) },
                    if layer.locked { ctx.t(Msg::Locked) } else { ctx.t(Msg::Unlocked) }
                );
                row_resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Row, true, active, &state_text));
                if row_resp.clicked() {
                    ctx.rows.active = Some(layer.id);
                }
                if row_resp.double_clicked() {
                    ctx.intents.push(Intent::StartRename(layer.id));
                }

                let inner = row.shrink2(vec2(sizes.space_2, 2.0));
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(inner)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = sizes.space_1;
                        ui.add_space(sizes.space_2);
                        let vis_label = format!("{} — {}", ctx.t(Msg::Visible), layer.name);
                        let v = icon_button(
                            ui,
                            &theme,
                            if layer.visible { Icon::Eye } else { Icon::EyeOff },
                            &vis_label,
                            ctx.t(Msg::Visible),
                            rows_h - 4.0,
                            ButtonState {
                                toggled: Some(layer.visible),
                                enabled: true,
                            },
                        );
                        if v.clicked() {
                            ctx.intents.push(Intent::Scene(SceneCommand::SetVisible(layer.id, !layer.visible)));
                        }
                        let lock_label = format!("{} — {}", ctx.t(Msg::Locked), layer.name);
                        let l = icon_button(
                            ui,
                            &theme,
                            if layer.locked { Icon::Lock } else { Icon::Unlock },
                            &lock_label,
                            ctx.t(Msg::Locked),
                            rows_h - 4.0,
                            ButtonState {
                                toggled: Some(layer.locked),
                                enabled: true,
                            },
                        );
                        if l.clicked() {
                            ctx.intents.push(Intent::Scene(SceneCommand::SetLocked(layer.id, !layer.locked)));
                        }
                        ui.add_space(sizes.space_2);
                        match ctx.renaming.as_mut() {
                            Some((id, text)) if *id == layer.id => {
                                let r = ui.add(egui::TextEdit::singleline(text).desired_width(ui.available_width() - 4.0));
                                r.request_focus();
                                let (enter, esc) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
                                if esc {
                                    *ctx.renaming = None;
                                } else if enter || r.lost_focus() {
                                    let (id, text) = (*id, text.clone());
                                    ctx.intents.push(Intent::CommitRename(id, text));
                                }
                            }
                            _ => {
                                let color = if layer.visible { c(col.text) } else { c(col.text_muted) };
                                let mut t = RichText::new(&layer.name).color(color);
                                if !layer.visible {
                                    t = t.italics();
                                }
                                ui.add(egui::Label::new(t).selectable(false).truncate());
                            }
                        }
                    },
                );
            }
        });
    let max_offset = out.content_size.y - out.inner_rect.height();
    if ctx.rows.sync_panel_scroll(out.state.clamped_offset().y, max_offset) {
        ui.ctx().request_repaint();
    }
}
