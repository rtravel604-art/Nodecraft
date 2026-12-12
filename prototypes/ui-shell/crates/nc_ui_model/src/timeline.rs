//! Shared view state for the layers panel and the timeline.
//!
//! Both panels read the same layer order from the scene and the same
//! [`RowsView`] for active row, row height and vertical scroll, so they cannot
//! drift apart. Playback only moves the playhead; it never changes the scene.

use crate::scene::{LayerId, PrototypeScene};

/// Row state shared by the layers panel and the timeline.
#[derive(Clone, Debug, PartialEq)]
pub struct RowsView {
    pub active: Option<LayerId>,
    pub row_height: f32,
    pub scroll_y: f32,
}

impl RowsView {
    pub fn new(row_height: f32) -> Self {
        Self {
            active: None,
            row_height,
            scroll_y: 0.0,
        }
    }

    /// Keeps the active row valid after the scene changed (e.g. undo removed it).
    pub fn reconcile(&mut self, scene: &PrototypeScene, previous_index: Option<usize>) {
        let still_there = self.active.is_some_and(|id| scene.layer(id).is_some());
        if !still_there {
            let layers = scene.layers();
            let idx = previous_index.unwrap_or(0).min(layers.len().saturating_sub(1));
            self.active = layers.get(idx).map(|l| l.id);
        }
    }

    /// Scroll offset that brings the row at `index` fully into a viewport of `height`.
    pub fn scroll_to_show(&mut self, index: usize, viewport_height: f32) {
        let top = index as f32 * self.row_height;
        let bottom = top + self.row_height;
        if top < self.scroll_y {
            self.scroll_y = top;
        } else if bottom > self.scroll_y + viewport_height {
            self.scroll_y = (bottom - viewport_height).max(0.0);
        }
    }
}

/// A selected range of cells in one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellSelection {
    pub layer: LayerId,
    pub first: usize,
    pub last: usize,
}

/// Playhead, transport and zoom.
#[derive(Clone, Debug, PartialEq)]
pub struct Transport {
    /// Zero-based current frame (displayed as frame + 1).
    pub frame: usize,
    pub playing: bool,
    pub looping: bool,
    pub fps: u32,
    /// Column width in logical pixels.
    pub column_width: f32,
    pub scroll_x: f32,
    pub selection: Option<CellSelection>,
    accumulator: f64,
}

pub const FPS_MIN: u32 = 1;
pub const FPS_MAX: u32 = 120;
pub const COLUMN_MIN: f32 = 6.0;
pub const COLUMN_MAX: f32 = 48.0;

impl Default for Transport {
    fn default() -> Self {
        Self {
            frame: 0,
            playing: false,
            looping: true,
            fps: 24,
            column_width: 16.0,
            scroll_x: 0.0,
            selection: None,
            accumulator: 0.0,
        }
    }
}

impl Transport {
    pub fn set_fps(&mut self, fps: u32) {
        self.fps = fps.clamp(FPS_MIN, FPS_MAX);
    }

    pub fn set_column_width(&mut self, w: f32) {
        self.column_width = if w.is_finite() { w.clamp(COLUMN_MIN, COLUMN_MAX) } else { 16.0 };
    }

    pub fn go_to(&mut self, frame: usize, frame_count: usize) {
        self.frame = frame.min(frame_count.saturating_sub(1));
        self.accumulator = 0.0;
    }

    pub fn step(&mut self, delta: i64, frame_count: usize) {
        let last = frame_count.saturating_sub(1) as i64;
        let next = (self.frame as i64).saturating_add(delta).clamp(0, last.max(0));
        self.go_to(next as usize, frame_count);
    }

    pub fn toggle_play(&mut self) {
        self.playing = !self.playing;
        self.accumulator = 0.0;
    }

    /// Advances playback by `dt` seconds. Returns true if the frame changed.
    pub fn tick(&mut self, dt: f64, frame_count: usize) -> bool {
        if !self.playing || frame_count == 0 || !dt.is_finite() || dt <= 0.0 {
            return false;
        }
        // Bound catch-up after a stall so a long pause cannot spin.
        self.accumulator += dt.min(1.0);
        let period = 1.0 / f64::from(self.fps.max(FPS_MIN));
        let mut changed = false;
        while self.accumulator >= period {
            self.accumulator -= period;
            if self.frame + 1 >= frame_count {
                if self.looping {
                    self.frame = 0;
                } else {
                    self.playing = false;
                    self.accumulator = 0.0;
                    return changed;
                }
            } else {
                self.frame += 1;
            }
            changed = true;
        }
        changed
    }

    /// Selects a cell, extending within the same row when `extend` is set.
    pub fn select_cell(&mut self, layer: LayerId, frame: usize, extend: bool) {
        self.selection = match (self.selection, extend) {
            (Some(sel), true) if sel.layer == layer => {
                let anchor = sel.first;
                Some(CellSelection {
                    layer,
                    first: anchor.min(frame),
                    last: anchor.max(frame),
                })
            }
            _ => Some(CellSelection {
                layer,
                first: frame,
                last: frame,
            }),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::SceneCommand;

    #[test]
    fn one_second_of_playback_advances_fps_frames() {
        let mut t = Transport::default();
        t.set_fps(12);
        t.toggle_play();
        for _ in 0..60 {
            t.tick(1.0 / 60.0, 100);
        }
        // Floating-point accumulation may land one frame short of the boundary.
        assert!((11..=12).contains(&t.frame), "frame {}", t.frame);
    }

    #[test]
    fn playback_wraps_when_looping_and_stops_otherwise() {
        let mut t = Transport::default();
        t.set_fps(10);
        t.go_to(4, 5);
        t.toggle_play();
        t.tick(0.1, 5);
        assert_eq!(t.frame, 0);
        t.looping = false;
        t.go_to(4, 5);
        t.tick(0.1, 5);
        assert_eq!(t.frame, 4);
        assert!(!t.playing);
    }

    #[test]
    fn playback_does_not_modify_the_scene() {
        let mut scene = PrototypeScene::empty(10);
        assert!(
            scene
                .apply(SceneCommand::CreateVectorLayer {
                    name: "A".into(),
                    above: None
                })
                .is_ok()
        );
        let before = scene.layers().to_vec();
        let mut t = Transport::default();
        t.toggle_play();
        for _ in 0..50 {
            t.tick(0.05, scene.frame_count());
        }
        assert_eq!(scene.layers(), before.as_slice());
    }

    #[test]
    fn deleting_the_active_layer_selects_its_neighbour() {
        let mut scene = PrototypeScene::empty(10);
        let mut ids = Vec::new();
        for n in ["C", "B", "A"] {
            let out = scene.apply(SceneCommand::CreateVectorLayer {
                name: n.into(),
                above: None,
            });
            ids.push(out.ok().and_then(|o| o.created));
        }
        // Order is now A, B, C (front to back).
        let b = ids.get(1).copied().flatten();
        let mut rows = RowsView::new(28.0);
        rows.active = b;
        let idx = b.and_then(|id| scene.index_of(id));
        if let Some(id) = b {
            assert!(scene.apply(SceneCommand::DeleteLayer(id)).is_ok());
        }
        rows.reconcile(&scene, idx);
        let c = ids.first().copied().flatten();
        assert_eq!(rows.active, c, "the row below takes over");
    }

    #[test]
    fn scrolling_brings_a_row_into_view_both_ways() {
        let mut rows = RowsView::new(20.0);
        rows.scroll_to_show(10, 100.0);
        assert!(rows.scroll_y <= 200.0 && rows.scroll_y + 100.0 >= 220.0);
        rows.scroll_to_show(0, 100.0);
        assert_eq!(rows.scroll_y, 0.0);
    }

    #[test]
    fn shift_selection_extends_within_one_row_only() {
        let (a, b) = (LayerId(1), LayerId(2));
        let mut t = Transport::default();
        t.select_cell(a, 5, false);
        t.select_cell(a, 2, true);
        assert_eq!(
            t.selection,
            Some(CellSelection {
                layer: a,
                first: 2,
                last: 5
            })
        );
        t.select_cell(b, 7, true);
        assert_eq!(
            t.selection,
            Some(CellSelection {
                layer: b,
                first: 7,
                last: 7
            })
        );
    }
}
