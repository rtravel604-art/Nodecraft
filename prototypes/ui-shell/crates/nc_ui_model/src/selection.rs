//! Transient stroke references and a selection-local coordinate system.
use crate::scene::{DrawingId, LayerId, PrototypeScene, StoredStroke, StrokeId, distance_to_segment};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Target(pub LayerId, pub DrawingId, pub StrokeId);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub center: [f32; 2],
    pub degrees: f32,
    pub percent: [f32; 2],
    pub flipped: [bool; 2],
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            center: [0.; 2],
            degrees: 0.,
            percent: [100.; 2],
            flipped: [false; 2],
        }
    }
}
pub fn rotate([x, y]: [f32; 2], degrees: f32) -> [f32; 2] {
    let (s, c) = degrees.to_radians().sin_cos();
    [x * c - y * s, x * s + y * c]
}
pub fn normalize_rotation(degrees: f32) -> f32 {
    let wrapped = degrees.rem_euclid(360.);
    if wrapped == 360. || wrapped == 0. { 0. } else { wrapped }
}

impl Pose {
    pub fn map_to(self, target: Self, [x, y]: [f32; 2]) -> [f32; 2] {
        let [cx, cy] = self.center;
        let [u, v] = rotate([x - cx, y - cy], -self.degrees);
        let [sx, sy] = self.percent;
        let [fx, fy] = self.flipped;
        target.map([u * if fx { -100.0 } else { 100.0 } / sx, v * if fy { -100.0 } else { 100.0 } / sy])
    }

    pub fn valid(self) -> bool {
        self.center.iter().all(|v| v.is_finite())
            && (0.0..360.0).contains(&self.degrees)
            && self.percent.iter().all(|p| (1.0..=10000.0).contains(p))
    }
    pub fn offset(self, [x, y]: [f32; 2]) -> [f32; 2] {
        let [sx, sy] = self.percent;
        rotate([x * (sx / 100.), y * (sy / 100.)], self.degrees)
    }
    pub fn map(self, [x, y]: [f32; 2]) -> [f32; 2] {
        let [fx, fy] = self.flipped;
        let [dx, dy] = self.offset([if fx { -x } else { x }, if fy { -y } else { y }]);
        let [cx, cy] = self.center;
        [cx + dx, cy + dy]
    }
    pub fn resize(&mut self, ratio: [f32; 2], uniform: Option<f32>) {
        let [x, y] = self.percent;
        let [a, b] = ratio;
        self.percent = if let Some(k) = uniform {
            let k = k.max(1. / x.min(y)).min(10000. / x.max(y));
            [(x * k).clamp(1., 10000.), (y * k).clamp(1., 10000.)]
        } else {
            [(x * a).clamp(1., 10000.), (y * b).clamp(1., 10000.)]
        };
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Selection {
    pub frame: usize,
    pub pose: Pose,
    pub(crate) reference: u64,
    // Rebuild from the original points on every edit to avoid cumulative drift.
    local: BTreeMap<Target, (Vec<[f32; 2]>, f32)>,
}
impl Selection {
    pub fn targets(&self) -> impl Iterator<Item = Target> + '_ {
        self.local.keys().copied()
    }
    pub fn preview(&self, key: Target, pose: Pose) -> Option<impl Iterator<Item = [f32; 2]> + '_> {
        Some(self.local.get(&key)?.0.iter().map(move |&p| pose.map(p)))
    }

    /// Ink bounds in the pose's rotated axes, relative to its centre.
    /// The renderer gives strokes a one-logical-pixel minimum width.
    pub fn ink_bounds(&self, pose: Pose, minimum_width: f32) -> ([f32; 2], [f32; 2]) {
        let mut min = [f32::INFINITY; 2];
        let mut max = [f32::NEG_INFINITY; 2];
        for (points, width) in self.local.values() {
            let radius = width.max(minimum_width) * 0.5;
            for p in points {
                for ((((low, high), &coordinate), percent), flipped) in
                    min.iter_mut().zip(&mut max).zip(p).zip(pose.percent).zip(pose.flipped)
                {
                    let scaled = coordinate * (percent / 100.) * if flipped { -1. } else { 1. };
                    *low = low.min(scaled - radius);
                    *high = high.max(scaled + radius);
                }
            }
        }
        (min, max)
    }
    pub fn from_targets(scene: &PrototypeScene, frame: usize, keys: BTreeSet<Target>) -> Option<Self> {
        let mut local = BTreeMap::new();
        let (mut left, mut right, mut top, mut bottom) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
        for (key, s) in eligible(scene, frame).filter(|(k, _)| keys.contains(k)) {
            for &[x, y] in &s.points {
                let r = s.width * 0.5;
                left = left.min(x - r);
                right = right.max(x + r);
                top = top.min(y - r);
                bottom = bottom.max(y + r);
            }
            local.insert(key, (s.points.clone(), s.width));
        }
        if local.is_empty() || local.len() != keys.len() || ![left, right, top, bottom].iter().all(|v| v.is_finite()) {
            return None;
        }
        let (x, y) = (left.midpoint(right), top.midpoint(bottom));
        for (points, _) in local.values_mut() {
            for [px, py] in points {
                *px -= x;
                *py -= y;
            }
        }
        Some(Self {
            frame,
            pose: Pose {
                center: [x, y],
                ..Default::default()
            },
            reference: scene.selection_revision(),
            local,
        })
    }
}

/// Front to back, including reverse paint order within a drawing.
pub fn eligible(scene: &PrototypeScene, frame: usize) -> impl Iterator<Item = (Target, &StoredStroke)> {
    scene
        .layers()
        .iter()
        .filter(|l| l.visible && !l.locked)
        .filter_map(move |l| {
            let d = l.drawing_at(frame)?;
            Some((l.id, d, l.drawings.get(&d)?))
        })
        .flat_map(|(id, d, strokes)| {
            strokes
                .iter()
                .rev()
                .filter(|s| s.rgba[3] > 0 && !s.points.is_empty())
                .map(move |s| (Target(id, d, s.id), s))
        })
}

pub fn pick(scene: &PrototypeScene, frame: usize, p: [f32; 2], tolerance: f32) -> Option<Target> {
    eligible(scene, frame).find(|(_, s)| stroke_hit(s, p, tolerance)).map(|(k, _)| k)
}

pub fn stroke_hit(stroke: &crate::scene::Stroke, p: [f32; 2], tolerance: f32) -> bool {
    let radius = tolerance + stroke.width * 0.5;
    match stroke.points.as_slice() {
        [a] => distance_to_segment(p, *a, *a) <= radius,
        points => points
            .windows(2)
            .any(|w| matches!(w, [a, b] if distance_to_segment(p, *a, *b) <= radius)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{SceneCommand, Stroke};

    #[test]
    fn ink_bounds_cover_thick_cross_axes_and_dots_after_rotation_and_nonuniform_scale() {
        let mut scene = PrototypeScene::empty(1);
        let layer = scene
            .apply(SceneCommand::CreateVectorLayer {
                name: "Ink".into(),
                above: None,
            })
            .expect("layer")
            .created
            .expect("id");
        for (points, width) in [
            (vec![[-30., 0.], [30., 0.]], 20.),
            (vec![[0., -10.], [0., 10.]], 4.),
            (vec![[0., 17.]], 8.),
            (vec![[1., 2.], [1.01, 2.]], 6.),
        ] {
            scene
                .apply(SceneCommand::AddStroke {
                    layer,
                    frame: 0,
                    stroke: Stroke {
                        points,
                        width,
                        rgba: [255; 4],
                    },
                })
                .expect("stroke");
        }
        scene.select(0, eligible(&scene, 0).map(|(key, _)| key).collect());
        let selection = scene.selection().expect("group");
        assert_eq!(selection.ink_bounds(selection.pose, 1.), ([-40., -16.5], [40., 16.5]));
        let transformed = Pose {
            degrees: 37.,
            percent: [200., 50.],
            flipped: [true, true],
            ..selection.pose
        };
        let (low, high) = selection.ink_bounds(transformed, 1.);
        assert_eq!((low[0], high[0]), (-70., 70.));
        for (key, stroke) in eligible(&scene, 0) {
            for point in selection.preview(key, transformed).expect("preview") {
                let [x, y] = rotate([point[0] - transformed.center[0], point[1] - transformed.center[1]], -37.);
                let radius = stroke.width * 0.5;
                assert!(x - radius >= low[0] - 0.001 && x + radius <= high[0] + 0.001);
                assert!(y - radius >= low[1] - 0.001 && y + radius <= high[1] + 0.001);
            }
        }
    }
}
