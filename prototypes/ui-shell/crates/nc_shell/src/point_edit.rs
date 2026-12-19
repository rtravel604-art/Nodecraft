//! Point Edit: shows the anchors of lines, selects them with a click, Lasso or
//! Rectangle, and reshapes lines by dragging anchors, handles or the line
//! between two anchors. Gestures work in logical screen points. Each finished
//! drag, key press or button sends one `EditPaths` command, so it is one undo
//! step; a drag previews its result without changing the scene.
use crate::{
    app::{Intent, PanelCtx},
    style::c,
};
use eframe::egui::{self, CursorIcon, Key, Modifiers, PointerButton, Pos2, Rect, Shape, Stroke, Vec2};
use nc_ui_model::{
    i18n::Msg,
    path::{Path, Side},
    scene::{PrototypeScene, SceneCommand},
    selection::{Target, eligible, stroke_hit},
    tools::{CurveType, HandleMode, PointEditSettings, PointSelection, SelectionMode},
};
use std::collections::{BTreeMap, BTreeSet};

/// An anchor: its stroke and its index in the stroke's path.
pub type PointRef = (Target, usize);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Grab {
    Node(Target, usize),
    Handle(Target, usize, Side),
    /// A segment and the curve parameter of the grabbed spot on it.
    Segment(Target, usize, f32),
    Region,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct GestureContext {
    frame: usize,
    pan: Vec2,
    zoom: f32,
    rotation: f32,
    rect: Rect,
}

#[derive(Clone, Debug)]
struct Drag {
    context: GestureContext,
    grab: Grab,
    start: Pos2,
    outline: Vec<Pos2>,
    mods: Modifiers,
    preview: BTreeMap<Target, Option<Path>>,
}

/// View state only: which lines show their points, which points are
/// selected, and an unfinished drag. Never part of the scene or its history.
#[derive(Clone, Debug, Default)]
pub struct PointState {
    frame: usize,
    shown: BTreeSet<Target>,
    selected: BTreeSet<PointRef>,
    drag: Option<Drag>,
}

impl PointState {
    pub fn selected_count(&self) -> usize {
        self.selected.len()
    }

    #[cfg(test)]
    /// Lines whose points are shown.
    pub fn shown(&self) -> &BTreeSet<Target> {
        &self.shown
    }

    #[cfg(test)]
    pub fn selected(&self) -> &BTreeSet<PointRef> {
        &self.selected
    }

    pub fn has_selection(&self) -> bool {
        !self.selected.is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.shown.is_empty() && self.selected.is_empty() && self.drag.is_none()
    }

    /// Cancels an unfinished drag. Returns whether there was one.
    pub fn cancel_drag(&mut self) -> bool {
        self.drag.take().is_some()
    }

    pub fn clear(&mut self) {
        let frame = self.frame;
        *self = Self { frame, ..Self::default() };
    }

    /// The geometry a drag previews for `target`: `Some(None)` hides it.
    pub fn preview(&self, target: Target) -> Option<Option<&Path>> {
        self.drag.as_ref()?.preview.get(&target).map(Option::as_ref)
    }

    /// Drops lines and points that are no longer editable at `frame`, for
    /// example after Undo, hiding or locking a layer, or a frame change.
    pub fn reconcile(&mut self, scene: &PrototypeScene, frame: usize) {
        if frame != self.frame {
            *self = Self { frame, ..Self::default() };
            return;
        }
        let counts: BTreeMap<Target, usize> = eligible(scene, frame).map(|(k, s)| (k, node_count(s))).collect();
        self.shown.retain(|t| counts.contains_key(t));
        self.selected.retain(|(t, i)| counts.get(t).is_some_and(|n| i < n));
        self.shown.extend(self.selected.iter().map(|(t, _)| *t));
        if let Some(drag) = &self.drag
            && drag.preview.keys().any(|t| !counts.contains_key(t))
        {
            self.drag = None;
        }
    }

    fn by_target(&self) -> BTreeMap<Target, BTreeSet<usize>> {
        let mut out = BTreeMap::<_, BTreeSet<_>>::new();
        for &(t, i) in &self.selected {
            out.entry(t).or_default().insert(i);
        }
        out
    }
}

fn node_count(s: &nc_ui_model::scene::StoredStroke) -> usize {
    s.path
        .as_ref()
        .map_or_else(|| Path::from_polyline(&s.points).nodes.len(), |p| p.nodes.len())
}

fn path_of(scene: &PrototypeScene, frame: usize, target: Target) -> Option<Path> {
    eligible(scene, frame).find(|(k, _)| *k == target).map(|(_, s)| s.editable_path())
}

fn sub(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn hit(ctx: &PanelCtx<'_>, center: Pos2, p: Pos2) -> Grab {
    let r = ctx.theme.sizes.space_3;
    let view = &*ctx.canvas;
    let state = &view.points;
    let frame = ctx.transport.frame;
    let shown: Vec<_> = eligible(ctx.scene, frame)
        .filter(|(k, _)| state.shown.contains(k))
        .map(|(k, s)| (k, s.editable_path()))
        .collect();
    for (t, path) in &shown {
        for (i, n) in path.nodes.iter().enumerate() {
            if !state.selected.contains(&(*t, i)) {
                continue;
            }
            for side in [Side::Out, Side::In] {
                if n.has_handle(side) && view.to_screen(center, n.handle(side)).distance(p) <= r {
                    return Grab::Handle(*t, i, side);
                }
            }
        }
    }
    let nearest = shown
        .iter()
        .flat_map(|(t, path)| {
            path.nodes
                .iter()
                .enumerate()
                .map(move |(i, n)| (*t, i, view.to_screen(center, n.anchor).distance(p)))
        })
        .filter(|(_, _, d)| *d <= r)
        .min_by(|a, b| a.2.total_cmp(&b.2));
    if let Some((t, i, _)) = nearest {
        return Grab::Node(t, i);
    }
    let q = view.to_scene(center, p);
    let tolerance = r / view.zoom.max(crate::canvas::ZOOM_MIN);
    for (t, s) in eligible(ctx.scene, frame) {
        if !stroke_hit(s, q, tolerance) {
            continue;
        }
        let path = s.editable_path();
        let best = (0..path.segment_count())
            .filter_map(|i| path.nearest_on_segment(i, q).map(|(u, d)| (i, u, d)))
            .min_by(|a, b| a.2.total_cmp(&b.2));
        if let Some((i, u, d)) = best
            && d <= tolerance + s.width * 0.5
        {
            return Grab::Segment(t, i, u);
        }
    }
    Grab::Region
}

fn modifies(mods: Modifiers, settings: &PointEditSettings) -> (bool, bool) {
    let add = mods.shift || settings.selection == PointSelection::Add;
    let toggle = mods.ctrl || mods.command;
    (add, toggle)
}

fn choose(state: &mut PointState, hits: impl IntoIterator<Item = PointRef>, mods: Modifiers, settings: &PointEditSettings) {
    let (add, toggle) = modifies(mods, settings);
    if !add && !toggle {
        state.selected.clear();
    }
    for h in hits {
        if !toggle || !state.selected.remove(&h) {
            state.selected.insert(h);
        }
        state.shown.insert(h.0);
    }
}

fn has_area(poly: &[Pos2]) -> bool {
    let Some(&first) = poly.first() else { return false };
    let Some(&second) = poly.iter().find(|p| p.distance(first) > 0.0001) else {
        return false;
    };
    let cross = |a: Vec2, b: Vec2| a.x * b.y - a.y * b.x;
    poly.iter().any(|p| cross(second - first, *p - first).abs() > 0.0001)
}

fn inside(poly: &[Pos2], p: Pos2) -> bool {
    let mut parity = false;
    for (a, b) in poly.iter().zip(poly.iter().cycle().skip(1)) {
        if nc_ui_model::scene::distance_to_segment(p.into(), (*a).into(), (*b).into()) <= 0.0001 {
            return true;
        }
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
            parity = !parity;
        }
    }
    parity
}

fn rectangle(a: Pos2, b: Pos2) -> [Pos2; 4] {
    let r = Rect::from_two_pos(a, b);
    [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()]
}

fn choose_region(ctx: &mut PanelCtx<'_>, center: Pos2, poly: &[Pos2], mods: Modifiers) {
    if !has_area(poly) {
        return;
    }
    let hits: Vec<PointRef> = eligible(ctx.scene, ctx.transport.frame)
        .flat_map(|(t, s)| {
            s.editable_path()
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| inside(poly, ctx.canvas.to_screen(center, n.anchor)))
                .map(|(i, _)| (t, i))
                .collect::<Vec<_>>()
        })
        .collect();
    choose(&mut ctx.canvas.points, hits, mods, &ctx.tools.settings.point_edit);
}

fn linked(settings: &PointEditSettings, mods: Modifiers) -> bool {
    // Alt switches between linked and independent handles for one drag.
    (settings.handles == HandleMode::Linked) != mods.alt
}

fn preview(ctx: &PanelCtx<'_>, center: Pos2, drag: &Drag, p: Pos2, mods: Modifiers) -> BTreeMap<Target, Option<Path>> {
    let frame = ctx.transport.frame;
    let delta = sub(ctx.canvas.to_scene(center, p), ctx.canvas.to_scene(center, drag.start));
    let linked = linked(&ctx.tools.settings.point_edit, mods);
    let mut out = BTreeMap::new();
    match drag.grab {
        Grab::Node(..) => {
            for (t, nodes) in ctx.canvas.points.by_target() {
                if let Some(mut path) = path_of(ctx.scene, frame, t) {
                    path.translate_nodes(&nodes, delta);
                    out.insert(t, Some(path));
                }
            }
        }
        Grab::Handle(t, i, side) => {
            if let Some(mut path) = path_of(ctx.scene, frame, t)
                && let Some(n) = path.nodes.get(i)
            {
                let h = n.handle(side);
                path.set_handle(i, side, [h[0] + delta[0], h[1] + delta[1]], linked);
                out.insert(t, Some(path));
            }
        }
        Grab::Segment(t, i, u) => {
            if let Some(mut path) = path_of(ctx.scene, frame, t) {
                path.bend(i, u, delta, linked);
                out.insert(t, Some(path));
            }
        }
        Grab::Region => {}
    }
    out
}

fn edit(ctx: &mut PanelCtx<'_>, edits: BTreeMap<Target, Option<Path>>) {
    if !edits.is_empty() {
        ctx.intents.push(Intent::Scene(SceneCommand::EditPaths {
            frame: ctx.transport.frame,
            edits,
        }));
    }
}

/// Adds a point on segment `i` of `target` and selects it.
fn insert_at(ctx: &mut PanelCtx<'_>, target: Target, i: usize, u: f32, mods: Modifiers) {
    let Some(mut path) = path_of(ctx.scene, ctx.transport.frame, target) else {
        return;
    };
    let smooth = ctx.tools.settings.point_edit.curve == CurveType::Smooth;
    let Some(at) = path.insert(i, u, smooth) else { return };
    let state = &mut ctx.canvas.points;
    state.selected = std::mem::take(&mut state.selected)
        .into_iter()
        .map(|(t, j)| (t, if t == target && j >= at { j + 1 } else { j }))
        .collect();
    choose(state, [(target, at)], mods, &ctx.tools.settings.point_edit);
    edit(ctx, BTreeMap::from([(target, Some(path))]));
}

/// Removes the selected points. A line that loses every point is removed.
pub fn delete_points(ctx: &mut PanelCtx<'_>) {
    let frame = ctx.transport.frame;
    let edits: BTreeMap<_, _> = ctx
        .canvas
        .points
        .by_target()
        .into_iter()
        .filter_map(|(t, nodes)| Some((t, path_of(ctx.scene, frame, t)?.without(&nodes))))
        .collect();
    ctx.canvas.points.selected.clear();
    edit(ctx, edits);
}

/// Makes the selected points smooth or sharp, following Curve type.
pub fn apply_curve(ctx: &mut PanelCtx<'_>) {
    let frame = ctx.transport.frame;
    let curve = ctx.tools.settings.point_edit.curve;
    let edits = ctx
        .canvas
        .points
        .by_target()
        .into_iter()
        .filter_map(|(t, nodes)| {
            let mut path = path_of(ctx.scene, frame, t)?;
            match curve {
                CurveType::Smooth => path.make_smooth(&nodes),
                CurveType::Corner => path.make_corner(&nodes),
            }
            Some((t, Some(path)))
        })
        .collect();
    edit(ctx, edits);
}

/// Adds a point halfway along every segment whose two ends are selected.
pub fn add_points(ctx: &mut PanelCtx<'_>) {
    let frame = ctx.transport.frame;
    let smooth = ctx.tools.settings.point_edit.curve == CurveType::Smooth;
    let mut edits = BTreeMap::new();
    let mut selected = BTreeSet::new();
    for (t, nodes) in ctx.canvas.points.by_target() {
        let Some(mut path) = path_of(ctx.scene, frame, t) else { continue };
        let segments: Vec<_> = (0..path.segment_count())
            .filter(|&i| path.segment_ends(i).is_some_and(|(a, b)| nodes.contains(&a) && nodes.contains(&b)))
            .collect();
        let mut added = Vec::new();
        // Insert from the end so earlier indices stay valid.
        for &i in segments.iter().rev() {
            if let Some(at) = path.insert(i, 0.5, smooth) {
                added.push(at);
            }
        }
        if added.is_empty() {
            selected.extend(nodes.iter().map(|&i| (t, i)));
            continue;
        }
        // Each new point sits right after its segment's start anchor; map the
        // old indices past every inserted point and select the new points too.
        let mut starts: Vec<_> = segments.clone();
        starts.sort_unstable();
        for &j in &nodes {
            let shift = starts.iter().filter(|&&s| s < j).count();
            selected.insert((t, j + shift));
        }
        for (k, &s) in starts.iter().enumerate() {
            selected.insert((t, s + k + 1));
        }
        edits.insert(t, Some(path));
    }
    if !edits.is_empty() {
        ctx.canvas.points.selected = selected;
    }
    edit(ctx, edits);
}

/// Smooths the lines that have selected points, or every line shown.
pub fn smooth_strokes(ctx: &mut PanelCtx<'_>) {
    let frame = ctx.transport.frame;
    let strength = ctx.tools.settings.point_edit.smoothing;
    let state = &ctx.canvas.points;
    let targets: BTreeSet<Target> = if state.selected.is_empty() {
        state.shown.clone()
    } else {
        state.selected.iter().map(|(t, _)| *t).collect()
    };
    let edits = targets
        .into_iter()
        .filter_map(|t| Some((t, Some(path_of(ctx.scene, frame, t)?.smoothed(strength)))))
        .collect();
    // Anchor indices change; keep the lines shown but drop point choices.
    ctx.canvas.points.selected.clear();
    edit(ctx, edits);
}

fn keyboard(ui: &egui::Ui, ctx: &mut PanelCtx<'_>) {
    let (all, delete, shift, arrows) = ui.input(|i| {
        let arrows = [
            (Key::ArrowLeft, [-1., 0.]),
            (Key::ArrowRight, [1., 0.]),
            (Key::ArrowUp, [0., -1.]),
            (Key::ArrowDown, [0., 1.]),
        ]
        .into_iter()
        .filter(|(k, _)| i.key_pressed(*k))
        .fold([0f32; 2], |acc, (_, d)| [acc[0] + d[0], acc[1] + d[1]]);
        (
            i.modifiers.command && i.key_pressed(Key::A),
            i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace),
            i.modifiers.shift,
            arrows,
        )
    });
    let frame = ctx.transport.frame;
    if all {
        let state = &mut ctx.canvas.points;
        if state.shown.is_empty() {
            state.shown = eligible(ctx.scene, frame).map(|(k, _)| k).collect();
        }
        state.selected = eligible(ctx.scene, frame)
            .filter(|(k, _)| state.shown.contains(k))
            .flat_map(|(k, s)| (0..node_count(s)).map(move |i| (k, i)))
            .collect();
    }
    if delete && ctx.canvas.points.has_selection() {
        delete_points(ctx);
    }
    if arrows != [0., 0.] && ctx.canvas.points.has_selection() {
        // Arrows follow the screen even when the view is rotated.
        let step = if shift { 10. } else { 1. };
        let (s, co) = (-ctx.canvas.rotation).sin_cos();
        let [x, y] = arrows;
        let delta = [(x * co - y * s) * step, (x * s + y * co) * step];
        let edits = ctx
            .canvas
            .points
            .by_target()
            .into_iter()
            .filter_map(|(t, nodes)| {
                let mut path = path_of(ctx.scene, frame, t)?;
                path.translate_nodes(&nodes, delta);
                Some((t, Some(path)))
            })
            .collect();
        edit(ctx, edits);
    }
}

pub fn input(ui: &egui::Ui, ctx: &mut PanelCtx<'_>, resp: &egui::Response, center: Pos2, pan: bool) {
    let primary = PointerButton::Primary;
    let frame = ctx.transport.frame;
    ctx.canvas.points.reconcile(ctx.scene, frame);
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
    if pan || !focused || gone {
        ctx.canvas.points.drag = None;
        return;
    }
    let context = GestureContext {
        frame,
        pan: ctx.canvas.pan,
        zoom: ctx.canvas.zoom,
        rotation: ctx.canvas.rotation,
        rect: resp.rect,
    };
    if ctx.canvas.points.drag.as_ref().is_some_and(|d| d.context != context) {
        ctx.canvas.points.drag = None;
        return;
    }
    if resp.has_focus() && ctx.canvas.points.drag.is_none() {
        keyboard(ui, ctx);
    }
    let Some(p) = pos else {
        ctx.canvas.points.drag = None;
        return;
    };
    let settings = ctx.tools.settings.point_edit.clone();
    if resp.double_clicked_by(primary) {
        if let Grab::Segment(t, i, u) = hit(ctx, center, p) {
            insert_at(ctx, t, i, u, mods);
        }
        return;
    }
    if resp.clicked_by(primary) {
        let (add, toggle) = modifies(mods, &settings);
        let grab = hit(ctx, center, p);
        let state = &mut ctx.canvas.points;
        match grab {
            Grab::Node(t, i) => choose(state, [(t, i)], mods, &settings),
            Grab::Handle(..) => {}
            Grab::Segment(t, ..) => {
                if !add && !toggle {
                    state.selected.clear();
                    state.shown.clear();
                }
                state.shown.insert(t);
            }
            Grab::Region => {
                if !add && !toggle {
                    state.clear();
                }
            }
        }
    }
    if resp.drag_started_by(primary) {
        resp.request_focus();
        let start = origin.unwrap_or(p);
        let grab = hit(ctx, center, start);
        match grab {
            Grab::Node(t, i) if !ctx.canvas.points.selected.contains(&(t, i)) => {
                choose(&mut ctx.canvas.points, [(t, i)], mods, &settings);
            }
            Grab::Segment(t, ..) => {
                ctx.canvas.points.shown.insert(t);
            }
            _ => {}
        }
        ctx.canvas.points.drag = Some(Drag {
            context,
            grab,
            start,
            outline: vec![start],
            mods,
            preview: BTreeMap::new(),
        });
    }
    let Some(mut drag) = ctx.canvas.points.drag.take() else { return };
    let stop = resp.drag_stopped_by(primary);
    if (stop && !released) || (!stop && !down) {
        return;
    }
    if drag.grab == Grab::Region {
        if stop || drag.outline.last().is_none_or(|last| last.distance(p) >= 1.) {
            drag.outline.push(p);
        }
        if stop {
            let outline = match settings.mode {
                SelectionMode::Rectangle => rectangle(drag.start, p).to_vec(),
                _ => drag.outline,
            };
            choose_region(ctx, center, &outline, drag.mods);
            return;
        }
    } else {
        drag.preview = preview(ctx, center, &drag, p, mods);
        if stop {
            if p != drag.start {
                edit(ctx, drag.preview);
            }
            return;
        }
    }
    ctx.canvas.points.drag = Some(drag);
}

pub fn paint(ui: &egui::Ui, ctx: &PanelCtx<'_>, painter: &egui::Painter, center: Pos2, resp: &egui::Response) {
    let col = ctx.theme.colors;
    let ink = c(col.text);
    let paper = c(col.bg_panel);
    let r = ctx.theme.sizes.space_3;
    let state = &ctx.canvas.points;
    let view = &*ctx.canvas;
    for (t, s) in eligible(ctx.scene, ctx.transport.frame).filter(|(t, _)| state.shown.contains(t)) {
        let path = match state.preview(t) {
            Some(None) => continue,
            Some(Some(p)) => p.clone(),
            None => s.editable_path(),
        };
        for (i, n) in path.nodes.iter().enumerate() {
            let at = view.to_screen(center, n.anchor);
            let selected = state.selected.contains(&(t, i));
            if selected {
                for side in [Side::In, Side::Out] {
                    if n.has_handle(side) {
                        let h = view.to_screen(center, n.handle(side));
                        painter.line_segment([at, h], Stroke::new(3., paper));
                        painter.line_segment([at, h], Stroke::new(1., ink));
                        painter.circle(h, r * 0.4, paper, Stroke::new(1.5, ink));
                    }
                }
            }
            // Selection shows as a filled mark, not by colour alone. Smooth
            // points are round and sharp points are square.
            let (fill, outline) = if selected { (ink, paper) } else { (paper, ink) };
            if n.has_handle(Side::In) || n.has_handle(Side::Out) {
                painter.circle(at, r * 0.5, fill, Stroke::new(1.5, outline));
            } else {
                painter.rect(
                    Rect::from_center_size(at, Vec2::splat(r * 0.9)),
                    0.,
                    fill,
                    Stroke::new(1.5, outline),
                    egui::StrokeKind::Middle,
                );
            }
            if selected {
                painter.circle_stroke(at, r * 0.5 + 2., Stroke::new(1., ink));
            }
        }
    }
    let outline = |pts: Vec<Pos2>, closed: bool| {
        for stroke in [Stroke::new(3., paper), Stroke::new(1.5, ink)] {
            painter.add(if closed {
                Shape::closed_line(pts.clone(), stroke)
            } else {
                Shape::line(pts.clone(), stroke)
            });
        }
    };
    if let Some(drag) = &state.drag
        && drag.grab == Grab::Region
        && let Some(p) = resp.interact_pointer_pos()
    {
        match ctx.tools.settings.point_edit.mode {
            SelectionMode::Rectangle => outline(rectangle(drag.start, p).to_vec(), true),
            _ if drag.outline.len() >= 2 => outline(drag.outline.clone(), false),
            _ => {}
        }
    }
    if ui.input(|i| i.key_down(Key::Space) || i.pointer.middle_down()) {
        return;
    }
    let Some(p) = resp.hover_pos().or_else(|| resp.interact_pointer_pos()) else {
        return;
    };
    let cursor = match state.drag.as_ref().map_or_else(|| hit(ctx, center, p), |d| d.grab) {
        Grab::Node(..) | Grab::Handle(..) if state.drag.is_some() => CursorIcon::Grabbing,
        Grab::Node(..) | Grab::Handle(..) => CursorIcon::Grab,
        Grab::Segment(..) => CursorIcon::PointingHand,
        Grab::Region => CursorIcon::Crosshair,
    };
    ui.ctx().set_cursor_icon(cursor);
}

/// Mode, actions and the keyboard list of lines, below the shared settings.
pub fn properties(ui: &mut egui::Ui, ctx: &mut PanelCtx<'_>) {
    let lang = ctx.lang;
    let t = |m: Msg| m.text(lang);
    let idle = ctx.canvas.points.drag.is_none() && !ctx.transport.playing;
    let state = &ctx.canvas.points;
    let selected = state.selected_count();
    let shown = !state.shown.is_empty();
    let pairs = state.by_target().into_iter().any(|(target, nodes)| {
        ctx.scene
            .layer(target.0)
            .and_then(|l| l.drawings.get(&target.1)?.iter().find(|s| s.id == target.2))
            .map(|s| s.editable_path())
            .is_some_and(|path| {
                (0..path.segment_count()).any(|i| path.segment_ends(i).is_some_and(|(a, b)| nodes.contains(&a) && nodes.contains(&b)))
            })
    });
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(idle && (shown || selected > 0), egui::Button::new(t(Msg::PointEditSmooth)))
            .on_hover_text(t(Msg::PointEditSmoothHint))
            .clicked()
        {
            smooth_strokes(ctx);
        }
        if ui
            .add_enabled(idle && pairs, egui::Button::new(t(Msg::PointEditAddPoints)))
            .on_hover_text(t(Msg::PointEditAddHint))
            .clicked()
        {
            add_points(ctx);
        }
        if ui
            .add_enabled(idle && selected > 0, egui::Button::new(t(Msg::PointEditApplyCurve)))
            .clicked()
        {
            apply_curve(ctx);
        }
        if ui
            .add_enabled(idle && selected > 0, egui::Button::new(t(Msg::PointEditDeletePoints)))
            .clicked()
        {
            delete_points(ctx);
        }
    });
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(idle && shown, egui::Button::new(t(Msg::PointEditPrevious)))
            .clicked()
        {
            step_point(ctx, -1);
        }
        if ui.add_enabled(idle && shown, egui::Button::new(t(Msg::PointEditNext))).clicked() {
            step_point(ctx, 1);
        }
    });
    point_fields(ui, ctx, idle);
    ui.add(egui::Label::new(t(Msg::PointEditFieldsHint)).wrap());
    let summary = ui.label(format!("{} {}", t(Msg::PointsSelected), ctx.canvas.points.selected_count()));
    ui.ctx()
        .accesskit_node_builder(summary.id, |node| node.set_live(egui::accesskit::Live::Polite));
    ui.add(egui::Label::new(t(Msg::PointEditKeyboardHint)).wrap());
    if ctx.transport.playing {
        return;
    }
    ui.separator();
    ui.label(t(Msg::PointEditShowPoints));
    let frame = ctx.transport.frame;
    let mut changes = Vec::new();
    for (key, _) in eligible(ctx.scene, frame) {
        let Some(layer) = ctx.scene.layer(key.0) else { continue };
        let Some(index) = layer
            .drawings
            .get(&key.1)
            .and_then(|strokes| strokes.iter().position(|s| s.id == key.2))
        else {
            continue;
        };
        let mut on = ctx.canvas.points.shown.contains(&key);
        let r = ui.checkbox(&mut on, format!("{} · {} {}", layer.name, t(Msg::StrokeNumber), index + 1));
        if r.gained_focus() {
            r.scroll_to_me(None);
        }
        if r.changed() {
            changes.push((key, on));
        }
    }
    let state = &mut ctx.canvas.points;
    for (key, on) in changes {
        if on {
            state.shown.insert(key);
        } else {
            state.shown.remove(&key);
            state.selected.retain(|(t, _)| *t != key);
        }
    }
}

/// Selects the point after (or before) the last selected one, across the
/// lines shown in front-to-back order, wrapping at the ends. With nothing
/// selected it starts at the first (or last) point.
pub fn step_point(ctx: &mut PanelCtx<'_>, direction: isize) {
    let frame = ctx.transport.frame;
    let state = &mut ctx.canvas.points;
    let order: Vec<PointRef> = eligible(ctx.scene, frame)
        .filter(|(k, _)| state.shown.contains(k))
        .flat_map(|(k, s)| (0..node_count(s)).map(move |i| (k, i)))
        .collect();
    let Some(last) = order.len().checked_sub(1) else { return };
    let next = match order.iter().rposition(|p| state.selected.contains(p)) {
        Some(at) => (at as isize + direction).rem_euclid(order.len() as isize) as usize,
        None if direction < 0 => last,
        None => 0,
    };
    if let Some(&p) = order.get(next) {
        state.selected = BTreeSet::from([p]);
    }
}

#[derive(Clone, Copy)]
enum Field {
    Anchor,
    Handle(Side),
}

/// A text field that reports a committed edit: `Some(Ok)` for a finite
/// number, `Some(Err)` for anything else. Enter or leaving the field commits;
/// Escape discards the draft.
fn number_field(ui: &mut egui::Ui, name: &str, value: Option<f32>, enabled: bool) -> Option<Result<f32, ()>> {
    let label = ui.label(name);
    let id = ui.make_persistent_id(("point_edit_field", name));
    let display = value.map(|v| v.to_string()).unwrap_or_default();
    let mut buf = ui.data_mut(|d| d.get_temp::<String>(id)).unwrap_or_else(|| display.clone());
    let response = ui
        .add_enabled(
            enabled,
            egui::TextEdit::singleline(&mut buf)
                .id(id)
                .desired_width(ui.spacing().text_edit_width.min(100.)),
        )
        .labelled_by(label.id);
    if response.has_focus() && buf != display {
        ui.data_mut(|d| d.insert_temp(id, buf));
        return None;
    }
    ui.data_mut(|d| d.remove::<String>(id));
    (enabled && response.lost_focus() && buf != display && !ui.input(|i| i.key_pressed(Key::Escape)))
        .then(|| buf.trim().parse::<f32>().ok().filter(|v| v.is_finite()).ok_or(()))
}

/// Position fields for the one selected point and its two handles.
fn point_fields(ui: &mut egui::Ui, ctx: &mut PanelCtx<'_>, idle: bool) {
    let lang = ctx.lang;
    let t = |m: Msg| m.text(lang);
    let frame = ctx.transport.frame;
    let state = &ctx.canvas.points;
    let one = if state.selected.len() == 1 {
        state.selected.first().copied()
    } else {
        None
    };
    let node = one.and_then(|(target, i)| Some((target, i, *path_of(ctx.scene, frame, target)?.nodes.get(i)?)));
    let enabled = idle && node.is_some();
    let mut committed = None;
    egui::Grid::new("point_edit_fields").num_columns(2).show(ui, |ui| {
        for (field, part) in [
            (Field::Anchor, Msg::PointEditPoint),
            (Field::Handle(Side::In), Msg::PointEditHandleIn),
            (Field::Handle(Side::Out), Msg::PointEditHandleOut),
        ] {
            for (axis, letter) in [(0, "X"), (1, "Y")] {
                let value = node.and_then(|(_, _, n)| {
                    let p = match field {
                        Field::Anchor => n.anchor,
                        Field::Handle(side) => n.handle(side),
                    };
                    p.get(axis).copied()
                });
                if let Some(result) = number_field(ui, &format!("{} {letter} (px)", t(part)), value, enabled) {
                    committed = Some((field, axis, result));
                }
                ui.end_row();
            }
        }
    });
    let (Some((field, axis, result)), Some((target, i, n))) = (committed, node) else {
        return;
    };
    let Ok(value) = result else {
        ctx.intents.push(Intent::Status(Msg::PointEditInvalidValue));
        return;
    };
    let Some(mut path) = path_of(ctx.scene, frame, target) else {
        return;
    };
    match field {
        Field::Anchor => {
            let mut delta = [0.; 2];
            if let (Some(d), Some(old)) = (delta.get_mut(axis), n.anchor.get(axis)) {
                *d = value - old;
            }
            path.translate_nodes(&BTreeSet::from([i]), delta);
        }
        Field::Handle(side) => {
            let mut h = n.handle(side);
            if let Some(v) = h.get_mut(axis) {
                *v = value;
            }
            path.set_handle(i, side, h, linked(&ctx.tools.settings.point_edit, Modifiers::NONE));
        }
    }
    edit(ctx, BTreeMap::from([(target, Some(path))]));
}

/// Hint for the active selection mode.
pub fn mode_hint(mode: SelectionMode) -> Msg {
    match mode {
        SelectionMode::Rectangle => Msg::PointEditRectangleHint,
        _ => Msg::PointEditLassoHint,
    }
}
