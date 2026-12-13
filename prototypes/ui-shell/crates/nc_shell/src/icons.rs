//! Original icons drawn from code on an 18-unit grid, plus the icon button
//! component. No icon files are used.

use eframe::egui::{self, Color32, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, pos2};
use nc_theme::Theme;

use crate::style::c;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Select,
    Pencil,
    Eraser,
    Paint,
    PointEdit,
    New,
    Open,
    Save,
    Undo,
    Redo,
    Eye,
    EyeOff,
    Lock,
    Unlock,
    Add,
    Minus,
    Duplicate,
    Delete,
    Up,
    Down,
    First,
    Prev,
    Play,
    Pause,
    Next,
    Last,
    Loop,
    Sun,
    Moon,
}

/// Maps a point on the 18×18 design grid into `rect`.
struct Grid {
    rect: Rect,
}

impl Grid {
    fn p(&self, x: f32, y: f32) -> Pos2 {
        let s = self.rect.width().min(self.rect.height()) / 18.0;
        let o = self.rect.center() - Vec2::splat(9.0 * s);
        pos2(o.x + x * s, o.y + y * s)
    }
    fn s(&self) -> f32 {
        self.rect.width().min(self.rect.height()) / 18.0
    }
}

pub fn paint(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let g = Grid { rect };
    let w = 1.5 * g.s();
    let st = Stroke::new(w, color);
    let line = |pts: &[(f32, f32)]| {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| g.p(x, y)).collect();
        painter.add(Shape::line(v, st));
    };
    let closed = |pts: &[(f32, f32)]| {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| g.p(x, y)).collect();
        painter.add(Shape::closed_line(v, st));
    };
    let filled = |pts: &[(f32, f32)]| {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| g.p(x, y)).collect();
        painter.add(Shape::convex_polygon(v, color, Stroke::NONE));
    };
    let circle = |x: f32, y: f32, r: f32| {
        painter.circle_stroke(g.p(x, y), r * g.s(), st);
    };
    let dot = |x: f32, y: f32, r: f32| {
        painter.circle_filled(g.p(x, y), r * g.s(), color);
    };
    match icon {
        Icon::Select => {
            filled(&[
                (4.0, 2.5),
                (4.0, 13.5),
                (7.0, 10.8),
                (9.2, 15.0),
                (11.0, 14.1),
                (8.9, 10.0),
                (12.8, 9.6),
            ]);
            // Small dashed square at the tail: our own marker for "selection".
            for (x, y) in [(13.0, 13.0), (15.5, 13.0), (13.0, 15.5), (15.5, 15.5)] {
                dot(x, y, 0.8);
            }
        }
        Icon::Pencil => {
            closed(&[(3.0, 15.0), (4.0, 11.5), (12.5, 3.0), (15.0, 5.5), (6.5, 14.0)]);
            line(&[(11.0, 4.5), (13.5, 7.0)]);
            filled(&[(3.0, 15.0), (3.6, 12.9), (5.1, 14.4)]);
        }
        Icon::Eraser => {
            closed(&[(2.5, 11.5), (9.5, 4.5), (15.5, 10.5), (10.5, 15.5), (6.5, 15.5)]);
            line(&[(6.0, 8.0), (12.0, 14.0)]);
            line(&[(10.5, 15.5), (16.0, 15.5)]);
        }
        Icon::Paint => {
            // Open container with a drop falling in.
            line(&[(3.5, 9.0), (5.0, 16.0), (13.0, 16.0), (14.5, 9.0)]);
            line(&[(3.0, 9.0), (15.0, 9.0)]);
            filled(&[(9.0, 1.8), (10.8, 5.0), (9.0, 6.8), (7.2, 5.0)]);
        }
        Icon::PointEdit => {
            // Curve with two square points and one handle.
            let pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let t = i as f32 / 16.0;
                    let x = 3.0 + 12.0 * t;
                    let y = 13.0 - 9.0 * (t * std::f32::consts::PI).sin();
                    g.p(x, y)
                })
                .collect();
            painter.add(Shape::line(pts, st));
            line(&[(9.0, 4.0), (14.5, 2.5)]);
            for (x, y) in [(3.0, 13.0), (15.0, 13.0)] {
                painter.rect_filled(Rect::from_center_size(g.p(x, y), Vec2::splat(3.2 * g.s())), 0.0, color);
            }
            dot(14.5, 2.5, 1.2);
        }
        Icon::New => {
            closed(&[(4.0, 2.5), (11.0, 2.5), (14.0, 5.5), (14.0, 15.5), (4.0, 15.5)]);
            line(&[(11.0, 2.5), (11.0, 5.5), (14.0, 5.5)]);
            line(&[(9.0, 8.0), (9.0, 13.0)]);
            line(&[(6.5, 10.5), (11.5, 10.5)]);
        }
        Icon::Open => {
            closed(&[(2.5, 4.0), (7.0, 4.0), (8.5, 5.5), (15.5, 5.5), (15.5, 14.5), (2.5, 14.5)]);
            line(&[(2.5, 8.0), (15.5, 8.0)]);
        }
        Icon::Save => {
            closed(&[(3.0, 3.0), (13.0, 3.0), (15.0, 5.0), (15.0, 15.0), (3.0, 15.0)]);
            closed(&[(6.0, 3.0), (12.0, 3.0), (12.0, 7.0), (6.0, 7.0)]);
            closed(&[(5.5, 10.0), (12.5, 10.0), (12.5, 15.0), (5.5, 15.0)]);
        }
        Icon::Undo => {
            line(&[(4.0, 7.0), (11.0, 7.0), (14.0, 9.5), (14.0, 12.0), (11.0, 14.5), (7.0, 14.5)]);
            line(&[(7.0, 4.0), (4.0, 7.0), (7.0, 10.0)]);
        }
        Icon::Redo => {
            line(&[(14.0, 7.0), (7.0, 7.0), (4.0, 9.5), (4.0, 12.0), (7.0, 14.5), (11.0, 14.5)]);
            line(&[(11.0, 4.0), (14.0, 7.0), (11.0, 10.0)]);
        }
        Icon::Eye | Icon::EyeOff => {
            line(&[
                (2.0, 9.0),
                (5.0, 5.5),
                (9.0, 4.5),
                (13.0, 5.5),
                (16.0, 9.0),
                (13.0, 12.5),
                (9.0, 13.5),
                (5.0, 12.5),
                (2.0, 9.0),
            ]);
            circle(9.0, 9.0, 2.2);
            if icon == Icon::EyeOff {
                line(&[(3.0, 15.0), (15.0, 3.0)]);
            }
        }
        Icon::Lock | Icon::Unlock => {
            closed(&[(4.0, 8.5), (14.0, 8.5), (14.0, 15.5), (4.0, 15.5)]);
            if icon == Icon::Lock {
                line(&[(6.0, 8.5), (6.0, 5.5), (7.5, 3.5), (10.5, 3.5), (12.0, 5.5), (12.0, 8.5)]);
            } else {
                line(&[(6.0, 8.5), (6.0, 5.5), (7.5, 3.5), (10.5, 3.5), (12.0, 5.0)]);
            }
            dot(9.0, 12.0, 1.1);
        }
        Icon::Add => {
            line(&[(9.0, 3.5), (9.0, 14.5)]);
            line(&[(3.5, 9.0), (14.5, 9.0)]);
        }
        Icon::Minus => line(&[(3.5, 9.0), (14.5, 9.0)]),
        Icon::Duplicate => {
            closed(&[(3.0, 6.0), (11.0, 6.0), (11.0, 15.0), (3.0, 15.0)]);
            line(&[(6.0, 6.0), (6.0, 3.0), (15.0, 3.0), (15.0, 12.0), (11.0, 12.0)]);
        }
        Icon::Delete => {
            line(&[(3.0, 5.0), (15.0, 5.0)]);
            line(&[(7.0, 5.0), (7.5, 3.0), (10.5, 3.0), (11.0, 5.0)]);
            closed(&[(4.5, 5.0), (13.5, 5.0), (12.5, 15.5), (5.5, 15.5)]);
        }
        Icon::Up => line(&[(4.0, 11.5), (9.0, 6.5), (14.0, 11.5)]),
        Icon::Down => line(&[(4.0, 6.5), (9.0, 11.5), (14.0, 6.5)]),
        Icon::Play => filled(&[(5.5, 3.5), (14.5, 9.0), (5.5, 14.5)]),
        Icon::Pause => {
            painter.rect_filled(Rect::from_min_max(g.p(5.0, 4.0), g.p(8.0, 14.0)), 0.0, color);
            painter.rect_filled(Rect::from_min_max(g.p(10.0, 4.0), g.p(13.0, 14.0)), 0.0, color);
        }
        Icon::Prev => {
            filled(&[(13.0, 4.0), (13.0, 14.0), (6.0, 9.0)]);
            line(&[(5.0, 4.0), (5.0, 14.0)]);
        }
        Icon::Next => {
            filled(&[(5.0, 4.0), (5.0, 14.0), (12.0, 9.0)]);
            line(&[(13.0, 4.0), (13.0, 14.0)]);
        }
        Icon::First => {
            line(&[(4.0, 4.0), (4.0, 14.0)]);
            filled(&[(10.0, 4.0), (10.0, 14.0), (5.0, 9.0)]);
            filled(&[(15.0, 4.0), (15.0, 14.0), (10.0, 9.0)]);
        }
        Icon::Last => {
            line(&[(14.0, 4.0), (14.0, 14.0)]);
            filled(&[(3.0, 4.0), (3.0, 14.0), (8.0, 9.0)]);
            filled(&[(8.0, 4.0), (8.0, 14.0), (13.0, 9.0)]);
        }
        Icon::Loop => {
            line(&[(4.0, 10.0), (4.0, 6.0), (13.0, 6.0)]);
            line(&[(11.0, 4.0), (13.5, 6.0), (11.0, 8.0)]);
            line(&[(14.0, 8.0), (14.0, 12.0), (5.0, 12.0)]);
            line(&[(7.0, 10.0), (4.5, 12.0), (7.0, 14.0)]);
        }
        Icon::Sun => {
            circle(9.0, 9.0, 3.0);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let (s, co) = a.sin_cos();
                line(&[(9.0 + 5.0 * co, 9.0 + 5.0 * s), (9.0 + 7.0 * co, 9.0 + 7.0 * s)]);
            }
        }
        Icon::Moon => {
            // Crescent outline: outer arc on the left, inner arc closing it.
            let mut pts: Vec<Pos2> = (0..=24)
                .map(|i| {
                    let a = (50.0 + 260.0 * i as f32 / 24.0).to_radians();
                    g.p(9.0 + 6.0 * a.cos(), 9.0 + 6.0 * a.sin())
                })
                .collect();
            pts.extend((0..=16).map(|i| {
                let a = (274.5 - 189.0 * i as f32 / 16.0).to_radians();
                g.p(12.5 + 4.62 * a.cos(), 9.0 + 4.62 * a.sin())
            }));
            painter.add(Shape::closed_line(pts, st));
        }
    }
}

/// Visual state of an icon button.
#[derive(Clone, Copy, Debug, Default)]
pub struct ButtonState {
    /// `Some` makes it a toggle button with that pressed state.
    pub toggled: Option<bool>,
    pub enabled: bool,
}

/// An icon-only button. Its accessible name is the visible tooltip label,
/// and toggle buttons expose their pressed state.
pub fn icon_button(ui: &mut Ui, theme: &Theme, icon: Icon, label: &str, tooltip: &str, size: f32, state: ButtonState) -> Response {
    let sense = if state.enabled { Sense::click() } else { Sense::hover() };
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::splat(size), sense);
    let col = &theme.colors;
    let on = state.toggled.unwrap_or(false);
    if ui.is_rect_visible(rect) {
        let bg = if on {
            Some(c(col.bg_selected))
        } else if resp.is_pointer_button_down_on() {
            Some(c(col.bg_pressed))
        } else if resp.hovered() && state.enabled {
            Some(c(col.bg_hover))
        } else {
            None
        };
        if let Some(bg) = bg {
            ui.painter().rect_filled(rect, theme.sizes.radius_sm, bg);
        }
        if on {
            // Shape cue in addition to colour: an accent bar on the leading edge.
            let bar = Rect::from_min_size(rect.min + egui::vec2(0.0, 4.0), egui::vec2(3.0, rect.height() - 8.0));
            ui.painter().rect_filled(bar, 1.0, c(col.accent));
        }
        let fg = if state.enabled { c(col.text) } else { c(col.text_disabled) };
        let inner = Rect::from_center_size(rect.center(), Vec2::splat(theme.sizes.icon));
        paint(ui.painter(), inner, icon, fg);
    }
    // A toggle button is a button with a pressed (toggled) state.
    let role = egui::Role::Button;
    let label_owned = label.to_owned();
    let enabled = state.enabled;
    match state.toggled {
        Some(pressed) => resp.widget_info(|| egui::WidgetInfo::selected(role, enabled, pressed, &label_owned)),
        None => resp.widget_info(|| egui::WidgetInfo::labeled(role, enabled, &label_owned)),
    }
    // Keyboard users get the same tooltip when focus arrives by Tab or arrows.
    let keyboard_focus = resp.focused_via().is_some_and(|via| via != egui::FocusDirection::None);
    if keyboard_focus && !resp.hovered() {
        resp.show_tooltip_text(tooltip);
    }
    resp = resp.on_hover_text(tooltip);
    resp
}
