//! Select gestures use logical screen points. Polygonal Lasso commits on closure.
use crate::{
    app::{Intent, PanelCtx},
    canvas::CanvasView,
    style::c,
};
use eframe::egui::{self, CursorIcon, Modifiers, Pos2, Rect, Shape, Stroke, Vec2, vec2};
use nc_ui_model::{
    i18n::{Lang, Msg},
    scene::PrototypeScene,
    selection::{Pose, Selection, Target, eligible, normalize_rotation, pick},
    tools::{SelectSettings, SelectionMode},
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Zone {
    Move,
    Rotate,
    Scale(Vec2),
    Region,
    Freehand,
    PolygonalLasso,
}
#[derive(Clone, Debug)]
pub struct Gesture {
    context: GestureContext,
    zone: Zone,
    start: Pos2,
    path: Vec<Pos2>,
    mods: Modifiers,
    pose: Option<Pose>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct GestureContext {
    frame: usize,
    revision: u64,
    active_layer: Option<nc_ui_model::scene::LayerId>,
    rect: Rect,
    pan: Vec2,
    zoom: f32,
    rotation: f32,
}
impl Gesture {
    pub fn preview(&self) -> Option<Pose> {
        self.pose
    }
    fn lasso_closes_at(&self, point: Pos2, radius: f32) -> bool {
        self.path.len() >= 2 && self.start.distance(point) <= radius
    }
}

fn turn(v: Vec2, a: f32) -> Vec2 {
    egui::emath::Rot2::from_angle(a) * v
}
fn cross(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}
const CORNERS: [Vec2; 4] = [vec2(-1., -1.), vec2(1., -1.), vec2(1., 1.), vec2(-1., 1.)];
const EDGES: [Vec2; 4] = [vec2(-1., 0.), vec2(1., 0.), vec2(0., -1.), vec2(0., 1.)];
struct Handles {
    center: Pos2,
    pivot: Pos2,
    angle: f32,
    half: Vec2,
    ink_half: Vec2,
    r: f32,
}
impl Handles {
    fn new(view: &CanvasView, center: Pos2, s: &Selection, pose: Pose, r: f32) -> Self {
        let (low, high) = s.ink_bounds(pose, 1. / view.zoom);
        let (low, high) = (Vec2::from(low) * view.zoom, Vec2::from(high) * view.zoom);
        let pivot = view.to_screen(center, pose.center);
        let angle = view.rotation + pose.degrees.to_radians();
        let ink_half = (high - low) * 0.5;
        Self {
            center: pivot + turn((low + high) * 0.5, angle),
            pivot,
            angle,
            ink_half,
            half: ink_half.max(Vec2::splat(2.5 * r)),
            r,
        }
    }
    fn at(&self, d: Vec2) -> Pos2 {
        self.center + turn(self.half * d, self.angle)
    }
    fn outside(&self, d: Vec2) -> Pos2 {
        self.at(d) + turn(d * self.r * 2., self.angle)
    }
    fn hit(&self, p: Pos2) -> Zone {
        for d in CORNERS.into_iter().chain(EDGES) {
            if self.at(d).distance(p) <= self.r {
                return Zone::Scale(d);
            }
        }
        if CORNERS.iter().any(|&d| self.outside(d).distance(p) <= self.r * 1.35) {
            return Zone::Rotate;
        }
        let v = turn(p - self.center, -self.angle).abs();
        if v.x <= self.half.x && v.y <= self.half.y {
            Zone::Move
        } else {
            Zone::Region
        }
    }
    fn transform(&self, s: &Selection, gesture: &Gesture, p: Pos2, view: &CanvasView, mods: Modifiers, lock: bool) -> Pose {
        let (zone, start) = (gesture.zone, gesture.start);
        let mut pose = s.pose;
        match zone {
            Zone::Move => pose.center = (Vec2::from(pose.center) + turn(p - start, -view.rotation) / view.zoom).into(),
            Zone::Rotate => {
                let a = start - self.pivot;
                let b = p - self.pivot;
                let delta = (a.x * b.y - a.y * b.x).atan2(a.dot(b));
                pose.degrees = normalize_rotation(pose.degrees + delta.to_degrees());
            }
            Zone::Scale(d) => {
                let arm = self.half * d * if mods.alt { 1. } else { 2. };
                let delta = turn(p - start, -self.angle);
                let factor = |v: f32, a: f32| if a == 0. { 1. } else { 1. + v / a };
                let k = (lock || mods.shift).then(|| 1. + delta.dot(arm) / arm.length_sq());
                pose.resize([factor(delta.x, arm.x), factor(delta.y, arm.y)], k);
                if !mods.alt && pose.percent != s.pose.percent {
                    // Use the same layout for both sides of the drag. Padding
                    // and fixed stroke width are already in screen units.
                    let after = Self::new(view, gesture.context.rect.center(), s, pose, self.r);
                    let correction = turn(self.at(-d) - after.at(-d), -view.rotation) / view.zoom;
                    pose.center = (Vec2::from(pose.center) + correction).into();
                }
            }
            Zone::Region | Zone::Freehand | Zone::PolygonalLasso => {}
        }
        pose
    }
}

fn has_area(poly: &[Pos2]) -> bool {
    let Some(&first) = poly.first() else { return false };
    let Some(&second) = poly.iter().find(|p| p.distance(first) > 0.0001) else {
        return false;
    };
    poly.iter().any(|p| cross(second - first, *p - first).abs() > 0.0001)
}

// Check each interval between boundary intersections. This includes touches
// and coincident edges, and catches an exit through a concave vertex.
fn enclosed(poly: &[Pos2], points: &[Pos2]) -> bool {
    if points.is_empty() {
        return false;
    }
    let edges = || poly.iter().copied().zip(poly.iter().copied().cycle().skip(1));
    let inside = |p: Pos2| {
        let mut parity = false;
        for (a, b) in edges() {
            if nc_ui_model::scene::distance_to_segment(p.into(), a.into(), b.into()) <= 0.0001 {
                return true;
            }
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
                parity = !parity;
            }
        }
        parity
    };
    points.iter().copied().all(inside)
        && points.iter().copied().zip(points.iter().copied().skip(1)).all(|(start, end)| {
            let ray = end - start;
            if ray == Vec2::ZERO {
                return true;
            }
            let mut cuts = vec![0., 1.];
            for (a, b) in edges() {
                let edge = b - a;
                let denom = cross(ray, edge);
                if denom != 0. {
                    let t = cross(a - start, edge) / denom;
                    let u = cross(a - start, ray) / denom;
                    if (0.0..1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                        cuts.push(t);
                    }
                } else if cross(a - start, ray) == 0. {
                    for p in [a, b] {
                        let t = (p - start).dot(ray) / ray.length_sq();
                        if (0.0..1.0).contains(&t) {
                            cuts.push(t);
                        }
                    }
                }
            }
            cuts.sort_by(f32::total_cmp);
            cuts.iter()
                .zip(cuts.iter().skip(1))
                .all(|(&a, &b)| inside(start + ray * a.midpoint(b)))
        })
}

fn choose(ctx: &mut PanelCtx<'_>, hits: impl IntoIterator<Item = Target>, mods: Modifiers) {
    let mut keys: BTreeSet<_> = if mods.shift || mods.command || mods.ctrl {
        ctx.scene.selection().into_iter().flat_map(Selection::targets).collect()
    } else {
        Default::default()
    };
    for k in hits {
        if !(mods.command || mods.ctrl) || !keys.remove(&k) {
            keys.insert(k);
        }
    }
    // Adding an already selected stroke or modifying an empty region
    // should not reset a group's local rotation and scale.
    if (mods.shift || mods.ctrl || mods.command) && ctx.scene.selection().is_some_and(|s| s.targets().eq(keys.iter().copied())) {
        return;
    }
    ctx.intents.push(Intent::Pick(ctx.transport.frame, keys));
}
fn choose_region(ctx: &mut PanelCtx<'_>, center: Pos2, polygon: &[Pos2], mods: Modifiers) {
    if !has_area(polygon) {
        return;
    }
    let keys: Vec<_> = eligible(ctx.scene, ctx.transport.frame)
        .filter(|(_, s)| {
            let points: Vec<_> = s.points.iter().map(|&p| ctx.canvas.to_screen(center, p)).collect();
            enclosed(polygon, &points)
        })
        .map(|(key, _)| key)
        .collect();
    choose(ctx, keys, mods);
}

fn handles(ctx: &PanelCtx<'_>, center: Pos2, pose: Option<Pose>) -> Option<Handles> {
    let s = ctx.scene.selection()?;
    Some(Handles::new(ctx.canvas, center, s, pose.unwrap_or(s.pose), ctx.theme.sizes.space_3))
}
pub fn input(ui: &egui::Ui, ctx: &mut PanelCtx<'_>, resp: &egui::Response, center: Pos2, pan: bool) {
    let primary = egui::PointerButton::Primary;
    let (mods, origin, pos, down, released, focused, gone) = ui.input(|i| {
        (
            i.modifiers,
            i.pointer.press_origin(),
            i.pointer.latest_pos(),
            i.pointer.primary_down(),
            i.pointer.button_released(primary),
            i.focused,
            i.events.iter().any(|event| matches!(event, egui::Event::PointerGone)),
        )
    });
    if pan || !focused || gone || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ctx.canvas.gesture = None;
        return;
    }
    let frame = ctx.transport.frame;
    let mode = ctx.tools.settings.select.mode;
    let context = GestureContext {
        frame,
        revision: ctx.scene.selection_revision(),
        active_layer: ctx.rows.active,
        rect: resp.rect,
        pan: ctx.canvas.pan,
        zoom: ctx.canvas.zoom,
        rotation: ctx.canvas.rotation,
    };
    if ctx.canvas.gesture.as_ref().is_some_and(|g| g.context != context) {
        ctx.canvas.gesture = None;
        return;
    }
    if resp.has_focus() && ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::A)) {
        ctx.canvas.gesture = None;
        choose(ctx, eligible(ctx.scene, frame).map(|(k, _)| k).collect::<Vec<_>>(), Modifiers::NONE);
        return;
    }
    let Some(p) = pos else {
        ctx.canvas.gesture = None;
        return;
    };
    let clicked = resp.clicked_by(primary);
    if ctx.canvas.gesture.as_ref().is_some_and(|g| g.zone == Zone::PolygonalLasso) {
        if mode != SelectionMode::PolygonalLasso {
            ctx.canvas.gesture = None;
        } else {
            if clicked && let Some(mut g) = ctx.canvas.gesture.take() {
                if g.lasso_closes_at(p, ctx.theme.sizes.space_3) {
                    choose_region(ctx, center, &g.path, g.mods);
                } else {
                    if g.path.last().is_none_or(|last| last.distance(p) >= 1.) {
                        g.path.push(p);
                    }
                    ctx.canvas.gesture = Some(g);
                }
            }
            return;
        }
    }
    if clicked && mode == SelectionMode::PolygonalLasso {
        ctx.canvas.gesture = Some(Gesture {
            context,
            start: p,
            zone: Zone::PolygonalLasso,
            mods,
            path: vec![p],
            pose: None,
        });
        return;
    }
    if clicked {
        let key = pick(
            ctx.scene,
            frame,
            ctx.canvas.to_scene(center, p),
            ctx.theme.sizes.space_2 / ctx.canvas.zoom,
        );
        choose(ctx, key, mods);
    }
    let h = handles(ctx, center, None);
    if resp.drag_started_by(primary) {
        resp.request_focus();
        let start = origin.unwrap_or(p);
        let zone = match (h.as_ref().map_or(Zone::Region, |h| h.hit(start)), mode) {
            (Zone::Region, SelectionMode::Lasso) => Zone::Freehand,
            (Zone::Region, SelectionMode::PolygonalLasso) => return,
            (zone, _) => zone,
        };
        ctx.canvas.gesture = Some(Gesture {
            context,
            start,
            zone,
            mods,
            path: if zone == Zone::Freehand { vec![start] } else { Vec::new() },
            pose: None,
        });
    }
    let Some(mut g) = ctx.canvas.gesture.take() else { return };
    let stop = resp.drag_stopped_by(primary);
    if (stop && !released) || (!stop && !down) {
        return;
    }
    if g.zone == Zone::Freehand {
        if stop || g.path.last().is_none_or(|last| last.distance(p) >= 1.) {
            g.path.push(p);
        }
        if stop {
            choose_region(ctx, center, &g.path, g.mods);
        }
    } else if g.zone == Zone::Region {
        if stop {
            choose_region(ctx, center, &rectangle(g.start, p), g.mods);
        }
    } else if let (Some(h), Some(s)) = (h, ctx.scene.selection()) {
        let pose = h.transform(s, &g, p, ctx.canvas, mods, ctx.tools.settings.select.lock_ratio);
        g.pose = Some(pose);
        if stop
            && pose != s.pose
            && let Some(cmd) = ctx.scene.transform_selection(pose)
        {
            ctx.intents.push(Intent::Scene(cmd));
        }
    }
    if !stop {
        ctx.canvas.gesture = Some(g);
    }
}

fn rectangle(start: Pos2, end: Pos2) -> [Pos2; 4] {
    let rect = Rect::from_two_pos(start, end);
    [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()]
}

fn resize_cursor(d: Vec2, angle: f32) -> CursorIcon {
    match ((d.angle() + angle) / std::f32::consts::FRAC_PI_4).round().rem_euclid(4.) as i32 {
        0 => CursorIcon::ResizeHorizontal,
        1 => CursorIcon::ResizeNwSe,
        2 => CursorIcon::ResizeVertical,
        _ => CursorIcon::ResizeNeSw,
    }
}
pub fn paint(ui: &egui::Ui, ctx: &PanelCtx<'_>, painter: &egui::Painter, center: Pos2, resp: &egui::Response) {
    let col = ctx.theme.colors;
    let ink = c(col.text);
    let paper = c(col.bg_panel);
    let line = |pts: Vec<Pos2>| {
        painter.add(Shape::closed_line(pts.clone(), Stroke::new(3., paper)));
        painter.add(Shape::closed_line(pts, Stroke::new(1.5, ink)));
    };
    let drag = ctx.canvas.gesture.as_ref();
    let lasso = drag.filter(|g| matches!(g.zone, Zone::Freehand | Zone::PolygonalLasso));
    let h = if lasso.is_none() {
        handles(ctx, center, drag.and_then(Gesture::preview))
    } else {
        None
    };
    if let Some(h) = &h {
        line(CORNERS.map(|d| h.center + turn(h.ink_half * d, h.angle)).to_vec());
    }
    let r = ctx.theme.sizes.space_3;
    if let Some(g) = lasso {
        let mut path = g.path.clone();
        let next = (g.zone == Zone::PolygonalLasso).then(|| resp.hover_pos()).flatten();
        let closing = next.is_some_and(|p| g.lasso_closes_at(p, r));
        if let Some(p) = next {
            path.push(if closing { g.start } else { p });
        }
        if path.len() >= 2 {
            painter.add(Shape::line(path.clone(), Stroke::new(3., paper)));
            painter.add(Shape::line(path, Stroke::new(1.5, ink)));
        }
        if g.zone == Zone::PolygonalLasso {
            painter.circle(g.start, r * 0.65, if closing { ink } else { paper }, Stroke::new(1.5, ink));
        }
    } else if let Some(g) = drag
        && g.zone == Zone::Region
        && let Some(p) = resp.interact_pointer_pos()
    {
        line(rectangle(g.start, p).to_vec());
    }
    if ui.input(|i| i.key_down(egui::Key::Space) || i.pointer.middle_down()) {
        return;
    }
    let Some(p) = resp.hover_pos().or_else(|| resp.interact_pointer_pos()) else {
        return;
    };
    let zone = drag
        .map(|g| g.zone)
        .unwrap_or_else(|| h.as_ref().map_or(Zone::Region, |h| h.hit(p)));
    let badge = p + vec2(r * 2., r * 2.);
    let cursor = match zone {
        Zone::Move => CursorIcon::Move,
        Zone::Scale(d) => {
            if let Some(h) = &h {
                painter.rect(
                    Rect::from_center_size(h.at(d), Vec2::splat(h.r * 1.4)),
                    0.,
                    paper,
                    Stroke::new(2., ink),
                    egui::StrokeKind::Inside,
                );
            }
            resize_cursor(d, h.as_ref().map_or(0., |h| h.angle))
        }
        Zone::Rotate => {
            for stroke in [Stroke::new(4., paper), Stroke::new(2., ink)] {
                let mut arc: Vec<_> = (0..=20).map(|i| p + Vec2::angled(i as f32 * 0.25) * r).collect();
                if let Some(&end) = arc.last() {
                    arc.extend([end + vec2(-r * 0.6, -r * 0.5), end, end + vec2(-r * 0.6, r * 0.5)]);
                }
                painter.add(Shape::line(arc, stroke));
            }
            CursorIcon::None
        }
        Zone::Region | Zone::Freehand | Zone::PolygonalLasso => {
            if ctx.tools.settings.select.mode != SelectionMode::PolygonalLasso
                && drag.is_none()
                && pick(
                    ctx.scene,
                    ctx.transport.frame,
                    ctx.canvas.to_scene(center, p),
                    ctx.theme.sizes.space_2 / ctx.canvas.zoom,
                )
                .is_some()
            {
                CursorIcon::Default
            } else {
                match ctx.tools.settings.select.mode {
                    SelectionMode::Rectangle => line(CORNERS.map(|d| badge + d * r * 0.75).to_vec()),
                    SelectionMode::Lasso => {
                        painter.circle(badge, r * 0.75, paper, Stroke::new(1.5, ink));
                        painter.line_segment([badge + vec2(0., r * 0.75), badge + vec2(-r, r * 1.4)], Stroke::new(2., ink));
                    }
                    SelectionMode::PolygonalLasso => {
                        let points = [badge + vec2(-r, r * 0.65), badge, badge + vec2(r, r * 0.65)];
                        painter.add(Shape::line(points.to_vec(), Stroke::new(2., ink)));
                        for point in points {
                            painter.circle_filled(point, r * 0.22, ink);
                        }
                    }
                }
                CursorIcon::Crosshair
            }
        }
    };
    ui.ctx().set_cursor_icon(cursor);
}

#[derive(Clone, Copy)]
enum Field {
    Position(usize),
    Rotation,
    Scale(usize),
}
impl Field {
    fn value(self, p: Pose) -> f32 {
        match self {
            Self::Position(i) => p.center.get(i).copied().unwrap_or_default(),
            Self::Rotation => p.degrees,
            Self::Scale(i) => p.percent.get(i).copied().unwrap_or_default(),
        }
    }
    fn edit(self, mut p: Pose, value: f32, lock: bool) -> Option<Pose> {
        if !value.is_finite() {
            return None;
        }
        match self {
            Self::Position(i) => *p.center.get_mut(i)? = value,
            Self::Rotation => p.degrees = normalize_rotation(value),
            Self::Scale(i) => {
                if lock {
                    let k = value / p.percent.get(i)?;
                    p.percent = p.percent.map(|x| x * k);
                }
                *p.percent.get_mut(i)? = value;
            }
        }
        p.valid().then_some(p)
    }
}
pub fn properties(
    ui: &mut egui::Ui,
    scene: &PrototypeScene,
    view: &CanvasView,
    settings: &mut SelectSettings,
    intents: &mut Vec<Intent>,
    lang: Lang,
) {
    let t = |m: Msg| m.text(lang);
    let selection = scene.selection();
    let enabled = selection.is_some() && view.gesture.is_none();
    let pose = view
        .gesture
        .as_ref()
        .and_then(Gesture::preview)
        .or_else(|| selection.map(|s| s.pose))
        .unwrap_or_default();
    let mut changed = None;
    for (field, name) in [
        (Field::Position(0), format!("{} X (px)", t(Msg::Position))),
        (Field::Position(1), format!("{} Y (px)", t(Msg::Position))),
        (Field::Rotation, format!("{} (°)", t(Msg::Rotation))),
        (Field::Scale(0), format!("{} X (%)", t(Msg::Scale))),
        (Field::Scale(1), format!("{} Y (%)", t(Msg::Scale))),
    ] {
        let label = ui.label(&name);
        let id = ui.make_persistent_id(&name);
        let value = field.value(pose);
        let display = if selection.is_some() { value.to_string() } else { String::new() };
        let mut buf = ui.data_mut(|d| d.get_temp::<String>(id)).unwrap_or_else(|| display.clone());
        let response = ui
            .add_enabled(
                enabled,
                egui::TextEdit::singleline(&mut buf)
                    .id(id)
                    .desired_width(ui.spacing().text_edit_width.min(100.)),
            )
            .labelled_by(label.id);
        // Tab can focus the linked axis before the previous field's command
        // runs. Only retain an actual draft, never a stale display value.
        if response.has_focus() && buf != display {
            ui.data_mut(|d| d.insert_temp(id, buf));
        } else {
            ui.data_mut(|d| d.remove::<String>(id));
            if enabled
                && !response.has_focus()
                && response.lost_focus()
                && buf != display
                && !ui.input(|i| i.key_pressed(egui::Key::Escape))
            {
                match buf.trim().parse().ok().and_then(|n| field.edit(pose, n, settings.lock_ratio)) {
                    Some(p) => changed = Some(p),
                    None => intents.push(Intent::Status(Msg::InvalidTransform)),
                }
            }
        }
        ui.end_row();
    }
    ui.add_enabled(enabled, egui::Checkbox::new(&mut settings.lock_ratio, t(Msg::LockRatio)));
    ui.end_row();
    for (axis, label) in [(0, Msg::FlipHorizontal), (1, Msg::FlipVertical)] {
        if ui.add_enabled(enabled, egui::Button::new(t(label))).clicked() {
            let mut p = changed.unwrap_or(pose);
            if let Some(v) = p.flipped.get_mut(axis) {
                *v = !*v;
            }
            changed = Some(p);
        }
    }
    ui.end_row();
    let summary = if let Some(s) = selection {
        let summary = ui.label(format!("{} {}", t(Msg::SelectedStrokes), s.targets().count()));
        if let Some(pose) = changed
            && pose != s.pose
            && let Some(cmd) = scene.transform_selection(pose)
        {
            intents.push(Intent::Scene(cmd));
        }
        summary
    } else {
        ui.label(t(Msg::NothingSelected))
    };
    ui.ctx()
        .accesskit_node_builder(summary.id, |node| node.set_live(egui::accesskit::Live::Polite));
    ui.end_row();
}

/// Provide individual keyboard access even to completely overlapping strokes.
pub fn stroke_list(ui: &mut egui::Ui, ctx: &mut PanelCtx<'_>) {
    if ctx.transport.playing {
        return;
    }
    let frame = ctx.transport.frame;
    let mut targets: BTreeSet<_> = ctx.scene.selection().into_iter().flat_map(Selection::targets).collect();
    for (key, _) in eligible(ctx.scene, frame) {
        let Some(layer) = ctx.scene.layer(key.0) else { continue };
        let mut selected = targets.contains(&key);
        let Some(index) = layer
            .drawings
            .get(&key.1)
            .and_then(|strokes| strokes.iter().position(|s| s.id == key.2))
        else {
            continue;
        };
        let label = format!("{} · {} {}", layer.name, ctx.t(Msg::StrokeNumber), index + 1);
        let r = ui.checkbox(&mut selected, label);
        if r.gained_focus() {
            r.scroll_to_me(None);
        }
        if r.changed() {
            if selected {
                targets.insert(key);
            } else {
                targets.remove(&key);
            }
            ctx.intents.push(Intent::Pick(frame, targets.clone()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nc_ui_model::scene::SceneCommand;
    #[test]
    fn region_contains_boundary_points_but_rejects_segments_leaving_a_concavity() {
        let poly = [[0., 0.], [10., 0.], [10., 10.], [6., 10.], [6., 4.], [4., 4.], [4., 10.], [0., 10.]].map(Pos2::from);
        let path = |y| [Pos2::new(2., y), Pos2::new(8., y)];
        assert!(enclosed(&poly, &path(2.)));
        assert!(!enclosed(&poly, &path(8.)));
        assert!(enclosed(&poly, &path(3.5)));
        assert!(enclosed(&poly, &path(4.)));
        assert!(enclosed(&poly, &[Pos2::new(0., 5.)]));
        assert!(!enclosed(&poly, &[Pos2::new(4., 10.), Pos2::new(6., 4.3)]));
    }
    #[test]
    fn rotated_handles_stay_distinct_and_anchor_scaling() {
        let mut scene = PrototypeScene::empty(1);
        let id = scene
            .apply(SceneCommand::CreateVectorLayer {
                name: "Test".into(),
                above: None,
            })
            .expect("layer")
            .created
            .expect("id");
        scene
            .apply(SceneCommand::AddStroke {
                layer: id,
                frame: 0,
                stroke: nc_ui_model::scene::Stroke {
                    points: vec![[-40., -20.], [40., 20.]],
                    rgba: [255; 4],
                    width: 2.,
                },
            })
            .expect("stroke");
        scene.select(0, eligible(&scene, 0).map(|(k, _)| k).collect());
        let mut s = scene.selection().expect("selection").clone();
        s.pose.degrees = 37.;
        let mut view = CanvasView::default();
        view.rotation = 1.2;
        view.pan = vec2(17., -23.);
        for (zoom, angle) in [(0.02, 1.2), (0.33, -0.7), (1., 0.), (64., 1.6)] {
            view.zoom = zoom;
            view.rotation = angle;
            let h = Handles::new(&view, Pos2::new(100., 200.), &s, s.pose, 6.);
            assert_eq!(h.hit(h.center), Zone::Move);
            for d in CORNERS {
                assert_eq!(h.hit(h.outside(d)), Zone::Rotate);
            }
            for d in CORNERS.into_iter().chain(EDGES) {
                let start = h.at(d);
                let zone = h.hit(start);
                assert_eq!(zone, Zone::Scale(d));
                assert_eq!(resize_cursor(d, h.angle), resize_cursor(-d, h.angle));
                assert_ne!(resize_cursor(d, h.angle), resize_cursor(d, h.angle + std::f32::consts::FRAC_PI_2));
                let gesture = Gesture {
                    zone,
                    start,
                    context: GestureContext {
                        frame: 0,
                        revision: 0,
                        active_layer: None,
                        rect: Rect::from_center_size(Pos2::new(100., 200.), Vec2::splat(100.)),
                        pan: view.pan,
                        zoom,
                        rotation: view.rotation,
                    },
                    path: vec![],
                    mods: Modifiers::NONE,
                    pose: None,
                };
                let p = start + turn(d * h.half, h.angle);
                let scaled = h.transform(&s, &gesture, p, &view, Modifiers::SHIFT, false);
                let after = Handles::new(&view, gesture.context.rect.center(), &s, scaled, h.r);
                assert!(h.at(-d).distance(after.at(-d)) < 0.01);
                assert!((scaled.percent[0] - 150.).abs() < 0.001 && scaled.percent[0] == scaled.percent[1]);
                let centered = h.transform(&s, &gesture, p, &view, Modifiers::ALT, false);
                assert_eq!(centered.center, s.pose.center);
                assert!((centered.percent[0] - (100. + 100. * d.x.abs())).abs() < 0.001);
                let locked = h.transform(&s, &gesture, p, &view, Modifiers::NONE, true);
                assert_eq!(locked, scaled);
            }
        }
    }

    #[test]
    fn rotation_drag_and_numeric_edit_use_the_same_wraparound() {
        let mut scene = PrototypeScene::empty(1);
        let layer = scene
            .apply(SceneCommand::CreateVectorLayer {
                name: "Ink".into(),
                above: None,
            })
            .expect("layer")
            .created
            .expect("id");
        scene
            .apply(SceneCommand::AddStroke {
                layer,
                frame: 0,
                stroke: nc_ui_model::scene::Stroke {
                    points: vec![[0., 0.]],
                    width: 12.,
                    rgba: [255; 4],
                },
            })
            .expect("dot");
        scene.select(0, eligible(&scene, 0).map(|(key, _)| key).collect());
        let mut selection = scene.selection().expect("dot selected").clone();
        selection.pose.degrees = 359.;
        let view = CanvasView::default();
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::splat(100.));
        let handles = Handles::new(&view, rect.center(), &selection, selection.pose, 6.);
        let start = handles.pivot + vec2(24., 0.);
        let gesture = Gesture {
            context: GestureContext {
                frame: 0,
                revision: 0,
                active_layer: None,
                rect,
                pan: view.pan,
                zoom: view.zoom,
                rotation: view.rotation,
            },
            zone: Zone::Rotate,
            start,
            path: vec![],
            mods: Modifiers::NONE,
            pose: None,
        };
        let end = handles.pivot + turn(start - handles.pivot, 2_f32.to_radians());
        let pointer = handles.transform(&selection, &gesture, end, &view, Modifiers::NONE, false);
        let numeric = Field::Rotation.edit(selection.pose, 361., false).expect("rotation");
        assert!((pointer.degrees - numeric.degrees).abs() < 0.001);
        assert_eq!(pointer.center, numeric.center);
        assert_eq!(Field::Rotation.edit(selection.pose, -1., false).expect("rotation").degrees, 359.);
        let locked = Field::Scale(0).edit(selection.pose, 200., true).expect("ratio lock");
        assert_eq!(locked.percent, [200., 200.]);
    }
}
