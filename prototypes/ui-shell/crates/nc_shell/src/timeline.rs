//! Timeline panel: transport, ruler, layer tracks and playhead.

use eframe::egui::{self, Rect, Sense, Stroke, pos2, vec2};
use nc_ui_model::i18n::Msg;
use nc_ui_model::scene::LayerId;
use nc_ui_model::timeline::{COLUMN_MAX, COLUMN_MIN, CellMove, FPS_MAX, FPS_MIN};

use crate::app::PanelCtx;
use crate::icons::{ButtonState, Icon, icon_button};
use crate::style::c;

pub fn ui(ui: &mut egui::Ui, ctx: &mut PanelCtx<'_>) {
    let theme = *ctx.theme;
    let col = theme.colors;
    let sizes = theme.sizes;
    let width = ui.available_width();
    let frames = ctx.scene.frame_count();

    // Transport row.
    ui.allocate_ui_with_layout(
        vec2(width, sizes.panel_toolbar),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = sizes.space_1;
            let on = ButtonState {
                toggled: None,
                enabled: true,
            };
            let s = sizes.control + 2.0;
            let lang = ctx.lang;
            let t = |m: Msg| m.text(lang);
            if icon_button(
                ui,
                &theme,
                Icon::First,
                t(Msg::FirstFrame),
                &format!("{} (Home)", t(Msg::FirstFrame)),
                s,
                on,
            )
            .clicked()
            {
                ctx.transport.go_to(0, frames);
            }
            if icon_button(
                ui,
                &theme,
                Icon::Prev,
                t(Msg::PreviousFrame),
                &format!("{} (,)", t(Msg::PreviousFrame)),
                s,
                on,
            )
            .clicked()
            {
                ctx.transport.step(-1, frames);
            }
            let (icon, label) = if ctx.transport.playing {
                (Icon::Pause, t(Msg::Pause))
            } else {
                (Icon::Play, t(Msg::Play))
            };
            if icon_button(ui, &theme, icon, label, &format!("{label} (Space)"), s, on).clicked() {
                ctx.transport.toggle_play();
            }
            if icon_button(
                ui,
                &theme,
                Icon::Next,
                t(Msg::NextFrame),
                &format!("{} (.)", t(Msg::NextFrame)),
                s,
                on,
            )
            .clicked()
            {
                ctx.transport.step(1, frames);
            }
            if icon_button(
                ui,
                &theme,
                Icon::Last,
                t(Msg::LastFrame),
                &format!("{} (End)", t(Msg::LastFrame)),
                s,
                on,
            )
            .clicked()
            {
                ctx.transport.go_to(frames, frames);
            }
            let looping = ctx.transport.looping;
            if icon_button(
                ui,
                &theme,
                Icon::Loop,
                t(Msg::Loop),
                t(Msg::Loop),
                s,
                ButtonState {
                    toggled: Some(looping),
                    enabled: true,
                },
            )
            .clicked()
            {
                ctx.transport.looping = !looping;
            }
            ui.add_space(sizes.space_4);
            ui.label(format!("{} {} / {}", t(Msg::Frame), ctx.transport.frame + 1, frames));
            ui.add_space(sizes.space_4);
            let mut fps = ctx.transport.fps;
            if ui
                .add(
                    egui::DragValue::new(&mut fps)
                        .range(FPS_MIN..=FPS_MAX)
                        .suffix(format!(" {}", t(Msg::FrameRate))),
                )
                .changed()
            {
                ctx.transport.set_fps(fps);
            }
            ui.add_space(sizes.space_4);
            let mut w = ctx.transport.column_width;
            let zoom = ui
                .add(egui::Slider::new(&mut w, COLUMN_MIN..=COLUMN_MAX).show_value(false))
                .on_hover_text(t(Msg::TimelineZoom));
            zoom.widget_info(|| egui::WidgetInfo::slider(true, f64::from(w), t(Msg::TimelineZoom)));
            if zoom.changed() {
                ctx.transport.set_column_width(w);
            }
        },
    );

    let col_w = ctx.transport.column_width;
    let row_h = ctx.rows.row_height;
    let content = vec2(frames as f32 * col_w + 40.0, ctx.scene.layers().len() as f32 * row_h);

    // Ruler (scrolls horizontally with the grid; click or drag to move the playhead).
    let (ruler, ruler_resp) = ui.allocate_exact_size(vec2(width, sizes.timeline_ruler), Sense::click_and_drag());
    let p = ui.painter_at(ruler);
    p.rect_filled(ruler, 0.0, c(col.bg_app));
    let x0 = ruler.left() - ctx.transport.scroll_x;
    let label_every = if col_w >= 24.0 {
        1
    } else if col_w >= 12.0 {
        5
    } else {
        10
    };
    for f in 0..frames {
        let x = x0 + f as f32 * col_w;
        if x + col_w < ruler.left() || x > ruler.right() {
            continue;
        }
        let n = f + 1;
        if n % label_every == 0 || n == 1 {
            p.text(
                pos2(x + col_w * 0.5, ruler.center().y),
                egui::Align2::CENTER_CENTER,
                n.to_string(),
                egui::FontId::proportional(theme.type_scale.small),
                c(col.text_muted),
            );
        }
        let tick = if n % 5 == 0 { 6.0 } else { 3.0 };
        p.vline(x, (ruler.bottom() - tick)..=ruler.bottom(), Stroke::new(1.0, c(col.border)));
    }
    if let Some(pos) = ruler_resp.interact_pointer_pos()
        && (ruler_resp.clicked() || ruler_resp.dragged())
    {
        let f = ((pos.x - x0) / col_w).floor().max(0.0) as usize;
        ctx.transport.go_to(f, frames);
    }
    let play_x = x0 + (ctx.transport.frame as f32 + 0.5) * col_w;
    p.add(egui::Shape::convex_polygon(
        vec![
            pos2(play_x - 5.0, ruler.top() + 2.0),
            pos2(play_x + 5.0, ruler.top() + 2.0),
            pos2(play_x, ruler.bottom() - 2.0),
        ],
        c(col.accent),
        Stroke::NONE,
    ));
    let ruler_name = format!("{} {}", ctx.t(Msg::Frame), ctx.transport.frame + 1);
    ruler_resp.widget_info(|| egui::WidgetInfo::slider(true, (ctx.transport.frame + 1) as f64, &ruler_name));

    // Tracks.
    let mut keyboard_scrolled = false;
    let out = egui::ScrollArea::both()
        .id_salt("nc_timeline_grid")
        .auto_shrink([false, false])
        .horizontal_scroll_offset(ctx.transport.scroll_x)
        .vertical_scroll_offset(ctx.rows.scroll_y)
        .show_viewport(ui, |ui, viewport| {
            let (area, resp) = ui.allocate_exact_size(content, Sense::click_and_drag());
            ctx.space_surfaces.push(resp.id);
            let p = ui.painter();
            let origin = area.min;
            let visible = Rect::from_min_size(origin + viewport.min.to_vec2(), viewport.size());
            let f0 = (viewport.min.x / col_w).floor().max(0.0) as usize;
            let f1 = ((viewport.max.x / col_w).ceil() as usize).min(frames);
            let sel = ctx.transport.selection;
            for (r, layer) in ctx.scene.layers().iter().enumerate() {
                let top = origin.y + r as f32 * row_h;
                let row = Rect::from_min_size(pos2(visible.left(), top), vec2(visible.width(), row_h));
                if !row.intersects(visible) {
                    continue;
                }
                if ctx.rows.active == Some(layer.id) {
                    p.rect_filled(row, 0.0, c(col.bg_selected));
                }
                for f in f0..f1 {
                    let x = origin.x + f as f32 * col_w;
                    let cell = Rect::from_min_size(pos2(x, top), vec2(col_w, row_h));
                    let grid = if (f + 1) % 5 == 0 { col.border_strong } else { col.border };
                    p.vline(
                        cell.right(),
                        cell.y_range(),
                        Stroke::new(if (f + 1) % 5 == 0 { 1.0 } else { 0.5 }, c(grid)),
                    );
                    if let Some(d) = layer.drawing_at(f) {
                        let block = cell.shrink2(vec2(0.0, 5.0));
                        let ends_here = layer.drawing_at(f + 1) != Some(d);
                        let block = if ends_here { block.with_max_x(block.max.x - 2.0) } else { block };
                        let fill = if layer.visible {
                            c(col.timeline_exposure)
                        } else {
                            c(col.timeline_exposure).gamma_multiply(0.45)
                        };
                        p.rect_filled(block, 0.0, fill);
                        if layer.exposure_starts_at(f) {
                            // Exposure start: a filled dot (shape cue) plus the drawing number when there is room.
                            p.circle_filled(pos2(block.left() + 4.0, block.center().y), 2.5, c(col.timeline_key));
                            if col_w >= 20.0 {
                                p.text(
                                    pos2(block.left() + 9.0, block.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    d.0.to_string(),
                                    egui::FontId::proportional(theme.type_scale.small),
                                    c(col.timeline_key),
                                );
                            }
                        }
                    }
                    if sel.is_some_and(|s| s.layer == layer.id && (s.first..=s.last).contains(&f)) {
                        p.rect_stroke(cell.shrink(1.0), 1.0, Stroke::new(2.0, c(col.focus)), egui::StrokeKind::Inside);
                    }
                }
                p.hline(row.x_range(), row.bottom() - 0.5, Stroke::new(1.0, c(col.border)));
            }
            let px = origin.x + (ctx.transport.frame as f32 + 0.5) * col_w;
            p.vline(px, visible.y_range(), Stroke::new(2.0, c(col.accent)));

            if let Some(pos) = resp.interact_pointer_pos()
                && (resp.clicked() || resp.drag_started())
            {
                resp.request_focus();
                let f = ((pos.x - origin.x) / col_w).floor().max(0.0) as usize;
                let r = ((pos.y - origin.y) / row_h).floor().max(0.0) as usize;
                if f < frames
                    && let Some(layer) = ctx.scene.layers().get(r)
                {
                    let extend = ui.input(|i| i.modifiers.shift);
                    ctx.rows.active = Some(layer.id);
                    ctx.transport.select_cell(layer.id, f, extend);
                    ctx.transport.go_to(f, frames);
                }
            }

            // Keyboard: arrows move the selected cell, Shift+Left/Right extends
            // the range from its anchor. The grid keeps arrow keys while focused.
            if resp.has_focus() {
                ui.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        resp.id,
                        egui::EventFilter {
                            horizontal_arrows: true,
                            vertical_arrows: true,
                            ..Default::default()
                        },
                    )
                });
                let moves = ui.input_mut(|i| {
                    let mut v = Vec::new();
                    for (key, mv) in [
                        (egui::Key::ArrowLeft, CellMove::Left),
                        (egui::Key::ArrowRight, CellMove::Right),
                        (egui::Key::ArrowUp, CellMove::Up),
                        (egui::Key::ArrowDown, CellMove::Down),
                    ] {
                        if i.consume_key(egui::Modifiers::SHIFT, key) {
                            v.push((mv, true));
                        } else if i.consume_key(egui::Modifiers::NONE, key) {
                            v.push((mv, false));
                        }
                    }
                    v
                });
                let order: Vec<LayerId> = ctx.scene.layers().iter().map(|l| l.id).collect();
                for (mv, extend) in moves {
                    if let Some(layer) = ctx.transport.move_selection(&order, ctx.rows.active, mv, extend, frames) {
                        ctx.rows.active = Some(layer);
                        if let Some(row) = order.iter().position(|id| *id == layer) {
                            ctx.rows.scroll_to_show(row, viewport.height());
                        }
                        let cell_x = ctx.transport.frame as f32 * col_w;
                        if cell_x < ctx.transport.scroll_x {
                            ctx.transport.scroll_x = cell_x;
                        } else if cell_x + col_w > ctx.transport.scroll_x + viewport.width() {
                            ctx.transport.scroll_x = (cell_x + col_w - viewport.width()).max(0.0);
                        }
                        keyboard_scrolled = true;
                    }
                }
            }

            let layer_name = ctx
                .rows
                .active
                .and_then(|id| ctx.scene.layer(id))
                .map(|l| l.name.as_str())
                .unwrap_or_default();
            let mut name = format!(
                "{}, {layer_name}, {} {}",
                ctx.t(Msg::PanelTimeline),
                ctx.t(Msg::Frame),
                ctx.transport.frame + 1
            );
            if let Some(sel) = ctx.transport.selection.filter(|s| s.first != s.last) {
                name.push_str(&format!(", {} {}–{}", ctx.t(Msg::SelectedFrames), sel.first + 1, sel.last + 1));
            }
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Grid, true, &name));
        });
    let off = out.state.clamped_offset();
    let max_offset_y = out.content_size.y - out.inner_rect.height();
    let mut changed = keyboard_scrolled;
    if keyboard_scrolled {
        ctx.rows.note_scroll_range(max_offset_y);
    } else if ctx.rows.sync_panel_scroll(off.y, max_offset_y) {
        changed = true;
    }
    if !keyboard_scrolled && (off.x - ctx.transport.scroll_x).abs() > 0.5 {
        ctx.transport.scroll_x = off.x;
        changed = true;
    }
    // Keep the playhead visible during playback.
    let view_w = out.inner_rect.width();
    let px = (ctx.transport.frame as f32 + 0.5) * col_w;
    if ctx.transport.playing && (px < ctx.transport.scroll_x || px > ctx.transport.scroll_x + view_w) {
        ctx.transport.scroll_x = (px - view_w * 0.25).max(0.0);
        changed = true;
    }
    if changed {
        ui.ctx().request_repaint();
    }
}
