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
    /// Largest scroll range any panel reported in the current frame.
    frame_range: Option<f32>,
}

impl RowsView {
    pub fn new(row_height: f32) -> Self {
        Self {
            active: None,
            row_height,
            scroll_y: 0.0,
            frame_range: None,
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

    /// Records the scroll range (largest valid offset) of one panel showing
    /// the rows this frame.
    pub fn note_scroll_range(&mut self, max_offset: f32) {
        let max = if max_offset.is_finite() { max_offset.max(0.0) } else { 0.0 };
        self.frame_range = Some(self.frame_range.map_or(max, |m| m.max(max)));
    }

    /// Reconciles one panel's scroll area with the shared offset.
    ///
    /// Each panel shows the shared offset clamped to its own range. Only a
    /// change the panel made itself (wheel, drag or scroll bar) is written
    /// back, so a taller panel with a smaller range cannot pull a shorter one
    /// away from its last rows. Returns true if the shared offset changed.
    pub fn sync_panel_scroll(&mut self, observed: f32, max_offset: f32) -> bool {
        self.note_scroll_range(max_offset);
        let max = if max_offset.is_finite() { max_offset.max(0.0) } else { 0.0 };
        if !observed.is_finite() {
            return false;
        }
        let shown = self.scroll_y.clamp(0.0, max);
        if (observed - shown).abs() > 0.5 {
            self.scroll_y = observed.clamp(0.0, max);
            true
        } else {
            false
        }
    }

    /// Ends a frame: keeps the shared offset within the largest range any
    /// panel showed, so it does not stay past the end after rows are removed.
    pub fn end_frame(&mut self) {
        if !self.scroll_y.is_finite() {
            self.scroll_y = 0.0;
        }
        if let Some(max) = self.frame_range.take() {
            self.scroll_y = self.scroll_y.clamp(0.0, max);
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
    /// The cell where the selection started; extensions grow from here.
    pub anchor: usize,
    /// The cell most recently moved to (the moving end of the range).
    pub cursor: usize,
    pub first: usize,
    pub last: usize,
}

impl CellSelection {
    fn new(layer: LayerId, anchor: usize, cursor: usize) -> Self {
        Self {
            layer,
            anchor,
            cursor,
            first: anchor.min(cursor),
            last: anchor.max(cursor),
        }
    }
}

/// Keyboard movement within the timeline grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellMove {
    Left,
    Right,
    Up,
    Down,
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

    /// Drops a cell selection when its layer no longer exists.
    pub fn reconcile_selection(&mut self, scene: &PrototypeScene) {
        if self.selection.is_some_and(|selection| scene.layer(selection.layer).is_none()) {
            self.selection = None;
        }
    }

    /// Selects a cell. With `extend`, the range grows or shrinks from the
    /// original anchor within the same row.
    pub fn select_cell(&mut self, layer: LayerId, frame: usize, extend: bool) {
        self.selection = Some(match self.selection {
            Some(sel) if extend && sel.layer == layer => CellSelection::new(layer, sel.anchor, frame),
            _ => CellSelection::new(layer, frame, frame),
        });
    }

    /// Moves the selection with the keyboard. `rows` is the layer order shown
    /// in the timeline. Left/Right move along frames (extending with `extend`);
    /// Up/Down move to the neighbouring layer and collapse to one cell.
    /// The playhead follows the moved cell. Returns the selected layer.
    pub fn move_selection(
        &mut self,
        rows: &[LayerId],
        active: Option<LayerId>,
        mv: CellMove,
        extend: bool,
        frame_count: usize,
    ) -> Option<LayerId> {
        let last_frame = frame_count.checked_sub(1)?;
        let (layer, cursor) = match self.selection {
            Some(sel) if rows.contains(&sel.layer) => (sel.layer, sel.cursor),
            _ => (active.or_else(|| rows.first().copied())?, self.frame),
        };
        let row = rows.iter().position(|id| *id == layer)?;
        let cursor = cursor.min(last_frame);
        let (layer, frame, extend) = match mv {
            CellMove::Left => (layer, cursor.saturating_sub(1), extend),
            CellMove::Right => (layer, cursor.saturating_add(1).min(last_frame), extend),
            CellMove::Up => (rows.get(row.checked_sub(1)?).copied()?, cursor, false),
            CellMove::Down => (rows.get(row + 1).copied()?, cursor, false),
        };
        self.select_cell(layer, frame, extend);
        self.go_to(frame, frame_count);
        Some(layer)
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
    fn shared_scroll_follows_user_changes_but_not_panel_clamping() {
        // A short panel (range 300) and a tall one (range 100) share rows.
        let mut rows = RowsView::new(20.0);
        rows.scroll_y = 300.0;
        assert!(!rows.sync_panel_scroll(300.0, 300.0));
        assert!(!rows.sync_panel_scroll(100.0, 100.0), "clamping alone is not a user scroll");
        rows.end_frame();
        assert_eq!(rows.scroll_y, 300.0);
        // The user scrolls the tall panel up: both follow.
        assert!(rows.sync_panel_scroll(40.0, 100.0));
        assert_eq!(rows.scroll_y, 40.0);
        // Rows were removed: the offset is pulled back into the new range.
        rows.scroll_y = 900.0;
        rows.note_scroll_range(120.0);
        rows.end_frame();
        assert_eq!(rows.scroll_y, 120.0);
    }

    #[test]
    fn deleting_the_selected_layer_clears_the_cell_range() {
        use crate::scene::SceneCommand;

        let mut scene = PrototypeScene::empty(12);
        let create = |name: &str| SceneCommand::CreateVectorLayer {
            name: name.to_owned(),
            above: None,
        };
        assert!(scene.apply(create("Background")).is_ok());
        let Some(layer) = scene.apply(create("Foreground")).ok().and_then(|outcome| outcome.created) else {
            panic!("missing foreground layer");
        };
        let mut transport = Transport::default();
        transport.select_cell(layer, 5, false);

        assert!(scene.apply(SceneCommand::DeleteLayer(layer)).is_ok());
        transport.reconcile_selection(&scene);
        assert_eq!(transport.selection, None);
    }

    #[test]
    fn keyboard_navigation_clamps_a_selection_outside_the_frame_range() {
        let layer = LayerId(1);
        let mut transport = Transport::default();
        transport.select_cell(layer, usize::MAX, false);
        assert_eq!(transport.move_selection(&[layer], None, CellMove::Right, false, 5), Some(layer));
        assert_eq!(transport.selection.map(|selection| selection.cursor), Some(4));
        assert_eq!(transport.frame, 4);
    }

    #[test]
    fn repeated_extension_keeps_the_original_anchor() {
        let a = LayerId(1);
        let mut t = Transport::default();
        t.select_cell(a, 5, false);
        t.select_cell(a, 2, true);
        t.select_cell(a, 7, true);
        assert_eq!(t.selection.map(|s| (s.first, s.last)), Some((5, 7)));
        t.select_cell(a, 4, true);
        assert_eq!(t.selection.map(|s| (s.first, s.last)), Some((4, 5)));
    }

    #[test]
    fn keyboard_moves_and_extends_selection_within_bounds() {
        let rows = [LayerId(1), LayerId(2)];
        let mut t = Transport::default();
        // With no selection, the active layer and playhead frame are the start.
        t.go_to(3, 10);
        assert_eq!(
            t.move_selection(&rows, Some(LayerId(1)), CellMove::Right, false, 10),
            Some(LayerId(1))
        );
        assert_eq!(t.selection.map(|s| (s.first, s.last)), Some((4, 4)));
        t.move_selection(&rows, None, CellMove::Right, true, 10);
        t.move_selection(&rows, None, CellMove::Right, true, 10);
        assert_eq!(t.selection.map(|s| (s.first, s.last)), Some((4, 6)));
        assert_eq!(t.frame, 6, "playhead follows the moved cell");
        assert_eq!(t.move_selection(&rows, None, CellMove::Down, true, 10), Some(LayerId(2)));
        assert_eq!(t.selection.map(|s| (s.layer, s.first, s.last)), Some((LayerId(2), 6, 6)));
        // Edges: no wrap, no movement past the last row or frame.
        assert_eq!(t.move_selection(&rows, None, CellMove::Down, false, 10), None);
        for _ in 0..20 {
            t.move_selection(&rows, None, CellMove::Right, false, 10);
        }
        assert_eq!(t.selection.map(|s| s.cursor), Some(9));
        assert_eq!(t.move_selection(&rows, None, CellMove::Left, false, 0), None);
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
                anchor: 5,
                cursor: 2,
                first: 2,
                last: 5
            })
        );
        t.select_cell(b, 7, true);
        assert_eq!(
            t.selection,
            Some(CellSelection {
                layer: b,
                anchor: 7,
                cursor: 7,
                first: 7,
                last: 7
            })
        );
    }
}
