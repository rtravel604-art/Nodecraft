//! Drawing canvas: view transform, camera frame, artwork and tool input.

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Shape, Stroke, Vec2, pos2, vec2};
use nc_ui_model::i18n::Msg;
use nc_ui_model::scene::{SceneCommand, Stroke as SceneStroke};
use nc_ui_model::selection::stroke_hit;
use nc_ui_model::tools::{PencilSettings, ToolId};

use crate::app::{Intent, PanelCtx};
use crate::icons::{ButtonState, Icon, icon_button};
use crate::style::c;

pub const ZOOM_MIN: f32 = 0.02;
pub const ZOOM_MAX: f32 = 64.0;

/// View state only; never stored in the document.
#[derive(Clone, Debug)]
pub struct CanvasView {
    pub pan: Vec2,
    pub zoom: f32,
    /// Radians, clockwise on screen.
    pub rotation: f32,
    fit_pending: bool,
    in_progress: Option<Vec<[f32; 2]>>,
    pub(crate) space_held: bool,
    space_panned: bool,
    pub(crate) gesture: Option<crate::select::Gesture>,
    pub(crate) paint: crate::paint::PaintInput,
    pub(crate) points: crate::point_edit::PointState,
}

impl Default for CanvasView {
    fn default() -> Self {
        Self {
            pan: Vec2::ZERO,
            zoom: 0.5,
            rotation: 0.0,
            fit_pending: true,
            in_progress: None,
            space_held: false,
            space_panned: false,
            gesture: None,
            paint: crate::paint::PaintInput::default(),
            points: crate::point_edit::PointState::default(),
        }
    }
}

impl CanvasView {
    pub fn reset(&mut self) {
        self.pan = Vec2::ZERO;
        self.rotation = 0.0;
        self.fit_pending = true;
    }

    pub fn request_fit(&mut self) {
        self.fit_pending = true;
    }

    /// Records that Space was used as a pan modifier during the current hold.
    pub fn note_space_pan(&mut self) {
        self.space_panned = true;
    }

    /// Returns whether Space was used for panning since the last call, and resets it.
    pub fn take_space_pan(&mut self) -> bool {
        std::mem::take(&mut self.space_panned)
    }

    pub(crate) fn end_space_hold(&mut self) -> bool {
        let held = std::mem::take(&mut self.space_held);
        let panned = self.take_space_pan();
        held && !panned
    }

    pub(crate) fn to_screen(&self, center: Pos2, p: [f32; 2]) -> Pos2 {
        let (s, co) = self.rotation.sin_cos();
        let (x, y) = (p[0] * self.zoom, p[1] * self.zoom);
        center + self.pan + vec2(x * co - y * s, x * s + y * co)
    }

    pub(crate) fn to_scene(&self, center: Pos2, p: Pos2) -> [f32; 2] {
        let d = p - center - self.pan;
        let (s, co) = (-self.rotation).sin_cos();
        let (x, y) = (d.x * co - d.y * s, d.x * s + d.y * co);
        [x / self.zoom, y / self.zoom]
    }

    /// Zooms by `factor` keeping the scene point under `anchor` fixed.
    fn zoom_at(&mut self, center: Pos2, anchor: Pos2, factor: f32) {
        let before = self.to_scene(center, anchor);
        self.zoom = (self.zoom * factor).clamp(ZOOM_MIN, ZOOM_MAX);
        let after = self.to_screen(center, before);
        self.pan += anchor - after;
    }
}

fn rgba(c: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

fn pencil_rgba(settings: &PencilSettings) -> [u8; 4] {
    let [r, g, b, alpha] = settings.colour.0;
    let opacity = settings.opacity_pct.clamp(0.0, 100.0) / 100.0;
    [r, g, b, (f32::from(alpha) * opacity).round() as u8]
}

pub fn ui(ui: &mut egui::Ui, ctx: &mut PanelCtx<'_>) {
    let theme = *ctx.theme;
    let col = theme.colors;
    let (rect, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    ctx.space_surfaces.push(resp.id);
    let center = rect.center();
    let frame = ctx.transport.frame;
    let [cw, ch] = ctx.scene.camera_size;
    let (cw, ch) = (cw as f32, ch as f32);

    if ctx.canvas.fit_pending && rect.width() > 1.0 {
        let fit = ((rect.width() - 80.0) / cw).min((rect.height() - 80.0) / ch);
        ctx.canvas.zoom = fit.clamp(ZOOM_MIN, ZOOM_MAX);
        ctx.canvas.pan = Vec2::ZERO;
        ctx.canvas.fit_pending = false;
    }

    // --- Navigation -------------------------------------------------------
    if resp.hovered() {
        let (scroll, zoom_delta, mods, pointer) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta(), i.modifiers, i.pointer.hover_pos()));
        let notch = ui.ctx().options(|o| o.input_options.line_scroll_speed);
        if let Some(p) = pointer {
            if zoom_delta != 1.0 {
                ctx.canvas.zoom_at(center, p, zoom_delta);
            } else if mods.shift && scroll != Vec2::ZERO && notch > 0.0 {
                // egui reports wheel turns made with Shift held as horizontal
                // scrolling, and spreads each notch over several frames, so
                // the turn is proportional: each line of scrolling (one notch
                // on most mouse wheels) rotates the view by 5°.
                ctx.canvas.rotation += (scroll.x + scroll.y) / notch * 5f32.to_radians();
            } else if scroll.y != 0.0 {
                ctx.canvas.zoom_at(center, p, (scroll.y * 0.0025).exp());
            }
        }
    }
    let space = ctx.canvas.space_held;
    let panning = resp.dragged_by(egui::PointerButton::Middle) || (space && resp.dragged_by(egui::PointerButton::Primary));
    if panning {
        ctx.canvas.pan += resp.drag_delta();
    }
    if space && resp.dragged_by(egui::PointerButton::Primary) {
        ctx.canvas.note_space_pan();
    }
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
        let step = 24.0;
        // With points selected, Point Edit uses the arrows to move them.
        let nudging = ctx.tools.active == ToolId::ContourEdit && ctx.canvas.points.has_selection();
        if ctx.canvas.paint.keyboard.is_none() && !nudging {
            ui.input(|i| {
                if i.key_down(egui::Key::ArrowLeft) {
                    ctx.canvas.pan.x += step;
                }
                if i.key_down(egui::Key::ArrowRight) {
                    ctx.canvas.pan.x -= step;
                }
                if i.key_down(egui::Key::ArrowUp) {
                    ctx.canvas.pan.y += step;
                }
                if i.key_down(egui::Key::ArrowDown) {
                    ctx.canvas.pan.y -= step;
                }
            });
        }
    }
    if resp.clicked() {
        resp.request_focus();
    }

    // --- Tool input -------------------------------------------------------
    if ctx.tools.active == ToolId::Select && !ctx.transport.playing {
        crate::select::input(ui, ctx, &resp, center, panning || space);
    }
    if ctx.tools.active == ToolId::ContourEdit && !ctx.transport.playing {
        crate::point_edit::input(ui, ctx, &resp, center, panning || space);
    }
    if ctx.tools.active == ToolId::Paint && !ctx.transport.playing {
        crate::paint::input(ui, ctx, &resp, panning || space);
    } else if ctx.canvas.paint.cancel() {
        ctx.intents.push(Intent::Status(Msg::PaintCancelled));
    }
    let active = ctx.rows.active.and_then(|id| ctx.scene.layer(id));
    if (!panning && resp.dragged_by(egui::PointerButton::Primary) || resp.drag_started_by(egui::PointerButton::Primary) || resp.clicked())
        && let (Some(layer), Some(pos)) = (active, resp.interact_pointer_pos())
    {
        let p = ctx.canvas.to_scene(center, pos);
        match ctx.tools.active {
            ToolId::Pencil if !panning => {
                if layer.locked {
                    ctx.intents.push(Intent::Status(Msg::StatusLayerLocked));
                } else if !layer.visible {
                    ctx.intents.push(Intent::Status(Msg::StatusLayerHidden));
                } else {
                    let pts = ctx.canvas.in_progress.get_or_insert_with(Vec::new);
                    let far_enough = pts.last().is_none_or(|q| (q[0] - p[0]).hypot(q[1] - p[1]) * ctx.canvas.zoom > 1.5);
                    if far_enough {
                        pts.push(p);
                    }
                }
            }
            ToolId::Eraser if !panning => {
                if layer.locked {
                    ctx.intents.push(Intent::Status(Msg::StatusLayerLocked));
                } else if !layer.visible {
                    // Hidden artwork cannot be seen, so it must not be erased either.
                    ctx.intents.push(Intent::Status(Msg::StatusLayerHidden));
                } else if let Some(strokes) = layer.drawing_at(frame).and_then(|d| layer.drawings.get(&d)) {
                    let radius = ctx.tools.settings.eraser.size * 0.5 / ctx.canvas.zoom.max(ZOOM_MIN);
                    let hit: std::collections::BTreeSet<_> = strokes.iter().filter(|s| stroke_hit(s, p, radius)).map(|s| s.id).collect();
                    if !hit.is_empty() {
                        ctx.intents.push(Intent::Scene(SceneCommand::RemoveStrokes {
                            layer: layer.id,
                            frame,
                            ids: hit,
                        }));
                    }
                }
            }
            ToolId::Select | ToolId::Paint | ToolId::ContourEdit => {}
            _ if resp.clicked() => ctx.intents.push(Intent::Status(Msg::StatusToolNotInPrototype)),
            _ => {}
        }
    }
    if (resp.drag_stopped() || (resp.clicked() && ctx.canvas.in_progress.is_some()))
        && let (Some(points), Some(layer)) = (ctx.canvas.in_progress.take(), active)
        && points.len() >= 2
    {
        let s = &ctx.tools.settings.pencil;
        let stroke = SceneStroke {
            points: smooth(&points, s.smoothing),
            width: s.size,
            rgba: pencil_rgba(s),
        };
        ctx.intents.push(Intent::Scene(SceneCommand::AddStroke {
            layer: layer.id,
            frame,
            stroke,
        }));
    }

    // --- Painting ---------------------------------------------------------
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, c(col.canvas_outside));
    let corners = [
        [-cw / 2.0, -ch / 2.0],
        [cw / 2.0, -ch / 2.0],
        [cw / 2.0, ch / 2.0],
        [-cw / 2.0, ch / 2.0],
    ];
    let cam: Vec<Pos2> = corners.iter().map(|p| ctx.canvas.to_screen(center, *p)).collect();
    painter.add(Shape::convex_polygon(cam.clone(), c(col.canvas_paper), Stroke::NONE));

    for layer in ctx.scene.layers().iter().rev().filter(|l| l.visible) {
        if let Some(drawing) = layer.drawing_at(frame) {
            for fill in layer.fills(drawing) {
                if fill.rgba[3] == 0 {
                    continue;
                }
                let preview = ctx.canvas.gesture.as_ref().and_then(|g| g.preview()).zip(ctx.scene.selection());
                let mut transform = None;
                if let Some((pose, selection)) = preview {
                    let selected: std::collections::BTreeSet<_> = selection.targets().collect();
                    let mut boundary = fill
                        .face
                        .boundary_strokes()
                        .map(|id| selected.contains(&nc_ui_model::selection::Target(layer.id, drawing, id)));
                    if boundary.clone().any(|active| active) {
                        if !boundary.all(|active| active) {
                            continue;
                        }
                        transform = Some((selection.pose, pose));
                    }
                }
                let mut mesh = egui::Mesh::default();
                for triangle in &fill.face.triangles {
                    let Ok(base) = u32::try_from(mesh.vertices.len()) else { break };
                    for &p in triangle {
                        let p = transform.map_or(p, |(old, new)| old.map_to(new, p));
                        mesh.colored_vertex(ctx.canvas.to_screen(center, p), rgba(fill.rgba));
                    }
                    mesh.add_triangle(base, base + 1, base + 2);
                }
                painter.add(Shape::mesh(mesh));
            }
            let Some(strokes) = layer.drawings.get(&drawing) else { continue };
            for s in strokes {
                let target = nc_ui_model::selection::Target(layer.id, drawing, s.id);
                let edited = ctx.canvas.points.preview(target);
                if matches!(edited, Some(None)) {
                    continue;
                }
                let edited = edited.flatten().map(nc_ui_model::path::Path::flatten);
                let preview = ctx.canvas.gesture.as_ref().and_then(|g| g.preview()).and_then(|pose| {
                    let d = layer.drawing_at(frame)?;
                    ctx.scene
                        .selection()?
                        .preview(nc_ui_model::selection::Target(layer.id, d, s.id), pose)
                });
                let pts: Vec<_> = if let Some(points) = preview {
                    points.map(|p| ctx.canvas.to_screen(center, p)).collect()
                } else if let Some(points) = edited {
                    points.iter().map(|p| ctx.canvas.to_screen(center, *p)).collect()
                } else {
                    s.points.iter().map(|p| ctx.canvas.to_screen(center, *p)).collect()
                };
                let width = (s.width * ctx.canvas.zoom).max(1.0);
                if let Some(point) = pts.first()
                    && pts.iter().all(|p| p == point)
                {
                    painter.circle_filled(*point, width * 0.5, rgba(s.rgba));
                } else {
                    painter.add(Shape::line(pts, Stroke::new(width, rgba(s.rgba))));
                }
            }
        }
    }
    if let Some(points) = &ctx.canvas.in_progress {
        let s = &ctx.tools.settings.pencil;
        let pts: Vec<Pos2> = points.iter().map(|p| ctx.canvas.to_screen(center, *p)).collect();
        painter.add(Shape::line(
            pts,
            Stroke::new((s.size * ctx.canvas.zoom).max(1.0), rgba(pencil_rgba(s))),
        ));
    }
    // Camera frame border: dark and light double line, visible on both backgrounds.
    painter.add(Shape::closed_line(cam.clone(), Stroke::new(3.0, c(col.border_strong))));
    painter.add(Shape::closed_line(cam, Stroke::new(1.0, c(col.text))));

    if ctx.tools.active == ToolId::Select && !ctx.transport.playing {
        crate::select::paint(ui, ctx, &painter, center, &resp);
    }
    if ctx.tools.active == ToolId::Paint && !ctx.transport.playing {
        crate::paint::preview(ctx, &painter, &resp);
    }
    if ctx.tools.active == ToolId::ContourEdit && !ctx.transport.playing {
        crate::point_edit::paint(ui, ctx, &painter, center, &resp);
    }
    if ctx.tools.active == ToolId::Eraser
        && let Some(p) = resp.hover_pos()
    {
        painter.circle_stroke(p, ctx.tools.settings.eraser.size * 0.5, Stroke::new(1.5, c(col.accent)));
    }

    // Frame badge (text + shape, not colour alone).
    let badge = format!("{} {}", ctx.t(Msg::Frame), frame + 1);
    let galley = painter.layout_no_wrap(badge, egui::FontId::proportional(theme.type_scale.label), c(col.text));
    let badge_rect = Rect::from_min_size(rect.min + vec2(10.0, 10.0), galley.size() + vec2(14.0, 8.0));
    painter.rect_filled(badge_rect, theme.sizes.radius_md, c(col.bg_panel));
    painter.rect_stroke(
        badge_rect,
        theme.sizes.radius_md,
        Stroke::new(1.0, c(col.border_strong)),
        egui::StrokeKind::Inside,
    );
    painter.galley(badge_rect.min + vec2(7.0, 4.0), galley, c(col.text));

    // Navigation overlay (also reachable from the View menu).
    let overlay = Rect::from_min_size(
        pos2(rect.right() - 4.0 * 32.0 - 14.0, rect.top() + 10.0),
        vec2(4.0 * 32.0 + 4.0, 32.0),
    );
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(overlay)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            egui::Frame::new()
                .fill(c(col.bg_panel))
                .corner_radius(theme.sizes.radius_md)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let on = ButtonState {
                        toggled: None,
                        enabled: true,
                    };
                    let lang = ctx.lang;
                    let t = |m: Msg| m.text(lang);
                    if icon_button(ui, &theme, Icon::Add, t(Msg::ZoomIn), t(Msg::ZoomInHint), 30.0, on).clicked() {
                        ctx.canvas.zoom_at(center, center, 1.25);
                    }
                    if icon_button(ui, &theme, Icon::Minus, t(Msg::ZoomOut), t(Msg::ZoomOutHint), 30.0, on).clicked() {
                        ctx.canvas.zoom_at(center, center, 0.8);
                    }
                    if icon_button(ui, &theme, Icon::Redo, t(Msg::RotateView), t(Msg::RotateViewHint), 30.0, on).clicked() {
                        ctx.canvas.rotation += 15f32.to_radians();
                    }
                    if icon_button(ui, &theme, Icon::Loop, ctx.t(Msg::ResetView), ctx.t(Msg::ResetView), 30.0, on).clicked() {
                        ctx.canvas.reset();
                    }
                });
        },
    );

    let name = format!(
        "{}, {} {}, {:.0}%, {:.0}°",
        ctx.t(Msg::CanvasA11y),
        ctx.t(Msg::Frame),
        frame + 1,
        ctx.canvas.zoom * 100.0,
        ctx.canvas.rotation.to_degrees().rem_euclid(360.0)
    );
    let name = if ctx.tools.active == ToolId::Select {
        format!(
            "{name}, {} {}",
            ctx.t(Msg::SelectedStrokes),
            ctx.scene.selection().map_or(0, |s| s.targets().count())
        )
    } else if ctx.tools.active == ToolId::ContourEdit {
        format!("{name}, {} {}", ctx.t(Msg::PointsSelected), ctx.canvas.points.selected_count())
    } else {
        name
    };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Canvas, true, &name));
}

/// Simple moving-average smoothing; `amount` 0–100. Endpoints are kept.
fn smooth(points: &[[f32; 2]], amount: f32) -> Vec<[f32; 2]> {
    let radius = ((amount.clamp(0.0, 100.0) / 100.0) * 4.0).round() as usize;
    if radius == 0 || points.len() < 3 {
        return points.to_vec();
    }
    let n = points.len();
    (0..n)
        .map(|i| {
            if i == 0 || i == n - 1 {
                return points.get(i).copied().unwrap_or([0.0, 0.0]);
            }
            let lo = i.saturating_sub(radius);
            let hi = (i + radius).min(n - 1);
            let window = points.get(lo..=hi).unwrap_or(&[]);
            let k = window.len().max(1) as f32;
            let (sx, sy) = window.iter().fold((0.0, 0.0), |(x, y), p| (x + p[0], y + p[1]));
            [sx / k, sy / k]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_and_scene_transforms_are_inverse_under_rotation_and_zoom() {
        let v = CanvasView {
            pan: vec2(13.0, -7.0),
            zoom: 2.5,
            rotation: 0.7,
            ..Default::default()
        };
        let center = pos2(400.0, 300.0);
        for p in [[0.0, 0.0], [120.0, -45.0], [-960.0, 540.0]] {
            let back = v.to_scene(center, v.to_screen(center, p));
            assert!((back[0] - p[0]).abs() < 1e-2 && (back[1] - p[1]).abs() < 1e-2);
        }
    }

    #[test]
    fn zooming_keeps_the_anchor_point_fixed() {
        let mut v = CanvasView {
            rotation: 0.3,
            ..Default::default()
        };
        let center = pos2(400.0, 300.0);
        let anchor = pos2(520.0, 210.0);
        let before = v.to_scene(center, anchor);
        v.zoom_at(center, anchor, 3.0);
        let after = v.to_scene(center, anchor);
        assert!((before[0] - after[0]).abs() < 1e-2 && (before[1] - after[1]).abs() < 1e-2);
        v.zoom_at(center, anchor, 1e9);
        assert!(v.zoom <= ZOOM_MAX);
    }

    #[test]
    fn smoothing_keeps_endpoints_and_length() {
        let pts: Vec<[f32; 2]> = (0..10).map(|i| [i as f32, if i % 2 == 0 { 0.0 } else { 4.0 }]).collect();
        let s = smooth(&pts, 100.0);
        assert_eq!(s.len(), pts.len());
        assert_eq!(s.first(), pts.first());
        assert_eq!(s.last(), pts.last());
    }
}
