//! Prototype stand-in for the engine's scene and command registry.
//!
//! PROTOTYPE ONLY. This module exists so the UI can be exercised before the
//! engine (R-005/R-006) exists. It shows the intended contract: the UI sends
//! commands, the scene validates and applies them, every applied command is
//! undoable, and the UI renders from the resulting state. It is not the
//! production document model and is never saved.

use crate::selection::{Pose, Selection, Target};
use std::collections::{BTreeMap, BTreeSet};

/// Stable layer identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LayerId(pub u64);

/// Identifier of a drawing within a layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DrawingId(pub u32);

/// A polyline stroke in scene coordinates (origin at the camera centre).
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub points: Vec<[f32; 2]>,
    pub width: f32,
    pub rgba: [u8; 4],
}

/// Scene-wide identity, assigned once and never reused after a history branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct StrokeId(u64);

#[derive(Clone, Debug, PartialEq)]
pub struct StoredStroke {
    pub id: StrokeId,
    pub stroke: Stroke,
}

impl std::ops::Deref for StoredStroke {
    type Target = Stroke;

    fn deref(&self) -> &Stroke {
        &self.stroke
    }
}

/// One vector layer.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub id: LayerId,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    /// Drawing exposed at each frame (index 0 = frame 1); `None` = empty.
    pub exposures: Vec<Option<DrawingId>>,
    pub drawings: BTreeMap<DrawingId, Vec<StoredStroke>>,
}

impl Layer {
    /// Drawing exposed at a zero-based frame index.
    pub fn drawing_at(&self, frame: usize) -> Option<DrawingId> {
        self.exposures.get(frame).copied().flatten()
    }

    /// Whether `frame` starts a new exposure (differs from the previous frame).
    pub fn exposure_starts_at(&self, frame: usize) -> bool {
        match self.drawing_at(frame) {
            None => false,
            Some(d) => frame == 0 || self.drawing_at(frame - 1) != Some(d),
        }
    }

    fn next_drawing_id(&self) -> DrawingId {
        DrawingId(self.drawings.keys().map(|d| d.0).max().unwrap_or(0) + 1)
    }
}

/// Commands the UI may send. Names mirror planned engine command IDs.
#[derive(Clone, Debug, PartialEq)]
pub enum SceneCommand {
    /// transform_selection, using the current selection's local coordinates.
    TransformSelection {
        frame: usize,
        targets: BTreeSet<Target>,
        reference: u64,
        pose: Pose,
    },
    /// `layer.create_vector`: insert above `above` (or at the top).
    CreateVectorLayer { name: String, above: Option<LayerId> },
    /// `layer.delete`
    DeleteLayer(LayerId),
    /// `layer.rename`
    RenameLayer(LayerId, String),
    /// `layer.duplicate`
    DuplicateLayer { id: LayerId, copy_name: String },
    /// `layer.move`: negative moves towards the top (front).
    MoveLayer(LayerId, i32),
    /// `layer.set_visible`
    SetVisible(LayerId, bool),
    /// `layer.set_locked`
    SetLocked(LayerId, bool),
    /// `drawing.add_stroke`: creates a drawing if the frame is empty.
    AddStroke { layer: LayerId, frame: usize, stroke: Stroke },
    /// `drawing.remove_strokes`: remove whole strokes by ID from the exposed drawing.
    RemoveStrokes {
        layer: LayerId,
        frame: usize,
        ids: BTreeSet<StrokeId>,
    },
}

/// Why a command was rejected. The scene is unchanged when this is returned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SceneError {
    UnknownLayer,
    LastLayer,
    EmptyName,
    LayerLocked,
    FrameOutOfRange,
    InvalidStroke,
    NothingToChange,
}

/// What an applied command produced, for the UI to follow up on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Outcome {
    pub created: Option<LayerId>,
}

#[derive(Clone, Debug, PartialEq)]
struct Snapshot {
    selection: Option<Selection>,
    layers: Vec<Layer>,
    next_layer: u64,
}

/// The prototype scene with linear undo/redo.
#[derive(Clone, Debug)]
pub struct PrototypeScene {
    selection: Option<Selection>,
    layers: Vec<Layer>,
    next_layer: u64,
    next_stroke: u64,
    selection_revision: u64,
    frame_count: usize,
    pub camera_size: [u32; 2],
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
}

const HISTORY_LIMIT: usize = 200;

impl PrototypeScene {
    pub fn empty(frame_count: usize) -> Self {
        Self {
            selection: None,
            layers: Vec::new(),
            next_layer: 1,
            next_stroke: 1,
            selection_revision: 0,
            frame_count: frame_count.max(1),
            camera_size: [1920, 1080],
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    /// Layers from front (index 0) to back.
    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    pub fn layer(&self, id: LayerId) -> Option<&Layer> {
        self.layers.iter().find(|l| l.id == id)
    }

    pub fn index_of(&self, id: LayerId) -> Option<usize> {
        self.layers.iter().position(|l| l.id == id)
    }

    pub fn frame_count(&self) -> usize {
        self.frame_count
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            selection: self.selection.clone(),
            layers: self.layers.clone(),
            next_layer: self.next_layer,
        }
    }

    fn restore(&mut self, s: Snapshot) {
        self.selection = s.selection;
        self.layers = s.layers;
        self.next_layer = s.next_layer;
    }

    /// Validates and applies a command, recording it for undo.
    pub fn apply(&mut self, cmd: SceneCommand) -> Result<Outcome, SceneError> {
        let before = self.snapshot();
        let transform = matches!(cmd, SceneCommand::TransformSelection { .. });
        match self.apply_inner(cmd) {
            Ok(out) => {
                if !transform {
                    self.retain_selection();
                }
                self.undo.push(before);
                if self.undo.len() > HISTORY_LIMIT {
                    self.undo.remove(0);
                }
                self.redo.clear();
                Ok(out)
            }
            Err(e) => {
                // Commands validate before mutating, but restore defensively
                // so a rejected command can never leave partial changes.
                self.restore(before);
                Err(e)
            }
        }
    }

    pub fn undo(&mut self) -> bool {
        match self.undo.pop() {
            Some(s) => {
                let now = self.snapshot();
                self.redo.push(now);
                self.restore_history(s);
                true
            }
            None => false,
        }
    }

    pub fn redo(&mut self) -> bool {
        match self.redo.pop() {
            Some(s) => {
                let now = self.snapshot();
                self.undo.push(now);
                self.restore_history(s);
                true
            }
            None => false,
        }
    }

    fn layer_mut(&mut self, id: LayerId) -> Result<&mut Layer, SceneError> {
        self.layers.iter_mut().find(|l| l.id == id).ok_or(SceneError::UnknownLayer)
    }

    fn new_layer(&mut self, name: String) -> Layer {
        let id = LayerId(self.next_layer);
        self.next_layer += 1;
        Layer {
            id,
            name,
            visible: true,
            locked: false,
            exposures: vec![None; self.frame_count],
            drawings: BTreeMap::new(),
        }
    }

    pub fn selection(&self) -> Option<&Selection> {
        self.selection.as_ref()
    }

    /// Membership changes are view operations and never consume an undo slot.
    pub fn select(&mut self, frame: usize, keys: BTreeSet<Target>) {
        self.selection_revision = self.selection_revision.wrapping_add(1);
        self.selection = Selection::from_targets(self, frame, keys);
    }

    pub fn selection_revision(&self) -> u64 {
        self.selection_revision
    }

    pub fn transform_selection(&self, pose: Pose) -> Option<SceneCommand> {
        let selection = self.selection()?;
        Some(SceneCommand::TransformSelection {
            frame: selection.frame,
            targets: selection.targets().collect(),
            reference: self.selection_revision,
            pose,
        })
    }

    fn retain_selection(&mut self) {
        if let Some(selection) = self.selection() {
            let frame = selection.frame;
            let keys: BTreeSet<_> = selection
                .targets()
                .filter(|key| self.eligible_stroke(frame, *key).is_some())
                .collect();
            if !selection.targets().eq(keys.iter().copied()) {
                self.select(frame, keys);
            }
        }
    }

    fn restore_history(&mut self, snapshot: Snapshot) {
        let current = self.selection.take();
        let old_points: BTreeMap<_, _> = current
            .iter()
            .flat_map(|s| {
                s.targets()
                    .filter_map(|key| Some((key, self.eligible_stroke(s.frame, key)?.points.clone())))
            })
            .collect();
        self.restore(snapshot);
        let historical = self.selection.take();
        self.selection_revision = self.selection_revision.wrapping_add(1);
        let Some(current) = current else { return };
        let frame = current.frame;
        let keys: BTreeSet<_> = current
            .targets()
            .filter(|key| self.eligible_stroke(frame, *key).is_some())
            .collect();
        // A saved pose is valid only in the reference in which it was created.
        self.selection = historical
            .filter(|s| s.frame == frame && s.reference == current.reference && s.targets().eq(keys.iter().copied()))
            .or_else(|| {
                (current.targets().eq(keys.iter().copied())
                    && keys.iter().all(|key| {
                        self.eligible_stroke(frame, *key)
                            .is_some_and(|s| old_points.get(key) == Some(&s.points))
                    }))
                .then_some(current)
            })
            .or_else(|| Selection::from_targets(self, frame, keys));
    }

    pub(crate) fn eligible_stroke(&self, frame: usize, Target(layer, drawing, id): Target) -> Option<&StoredStroke> {
        let layer = self.layer(layer)?;
        if !layer.visible || layer.locked || layer.drawing_at(frame) != Some(drawing) {
            return None;
        }
        layer.drawings.get(&drawing)?.iter().find(|s| s.id == id && s.rgba[3] != 0)
    }

    fn store_stroke(&mut self, stroke: Stroke) -> Result<StoredStroke, SceneError> {
        let id = StrokeId(self.next_stroke);
        self.next_stroke = self.next_stroke.checked_add(1).ok_or(SceneError::InvalidStroke)?;
        Ok(StoredStroke { id, stroke })
    }

    fn transform(&mut self, frame: usize, targets: BTreeSet<Target>, reference: u64, pose: Pose) -> Result<Outcome, SceneError> {
        let selection = self
            .selection
            .as_ref()
            .filter(|s| s.frame == frame && reference == self.selection_revision && s.targets().eq(targets.iter().copied()))
            .ok_or(SceneError::NothingToChange)?;
        if !pose.valid() {
            return Err(SceneError::InvalidStroke);
        }
        if selection.pose == pose {
            return Err(SceneError::NothingToChange);
        }
        let mut edits = Vec::with_capacity(targets.len());
        for target in targets {
            let stroke = self.eligible_stroke(frame, target).ok_or(SceneError::NothingToChange)?;
            let points: Vec<_> = selection.preview(target, pose).ok_or(SceneError::NothingToChange)?.collect();
            if points.len() != stroke.points.len() || points.iter().flatten().any(|x| !x.is_finite()) {
                return Err(SceneError::InvalidStroke);
            }
            edits.push((target, points));
        }
        for (Target(layer, drawing, id), points) in edits {
            let stroke = self
                .layer_mut(layer)?
                .drawings
                .get_mut(&drawing)
                .and_then(|v| v.iter_mut().find(|s| s.id == id))
                .ok_or(SceneError::NothingToChange)?;
            stroke.stroke.points = points;
        }
        if let Some(s) = &mut self.selection {
            s.pose = pose;
        }
        self.selection_revision = self.selection_revision.wrapping_add(1);
        Ok(Outcome::default())
    }

    fn apply_inner(&mut self, cmd: SceneCommand) -> Result<Outcome, SceneError> {
        match cmd {
            SceneCommand::TransformSelection {
                frame,
                targets,
                reference,
                pose,
            } => self.transform(frame, targets, reference, pose),
            SceneCommand::CreateVectorLayer { name, above } => {
                let name = valid_name(&name)?;
                let at = match above {
                    Some(id) => self.index_of(id).ok_or(SceneError::UnknownLayer)?,
                    None => 0,
                };
                let layer = self.new_layer(name);
                let id = layer.id;
                self.layers.insert(at, layer);
                Ok(Outcome { created: Some(id) })
            }
            SceneCommand::DeleteLayer(id) => {
                let at = self.index_of(id).ok_or(SceneError::UnknownLayer)?;
                if self.layers.len() <= 1 {
                    return Err(SceneError::LastLayer);
                }
                self.layers.remove(at);
                Ok(Outcome::default())
            }
            SceneCommand::RenameLayer(id, name) => {
                let name = valid_name(&name)?;
                let layer = self.layer_mut(id)?;
                if layer.name == name {
                    return Err(SceneError::NothingToChange);
                }
                layer.name = name;
                Ok(Outcome::default())
            }
            SceneCommand::DuplicateLayer { id, copy_name } => {
                let copy_name = valid_name(&copy_name)?;
                let at = self.index_of(id).ok_or(SceneError::UnknownLayer)?;
                let source = self.layers.get(at).cloned().ok_or(SceneError::UnknownLayer)?;
                let mut copy = self.new_layer(copy_name);
                copy.visible = source.visible;
                copy.locked = source.locked;
                copy.exposures = source.exposures;
                copy.drawings = source.drawings;
                for stroke in copy.drawings.values_mut().flatten() {
                    *stroke = self.store_stroke(stroke.stroke.clone())?;
                }
                let new_id = copy.id;
                self.layers.insert(at, copy);
                Ok(Outcome { created: Some(new_id) })
            }
            SceneCommand::MoveLayer(id, delta) => {
                let at = self.index_of(id).ok_or(SceneError::UnknownLayer)?;
                let last = self.layers.len().saturating_sub(1);
                let target = if delta < 0 {
                    at.saturating_sub(delta.unsigned_abs() as usize)
                } else {
                    at.saturating_add(delta as usize).min(last)
                };
                if target == at {
                    return Err(SceneError::NothingToChange);
                }
                let layer = self.layers.remove(at);
                self.layers.insert(target, layer);
                Ok(Outcome::default())
            }
            SceneCommand::SetVisible(id, v) => {
                let layer = self.layer_mut(id)?;
                if layer.visible == v {
                    return Err(SceneError::NothingToChange);
                }
                layer.visible = v;
                Ok(Outcome::default())
            }
            SceneCommand::SetLocked(id, v) => {
                let layer = self.layer_mut(id)?;
                if layer.locked == v {
                    return Err(SceneError::NothingToChange);
                }
                layer.locked = v;
                Ok(Outcome::default())
            }
            SceneCommand::AddStroke { layer, frame, stroke } => {
                let frame_count = self.frame_count;
                let l = self.layer(layer).ok_or(SceneError::UnknownLayer)?;
                if l.locked {
                    return Err(SceneError::LayerLocked);
                }
                if frame >= frame_count {
                    return Err(SceneError::FrameOutOfRange);
                }
                if stroke.points.is_empty() {
                    return Err(SceneError::NothingToChange);
                }
                if !stroke.width.is_finite()
                    || stroke.width <= 0.0
                    || stroke.points.iter().flatten().any(|coordinate| !coordinate.is_finite())
                {
                    return Err(SceneError::InvalidStroke);
                }
                let stroke = self.store_stroke(stroke)?;
                let l = self.layer_mut(layer)?;
                let drawing = match l.drawing_at(frame) {
                    Some(d) => d,
                    None => {
                        let d = l.next_drawing_id();
                        if let Some(cell) = l.exposures.get_mut(frame) {
                            *cell = Some(d);
                        }
                        d
                    }
                };
                l.drawings.entry(drawing).or_default().push(stroke);
                Ok(Outcome::default())
            }
            SceneCommand::RemoveStrokes { layer, frame, ids } => {
                let frame_count = self.frame_count;
                let l = self.layer_mut(layer)?;
                if l.locked {
                    return Err(SceneError::LayerLocked);
                }
                if frame >= frame_count {
                    return Err(SceneError::FrameOutOfRange);
                }
                if !l.visible {
                    return Err(SceneError::NothingToChange);
                }
                let drawing = l.drawing_at(frame).ok_or(SceneError::NothingToChange)?;
                let strokes = l.drawings.get_mut(&drawing).ok_or(SceneError::NothingToChange)?;
                if ids.is_empty() || strokes.iter().filter(|s| ids.contains(&s.id)).count() != ids.len() {
                    return Err(SceneError::NothingToChange);
                }
                strokes.retain(|s| !ids.contains(&s.id));
                Ok(Outcome::default())
            }
        }
    }

    /// Clears undo history (used after loading demonstration data).
    pub fn clear_history(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    /// Sets exposures directly. Only for building demonstration data.
    pub fn demo_expose(&mut self, layer: LayerId, frames: std::ops::Range<usize>, drawing: DrawingId, strokes: Vec<Stroke>) {
        let Ok(strokes) = strokes.into_iter().map(|s| self.store_stroke(s)).collect::<Result<Vec<_>, _>>() else {
            return;
        };
        if let Ok(l) = self.layer_mut(layer) {
            for f in frames {
                if let Some(cell) = l.exposures.get_mut(f) {
                    *cell = Some(drawing);
                }
            }
            l.drawings.insert(drawing, strokes);
        }
        self.retain_selection();
    }
}

fn valid_name(name: &str) -> Result<String, SceneError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        Err(SceneError::EmptyName)
    } else {
        Ok(trimmed.to_owned())
    }
}

/// Distance from point `p` to segment `a`–`b`.
pub fn distance_to_segment(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (cx, cy) = (a[0] + t * dx, a[1] + t * dy);
    ((p[0] - cx).powi(2) + (p[1] - cy).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erasing_and_branching_history_cannot_retarget_a_stale_transform() {
        use crate::selection::eligible;
        let (mut scene, layers) = scene_with(&["Ink"]);
        let layer = *layers.first().expect("layer");
        let stroke = Stroke {
            points: vec![[0., 0.], [5., 0.]],
            width: 2.,
            rgba: [255; 4],
        };
        let add = SceneCommand::AddStroke { layer, frame: 0, stroke };
        scene.apply(add.clone()).expect("first stroke");
        let old = eligible(&scene, 0).next().expect("first target").0;
        scene.apply(add.clone()).expect("second stroke");
        let second = eligible(&scene, 0).next().expect("second target").0;
        scene.select(0, BTreeSet::from([old, second]));
        let stale = scene
            .transform_selection(Pose {
                center: [40., 10.],
                ..Pose::default()
            })
            .expect("command");
        scene
            .apply(SceneCommand::RemoveStrokes {
                layer,
                frame: 0,
                ids: BTreeSet::from([old.2]),
            })
            .expect("erase");
        assert_eq!(scene.selection().expect("survivor").targets().collect::<Vec<_>>(), [second]);
        let erased = scene.snapshot();
        assert!(scene.apply(stale.clone()).is_err());
        assert_eq!(scene.snapshot(), erased);
        assert!(scene.undo());
        assert_eq!(scene.selection().expect("survivor").targets().collect::<Vec<_>>(), [second]);
        assert!(scene.redo());
        assert!(scene.undo());
        assert!(scene.undo());
        scene.apply(add).expect("branch insertion");
        let replacement = eligible(&scene, 0).next().expect("new target").0;
        assert_ne!(replacement, second);
        let replacement_state = scene.snapshot();
        assert!(scene.apply(stale).is_err());
        assert_eq!(scene.snapshot(), replacement_state);
    }

    #[test]
    fn selection_retains_survivors_and_history_restores_wrapped_pose_only_for_its_reference() {
        use crate::selection::{eligible, normalize_rotation};
        let (mut scene, layers) = scene_with(&["Front", "Back"]);
        for &layer in &layers {
            scene
                .apply(SceneCommand::AddStroke {
                    layer,
                    frame: 0,
                    stroke: Stroke {
                        points: vec![[0., 0.], [4., 1.]],
                        width: 2.,
                        rgba: [255; 4],
                    },
                })
                .expect("ink");
        }
        scene.clear_history();
        let keys: BTreeSet<_> = eligible(&scene, 0).map(|(key, _)| key).collect();
        scene.select(0, keys.clone());
        assert!(!scene.can_undo());
        let front = *layers.first().expect("front");
        scene.apply(SceneCommand::RenameLayer(front, "Renamed".into())).expect("rename");
        assert!(scene.selection().expect("kept").targets().eq(keys.iter().copied()));
        let mut pose = scene.selection().expect("kept").pose;
        for (input, displayed) in [(-1., 359.), (361., 1.)] {
            pose.degrees = normalize_rotation(input);
            scene.apply(scene.transform_selection(pose).expect("command")).expect("rotation");
            assert_eq!(scene.selection().expect("selected").pose.degrees, displayed);
        }
        assert!(scene.undo());
        assert_eq!(scene.selection().expect("selected").pose.degrees, 359.);
        assert!(scene.redo());
        assert_eq!(scene.selection().expect("selected").pose.degrees, 1.);
        scene.apply(SceneCommand::SetLocked(front, true)).expect("lock");
        let surviving = scene.selection().expect("back").targets().collect::<Vec<_>>();
        assert_eq!(surviving.len(), 1);
        assert!(scene.undo());
        assert!(scene.selection().expect("back").targets().eq(surviving));
        scene.select(0, BTreeSet::new());
        assert!(scene.undo());
        assert!(scene.selection().is_none(), "undo must not reselect cleared strokes");
    }

    #[test]
    fn multi_layer_selection_is_atomic_and_preserves_held_drawings() {
        use crate::selection::{eligible, pick};
        let (mut scene, ids) = scene_with(&["front", "back"]);
        let stroke = Stroke {
            points: vec![[-10., -5.], [10., 5.]],
            width: 3.,
            rgba: [11, 33, 55, 110],
        };
        for &id in &ids {
            scene.demo_expose(id, 0..2, DrawingId(1), vec![stroke.clone(), stroke.clone()]);
            scene.demo_expose(id, 2..3, DrawingId(2), vec![stroke.clone()]);
        }
        let front = *ids.first().expect("layer");
        let top = |id| {
            scene
                .layer(id)
                .and_then(|l| l.drawings.get(&DrawingId(1)))
                .and_then(|s| s.last())
                .expect("top stroke")
                .id
        };
        let selected: BTreeSet<_> = ids.iter().copied().map(|id| Target(id, DrawingId(1), top(id))).collect();
        assert_eq!(pick(&scene, 0, [0.; 2], 1.), Some(Target(front, DrawingId(1), top(front))));
        for cmd in [SceneCommand::SetVisible(front, false), SceneCommand::SetLocked(front, true)] {
            scene.apply(cmd).expect("change eligibility");
            assert_ne!(pick(&scene, 0, [0.; 2], 1.).expect("back").0, front);
            assert!(scene.undo());
        }
        scene.clear_history();
        scene.select(1, selected.clone());
        let before = scene.snapshot();
        for pose in [
            Pose::default(),
            Pose {
                percent: [0., 1.],
                ..Pose::default()
            },
            Pose {
                degrees: f32::NAN,
                ..Pose::default()
            },
            Pose {
                center: [f32::INFINITY, 0.],
                ..Pose::default()
            },
        ] {
            assert!(scene.apply(scene.transform_selection(pose).expect("selection command")).is_err());
            assert_eq!(scene.snapshot(), before);
            assert!(!scene.can_undo());
        }
        let pose = Pose {
            center: [3., 9.],
            degrees: 90.,
            percent: [200., 50.],
            flipped: [true, false],
        };
        let reference = scene.selection_revision();
        assert!(
            scene
                .apply(SceneCommand::TransformSelection {
                    frame: 2,
                    targets: selected.clone(),
                    reference,
                    pose
                })
                .is_err()
        );
        scene
            .apply(scene.transform_selection(pose).expect("selection command"))
            .expect("group");
        for (key, s) in eligible(&scene, 0) {
            if selected.contains(&key) {
                let &[x, y] = s.points.first().expect("point");
                assert!((x - 5.5).abs() < 0.001 && (y - 29.).abs() < 0.001);
                assert_eq!((s.width, s.rgba), (stroke.width, stroke.rgba));
            } else {
                assert_eq!(s.stroke, stroke);
            }
        }
        assert!(eligible(&scene, 2).all(|(_, s)| s.stroke == stroke));
        let after = scene.snapshot();
        assert!(scene.undo() && !scene.can_undo());
        assert_eq!(scene.snapshot(), before);
        assert!(scene.redo());
        assert_eq!(scene.snapshot(), after);
    }

    fn scene_with(names: &[&str]) -> (PrototypeScene, Vec<LayerId>) {
        let mut s = PrototypeScene::empty(24);
        let mut ids = Vec::new();
        // Create bottom-up so the first name ends up at the top.
        for n in names.iter().rev() {
            let out = s.apply(SceneCommand::CreateVectorLayer {
                name: (*n).into(),
                above: None,
            });
            ids.push(out.ok().and_then(|o| o.created).unwrap_or(LayerId(0)));
        }
        ids.reverse();
        s.clear_history();
        (s, ids)
    }

    fn names(s: &PrototypeScene) -> Vec<&str> {
        s.layers().iter().map(|l| l.name.as_str()).collect()
    }

    #[test]
    fn create_inserts_above_given_layer() {
        let (mut s, ids) = scene_with(&["A", "B"]);
        let out = s.apply(SceneCommand::CreateVectorLayer {
            name: "N".into(),
            above: ids.get(1).copied(),
        });
        assert!(out.is_ok_and(|o| o.created.is_some()));
        assert_eq!(names(&s), ["A", "N", "B"]);
    }

    #[test]
    fn last_layer_cannot_be_deleted() {
        let (mut s, ids) = scene_with(&["Only"]);
        let id = ids.first().copied().unwrap_or(LayerId(0));
        assert_eq!(s.apply(SceneCommand::DeleteLayer(id)), Err(SceneError::LastLayer));
        assert_eq!(s.layers().len(), 1);
        assert!(!s.can_undo(), "rejected commands must not enter history");
    }

    #[test]
    fn every_change_round_trips_through_undo_and_redo() {
        let (mut s, ids) = scene_with(&["A", "B", "C"]);
        let a = ids.first().copied().unwrap_or(LayerId(0));
        let start = names(&s).join(",");
        let stroke = Stroke {
            points: vec![[0.0, 0.0], [10.0, 10.0]],
            width: 2.0,
            rgba: [0, 0, 0, 255],
        };
        let cmds = vec![
            SceneCommand::MoveLayer(a, 2),
            SceneCommand::DuplicateLayer {
                id: a,
                copy_name: "Copy of A".into(),
            },
            SceneCommand::RenameLayer(a, "Renamed".into()),
            SceneCommand::SetVisible(a, false),
            SceneCommand::AddStroke {
                layer: a,
                frame: 3,
                stroke,
            },
            SceneCommand::DeleteLayer(a),
        ];
        let n = cmds.len();
        for c in cmds {
            assert!(s.apply(c).is_ok());
        }
        let end = s.layers().to_vec();
        for _ in 0..n {
            assert!(s.undo());
        }
        assert_eq!(names(&s).join(","), start);
        assert!(!s.undo());
        for _ in 0..n {
            assert!(s.redo());
        }
        assert_eq!(s.layers(), end.as_slice());
    }

    #[test]
    fn moving_past_either_end_is_rejected_not_wrapped() {
        let (mut s, ids) = scene_with(&["A", "B"]);
        let a = ids.first().copied().unwrap_or(LayerId(0));
        assert_eq!(s.apply(SceneCommand::MoveLayer(a, -1)), Err(SceneError::NothingToChange));
        assert!(s.apply(SceneCommand::MoveLayer(a, 5)).is_ok());
        assert_eq!(names(&s), ["B", "A"]);
    }

    #[test]
    fn drawing_on_an_empty_frame_creates_one_exposure() {
        let (mut s, ids) = scene_with(&["A"]);
        let a = ids.first().copied().unwrap_or(LayerId(0));
        let stroke = Stroke {
            points: vec![[0.0, 0.0], [5.0, 0.0]],
            width: 1.0,
            rgba: [0, 0, 0, 255],
        };
        assert!(
            s.apply(SceneCommand::AddStroke {
                layer: a,
                frame: 4,
                stroke: stroke.clone()
            })
            .is_ok()
        );
        assert!(
            s.apply(SceneCommand::AddStroke {
                layer: a,
                frame: 4,
                stroke
            })
            .is_ok()
        );
        let l = s.layer(a);
        assert!(l.is_some_and(|l| l.exposure_starts_at(4) && l.drawing_at(3).is_none() && l.drawing_at(5).is_none()));
        assert_eq!(l.map(|l| l.drawings.len()), Some(1));
    }

    #[test]
    fn locked_layers_reject_drawing() {
        let (mut s, ids) = scene_with(&["A"]);
        let a = ids.first().copied().unwrap_or(LayerId(0));
        assert!(s.apply(SceneCommand::SetLocked(a, true)).is_ok());
        let stroke = Stroke {
            points: vec![[0.0, 0.0], [5.0, 0.0]],
            width: 1.0,
            rgba: [0, 0, 0, 255],
        };
        assert_eq!(
            s.apply(SceneCommand::AddStroke {
                layer: a,
                frame: 0,
                stroke
            }),
            Err(SceneError::LayerLocked)
        );
    }

    #[test]
    fn hostile_inputs_are_rejected_without_panicking() {
        let (mut s, ids) = scene_with(&["A", "B"]);
        let a = ids.first().copied().unwrap_or(LayerId(0));
        let ghost = LayerId(9_999);
        let bad = vec![
            SceneCommand::CreateVectorLayer {
                name: "   ".into(),
                above: None,
            },
            SceneCommand::CreateVectorLayer {
                name: "x".into(),
                above: Some(ghost),
            },
            SceneCommand::DeleteLayer(ghost),
            SceneCommand::RenameLayer(a, String::new()),
            SceneCommand::MoveLayer(a, i32::MIN),
            SceneCommand::MoveLayer(ghost, i32::MAX),
            SceneCommand::AddStroke {
                layer: a,
                frame: usize::MAX,
                stroke: Stroke {
                    points: vec![[0.0; 2]; 2],
                    width: 1.0,
                    rgba: [0; 4],
                },
            },
            SceneCommand::AddStroke {
                layer: a,
                frame: 0,
                stroke: Stroke {
                    points: vec![],
                    width: 1.0,
                    rgba: [0; 4],
                },
            },
            SceneCommand::RemoveStrokes {
                layer: a,
                frame: 0,
                ids: BTreeSet::from([StrokeId(u64::MAX)]),
            },
            SceneCommand::RemoveStrokes {
                layer: a,
                frame: usize::MAX,
                ids: BTreeSet::new(),
            },
        ];
        let before = s.layers().to_vec();
        for c in bad {
            assert!(s.apply(c).is_err());
        }
        assert_eq!(s.layers(), before.as_slice());
    }

    #[test]
    fn invalid_strokes_leave_scene_and_history_unchanged() {
        let (mut scene, ids) = scene_with(&["Drawing"]);
        let Some(&layer) = ids.first() else {
            panic!("missing drawing layer")
        };
        let before = scene.snapshot();
        let can_undo = scene.can_undo();
        let can_redo = scene.can_redo();

        for (point, width) in [
            ([f32::NAN, 0.0], 1.0),
            ([0.0, f32::INFINITY], 1.0),
            ([1.0, 1.0], f32::INFINITY),
            ([1.0, 1.0], 0.0),
            ([1.0, 1.0], -1.0),
        ] {
            let cmd = SceneCommand::AddStroke {
                layer,
                frame: 0,
                stroke: Stroke {
                    points: vec![[0.0, 0.0], point],
                    width,
                    rgba: [0, 0, 0, 255],
                },
            };
            assert_eq!(scene.apply(cmd), Err(SceneError::InvalidStroke));
            assert_eq!(scene.snapshot(), before);
            assert_eq!(scene.can_undo(), can_undo);
            assert_eq!(scene.can_redo(), can_redo);
        }
    }

    #[test]
    fn hit_testing_accounts_for_stroke_width() {
        let stroke = Stroke {
            points: vec![[0.0, 0.0], [100.0, 0.0]],
            width: 10.0,
            rgba: [0; 4],
        };
        assert!(crate::selection::stroke_hit(&stroke, [50.0, 6.0], 2.0));
        assert!(!crate::selection::stroke_hit(&stroke, [50.0, 20.0], 2.0));
    }
}
