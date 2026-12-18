//! Paint input and previews. The scene command owns region selection and mutation.
use eframe::egui::{self, Key, PointerButton, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};
use nc_ui_model::i18n::Msg;
use nc_ui_model::paint::{MAX_GESTURE_POINTS, PaintTarget};
use nc_ui_model::scene::{DrawingId, LayerId, PaintCommand, SceneCommand};
use nc_ui_model::tools::{PaintSettings, SelectionMode};

use crate::app::{Intent, PanelCtx};
use crate::style::c;

#[derive(Clone, Debug, PartialEq)]
struct Context {
    layer: Option<LayerId>,
    drawing: Option<DrawingId>,
    frame: usize,
    rect: Rect,
    pan: Vec2,
    zoom: f32,
    rotation: f32,
    settings: PaintSettings,
}

#[derive(Clone, Debug)]
enum Outline {
    Freehand(Vec<Pos2>),
    Rectangle(Pos2),
    TwoCorners(Pos2),
    Polygon(Vec<Pos2>),
}

#[derive(Clone, Debug, Default)]
pub(crate) struct PaintInput {
    context: Option<Context>,
    outline: Option<Outline>,
    pub(crate) keyboard: Option<Pos2>,
    pub(crate) focus_requested: bool,
    pub(crate) finish_requested: bool,
    pub(crate) finish_control: Option<(egui::Id, Rect)>,
}

pub(crate) fn gap_properties(ui: &mut egui::Ui, ctx: &PanelCtx<'_>) {
    let gap = ctx.tools.settings.paint.gap;
    let limit = gap.scene_limit();
    if limit > 0.0 {
        let screen = format!("{:.1}", limit * f64::from(ctx.canvas.zoom));
        let label = Msg::PaintGapAtZoom.text_with(ctx.lang, &[("screen", &screen)]);
        ui.add(egui::Label::new(label).wrap());
    }
}

impl PaintInput {
    pub(crate) fn cancel(&mut self) -> bool {
        self.context = None;
        self.keyboard = None;
        self.focus_requested = false;
        self.finish_requested = false;
        self.outline.take().is_some()
    }

    pub(crate) fn can_finish(&self) -> bool {
        matches!(&self.outline, Some(Outline::Polygon(points)) if can_close(points))
    }

    pub(crate) fn has_polygon(&self) -> bool {
        matches!(self.outline, Some(Outline::Polygon(_)))
    }
}

fn can_close(points: &[Pos2]) -> bool {
    let [a, b, rest @ ..] = points else { return false };
    let baseline = *b - *a;
    rest.iter().any(|p| {
        let delta = *p - *a;
        (baseline.x * delta.y - baseline.y * delta.x).abs() > 0.01
    })
}

fn rectangle(start: Pos2, end: Pos2) -> Vec<Pos2> {
    let rect = Rect::from_two_pos(start, end);
    vec![rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()]
}

fn submit(ctx: &mut PanelCtx<'_>, context: &Context, target: PaintTarget) {
    let (Some(layer), Some(drawing)) = (context.layer, context.drawing) else {
        let status = match context.layer.and_then(|id| ctx.scene.layer(id)) {
            Some(layer) if layer.locked => Msg::StatusLayerLocked,
            Some(layer) if !layer.visible => Msg::StatusLayerHidden,
            _ => Msg::PaintMissingDrawing,
        };
        ctx.intents.push(Intent::Status(status));
        return;
    };
    let settings = &context.settings;
    ctx.intents.push(Intent::Scene(SceneCommand::Paint(PaintCommand {
        layer,
        frame: context.frame,
        drawing,
        target,
        mode: settings.mode,
        gap: settings.gap,
        rgba: settings.colour.0,
    })));
}

fn area(ctx: &mut PanelCtx<'_>, context: &Context, path: Vec<Pos2>) {
    let points = path.into_iter().map(|p| ctx.canvas.to_scene(context.rect.center(), p)).collect();
    submit(ctx, context, PaintTarget::Area(points));
}

fn finish_polygon(ctx: &mut PanelCtx<'_>, context: &Context, points: Vec<Pos2>) {
    if can_close(&points) {
        area(ctx, context, points);
    } else {
        ctx.canvas.paint.outline = Some(Outline::Polygon(points));
        ctx.intents.push(Intent::Status(Msg::PaintInvalidGeometry));
    }
}

fn click(ctx: &mut PanelCtx<'_>, context: &Context, p: Pos2, direct: bool, two_corners: bool) {
    match ctx.canvas.paint.outline.take() {
        Some(Outline::Polygon(mut points)) => {
            if direct {
                ctx.canvas.paint.outline = Some(Outline::Polygon(points));
            } else if points.len() >= 2 && points.first().is_some_and(|q| q.distance(p) <= ctx.theme.sizes.space_3) {
                finish_polygon(ctx, context, points);
            } else {
                append(ctx, &mut points, p, Outline::Polygon);
            }
        }
        Some(Outline::TwoCorners(start)) => area(ctx, context, rectangle(start, p)),
        Some(outline) => ctx.canvas.paint.outline = Some(outline),
        None if context.settings.selection == SelectionMode::PolygonalLasso && !direct => {
            ctx.canvas.paint.outline = Some(Outline::Polygon(vec![p]));
        }
        None if context.settings.selection == SelectionMode::Rectangle && two_corners => {
            ctx.canvas.paint.outline = Some(Outline::TwoCorners(p));
        }
        None => submit(ctx, context, PaintTarget::Point(ctx.canvas.to_scene(context.rect.center(), p))),
    }
}

fn append(ctx: &mut PanelCtx<'_>, points: &mut Vec<Pos2>, p: Pos2, wrap: impl FnOnce(Vec<Pos2>) -> Outline) {
    if points.last().is_none_or(|q| q.distance(p) >= 1.0) {
        if points.len() >= MAX_GESTURE_POINTS {
            ctx.intents.push(Intent::Status(Msg::PaintComplexity));
            return;
        }
        points.push(p);
    }
    ctx.canvas.paint.outline = Some(wrap(std::mem::take(points)));
}

pub(crate) fn input(ui: &egui::Ui, ctx: &mut PanelCtx<'_>, response: &egui::Response, navigation: bool) {
    let rect = response.rect;
    let layer = ctx.rows.active;
    let frame = ctx.transport.frame;
    let current = Context {
        layer,
        drawing: layer.and_then(|id| ctx.scene.layer(id)).and_then(|layer| layer.drawing_at(frame)),
        frame,
        rect,
        pan: ctx.canvas.pan,
        zoom: ctx.canvas.zoom,
        rotation: ctx.canvas.rotation,
        settings: ctx.tools.settings.paint.clone(),
    };
    let (escape, focused, gone, touch_cancelled, mods, cursor) = ui.input(|i| {
        (
            i.key_pressed(Key::Escape),
            i.focused,
            i.events.iter().any(|e| matches!(e, egui::Event::PointerGone)),
            i.events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::Touch {
                        phase: egui::TouchPhase::Cancel,
                        ..
                    }
                )
            }),
            i.modifiers,
            i.pointer.latest_pos(),
        )
    });
    let changed = ctx.canvas.paint.context.as_ref().is_some_and(|last| last != &current);
    let finish = std::mem::take(&mut ctx.canvas.paint.finish_requested);
    let request = std::mem::take(&mut ctx.canvas.paint.focus_requested);
    let finish_handoff = ctx.canvas.paint.finish_control.is_some_and(|(id, bounds)| {
        ui.memory(|m| m.has_focus(id))
            || cursor.is_some_and(|p| bounds.contains(p))
            || ui.input(|i| i.pointer.press_origin().is_some_and(|p| bounds.contains(p)))
    });
    // A polygon spans multiple clicks. Pointer departure ends a captured drag
    // but does not invalidate a polygon or a handoff to its completion button.
    let lost_drag = gone && matches!(ctx.canvas.paint.outline, Some(Outline::Freehand(_) | Outline::Rectangle(_)));
    if escape || !focused || navigation || touch_cancelled || lost_drag || (response.lost_focus() && !finish && !request && !finish_handoff)
    {
        if ctx.canvas.paint.cancel() {
            ctx.intents.push(Intent::Status(Msg::PaintCancelled));
        }
        return;
    }
    if changed {
        if ctx.canvas.paint.cancel() {
            ctx.intents.push(Intent::Status(Msg::PaintCancelled));
        }
        // An old outline cannot survive changes to the view or drawing. A
        // fresh activation from Tool Properties targets the current canvas.
        if !request {
            return;
        }
    }
    ctx.canvas.paint.context = Some(current.clone());
    if request {
        response.request_focus();
        ctx.canvas.paint.keyboard = Some(rect.center());
        return;
    }
    // A complete shortcut can arrive in one frame, including modifier release.
    let enter = ui.input(|i| {
        i.events.iter().find_map(|event| match event {
            egui::Event::Key {
                key: Key::Enter,
                pressed: true,
                modifiers,
                ..
            } => Some(*modifiers),
            _ => None,
        })
    });
    if finish || (response.has_focus() && enter.is_some_and(|modifiers| modifiers.command)) {
        if let Some(Outline::Polygon(points)) = ctx.canvas.paint.outline.take() {
            finish_polygon(ctx, &current, points);
        }
        return;
    }
    let primary = PointerButton::Primary;
    if response.clicked_by(primary)
        && let Some(p) = cursor
    {
        ctx.canvas.paint.keyboard = None;
        click(ctx, &current, p, mods.shift, mods.command);
        return;
    }
    if response.drag_started_by(primary)
        && ctx.canvas.paint.outline.is_none()
        && let Some(start) = ui.input(|i| i.pointer.press_origin())
    {
        ctx.canvas.paint.outline = match current.settings.selection {
            SelectionMode::Lasso => Some(Outline::Freehand(vec![start])),
            SelectionMode::Rectangle => Some(Outline::Rectangle(start)),
            SelectionMode::PolygonalLasso => None,
        };
        if ctx.canvas.paint.outline.is_some() {
            ctx.canvas.paint.keyboard = None;
            response.request_focus();
        }
    }
    if response.has_focus()
        && let Some(mut p) = ctx.canvas.paint.keyboard
    {
        ui.input(|i| {
            if i.key_pressed(Key::ArrowLeft) {
                p.x -= 4.0;
            }
            if i.key_pressed(Key::ArrowRight) {
                p.x += 4.0;
            }
            if i.key_pressed(Key::ArrowUp) {
                p.y -= 4.0;
            }
            if i.key_pressed(Key::ArrowDown) {
                p.y += 4.0;
            }
        });
        p = pos2(p.x.clamp(rect.left(), rect.right()), p.y.clamp(rect.top(), rect.bottom()));
        ctx.canvas.paint.keyboard = Some(p);
        if ui.input(|i| i.key_pressed(Key::Backspace))
            && let Some(Outline::Polygon(points)) = &mut ctx.canvas.paint.outline
        {
            points.pop();
        }
        if let Some(modifiers) = enter {
            click(ctx, &current, p, modifiers.shift, !modifiers.shift);
        }
        return;
    }
    let drag_stopped = response.drag_stopped_by(primary);
    if (response.dragged_by(primary) || drag_stopped)
        && matches!(ctx.canvas.paint.outline, Some(Outline::Freehand(_)))
        && let Some(Outline::Freehand(mut points)) = ctx.canvas.paint.outline.take()
    {
        let within_budget = ui.input(|input| {
            let first = input
                .events
                .iter()
                .rposition(|event| {
                    matches!(
                        event,
                        egui::Event::PointerButton {
                            button: PointerButton::Primary,
                            pressed: true,
                            ..
                        }
                    )
                })
                .map_or(0, |index| index + 1);
            for event in input.events.iter().skip(first) {
                let (point, released) = match event {
                    egui::Event::PointerMoved(point) => (*point, false),
                    egui::Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed: false,
                        ..
                    } => (*pos, true),
                    _ => continue,
                };
                if points.last().is_none_or(|last| last.distance(point) >= 1.0) {
                    if points.len() >= MAX_GESTURE_POINTS {
                        return false;
                    }
                    points.push(point);
                }
                if released {
                    break;
                }
            }
            true
        });
        if !within_budget {
            ctx.intents.push(Intent::Status(Msg::PaintComplexity));
        } else if drag_stopped {
            area(ctx, &current, points);
        } else {
            ctx.canvas.paint.outline = Some(Outline::Freehand(points));
        }
    }
    if drag_stopped && let Some(p) = cursor {
        match ctx.canvas.paint.outline.take() {
            Some(Outline::Rectangle(start)) => area(ctx, &current, rectangle(start, p)),
            other => ctx.canvas.paint.outline = other,
        }
    }
}

fn preview_strokes(theme: &nc_theme::Theme) -> [Stroke; 3] {
    // Keep both neutral edges visible around the themed core. Artwork can
    // have any luminance, so a single theme accent cannot guarantee contrast.
    [
        Stroke::new(6.0, egui::Color32::WHITE),
        Stroke::new(4.0, egui::Color32::BLACK),
        Stroke::new(2.0, c(theme.colors.accent)),
    ]
}

pub(crate) fn preview(ctx: &PanelCtx<'_>, painter: &egui::Painter, response: &egui::Response) {
    let state = &ctx.canvas.paint;
    response.clone().on_hover_cursor(egui::CursorIcon::Crosshair);
    let cursor = state.keyboard.or_else(|| response.hover_pos());
    if let Some(layer) = ctx.rows.active.and_then(|id| ctx.scene.layer(id)).filter(|layer| layer.visible)
        && let Some(drawing) = layer.drawing_at(ctx.transport.frame)
    {
        let center = response.rect.center();
        for [a, b] in layer.fills(drawing).iter().flat_map(|fill| fill.face.gap_bridges()) {
            let midpoint = ctx.canvas.to_screen(center, [a[0].midpoint(b[0]), a[1].midpoint(b[1])]);
            for ink in preview_strokes(ctx.theme) {
                painter.circle_stroke(midpoint, 5.0, ink);
            }
        }
    }
    for ink in preview_strokes(ctx.theme) {
        if let Some(p) = state.keyboard {
            painter.line_segment([p - vec2(6.0, 0.0), p + vec2(6.0, 0.0)], ink);
            painter.line_segment([p - vec2(0.0, 6.0), p + vec2(0.0, 6.0)], ink);
        }
        match &state.outline {
            Some(Outline::Freehand(points)) => {
                painter.add(Shape::line(points.clone(), ink));
            }
            Some(Outline::Rectangle(start) | Outline::TwoCorners(start)) => {
                if let Some(end) = cursor {
                    painter.add(Shape::closed_line(rectangle(*start, end), ink));
                }
            }
            Some(Outline::Polygon(points)) => {
                painter.add(Shape::line(points.clone(), ink));
                if let Some(p) = cursor
                    && let Some(last) = points.last()
                {
                    painter.line_segment([*last, p], ink);
                }
                if let Some(&start) = points.first() {
                    let close = state.can_finish() && cursor.is_some_and(|p| p.distance(start) <= ctx.theme.sizes.space_3);
                    painter.circle_stroke(start, if close { ctx.theme.sizes.space_3 } else { ctx.theme.sizes.space_2 }, ink);
                }
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nc_theme::{Rgb, Theme, ThemeKind};

    #[test]
    fn paint_indicator_has_an_edge_with_contrast_on_light_and_dark_artwork() {
        let rgb = |colour: egui::Color32| Rgb {
            r: colour.r(),
            g: colour.g(),
            b: colour.b(),
        };
        for kind in [ThemeKind::Dark, ThemeKind::Light] {
            let theme = Theme::new(kind);
            let [outer, inner, core] = preview_strokes(&theme);
            assert!(outer.width > inner.width && inner.width > core.width);
            let [a, b] = [outer, inner].map(|stroke| rgb(stroke.color));
            assert!(a.contrast(b) >= 3.);
            for background in [theme.colors.canvas_paper, theme.colors.canvas_outside]
                .into_iter()
                .chain((0..=255).map(|grey| Rgb { r: grey, g: grey, b: grey }))
            {
                assert!(a.contrast(background).max(b.contrast(background)) >= 3.);
            }
        }
    }
}
