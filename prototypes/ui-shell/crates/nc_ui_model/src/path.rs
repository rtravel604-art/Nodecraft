//! Editable stroke geometry for the prototype Point Edit tool.
//!
//! PROTOTYPE ONLY. A [`Path`] is a run of anchor points joined by cubic Bézier
//! segments. Each anchor carries an incoming and an outgoing handle, stored as
//! absolute scene positions. A handle that sits on its anchor has no effect,
//! so a path whose handles all sit on their anchors is exactly the polyline it
//! was made from. The scene keeps the flattened polyline in `Stroke::points`
//! for rendering, hit testing, selection and Paint; the path is the editable
//! description beside it. This is not the production curve model (F-005).

use std::collections::BTreeSet;

pub type Point = [f32; 2];

/// Fewest and most samples per curved segment when a path is flattened.
/// Between them the count follows the length of the segment's control
/// polygon, about one sample per [`SAMPLE_SPACING`] scene units, so long
/// curves stay smooth when zoomed in.
pub const MIN_SAMPLES: usize = 8;
pub const MAX_SAMPLES: usize = 256;
pub const SAMPLE_SPACING: f32 = 4.0;
/// Anchors per path accepted by the scene.
pub const MAX_NODES: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Side {
    In,
    Out,
}

impl Side {
    pub fn opposite(self) -> Self {
        match self {
            Self::In => Self::Out,
            Self::Out => Self::In,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    pub anchor: Point,
    pub handle_in: Point,
    pub handle_out: Point,
}

impl Node {
    /// A sharp point: both handles on the anchor.
    pub fn corner(anchor: Point) -> Self {
        Self {
            anchor,
            handle_in: anchor,
            handle_out: anchor,
        }
    }

    pub fn handle(&self, side: Side) -> Point {
        match side {
            Side::In => self.handle_in,
            Side::Out => self.handle_out,
        }
    }

    fn handle_mut(&mut self, side: Side) -> &mut Point {
        match side {
            Side::In => &mut self.handle_in,
            Side::Out => &mut self.handle_out,
        }
    }

    pub fn has_handle(&self, side: Side) -> bool {
        self.handle(side) != self.anchor
    }

    fn translate(&mut self, d: Point) {
        for p in [&mut self.anchor, &mut self.handle_in, &mut self.handle_out] {
            *p = add(*p, d);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Path {
    pub nodes: Vec<Node>,
    /// A closed path joins its last anchor back to its first.
    pub closed: bool,
}

fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}
fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}
fn scale(a: Point, k: f32) -> Point {
    [a[0] * k, a[1] * k]
}
fn lerp(a: Point, b: Point, t: f32) -> Point {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}
fn length(a: Point) -> f32 {
    a[0].hypot(a[1])
}
pub fn distance(a: Point, b: Point) -> f32 {
    length(sub(a, b))
}

/// Point on a cubic segment at `t` in [0, 1].
pub fn evaluate([p0, p1, p2, p3]: [Point; 4], t: f32) -> Point {
    let a = lerp(p0, p1, t);
    let b = lerp(p1, p2, t);
    let c = lerp(p2, p3, t);
    lerp(lerp(a, b, t), lerp(b, c, t), t)
}

/// Splits a cubic segment at `t`, keeping its shape.
pub fn split([p0, p1, p2, p3]: [Point; 4], t: f32) -> ([Point; 4], [Point; 4]) {
    let a = lerp(p0, p1, t);
    let b = lerp(p1, p2, t);
    let c = lerp(p2, p3, t);
    let d = lerp(a, b, t);
    let e = lerp(b, c, t);
    let m = lerp(d, e, t);
    ([p0, a, d, m], [m, e, c, p3])
}

fn is_straight([p0, p1, p2, p3]: [Point; 4]) -> bool {
    p1 == p0 && p2 == p3
}

fn samples([p0, p1, p2, p3]: [Point; 4]) -> usize {
    let reach = distance(p0, p1) + distance(p1, p2) + distance(p2, p3);
    let n = (reach / SAMPLE_SPACING).ceil();
    if n.is_finite() {
        (n as usize).clamp(MIN_SAMPLES, MAX_SAMPLES)
    } else {
        MIN_SAMPLES
    }
}

impl Path {
    /// Every polyline point becomes a sharp anchor. A polyline that ends where
    /// it starts, with at least three distinct anchors, becomes a closed path.
    pub fn from_polyline(points: &[Point]) -> Self {
        let closed = points.len() >= 4 && points.first() == points.last();
        let open = if closed {
            points.split_last().map_or(points, |(_, rest)| rest)
        } else {
            points
        };
        Self {
            nodes: open.iter().copied().map(Node::corner).collect(),
            closed,
        }
    }

    pub fn segment_count(&self) -> usize {
        let n = self.nodes.len();
        if self.closed && n >= 2 { n } else { n.saturating_sub(1) }
    }

    /// Anchor indices at the start and end of segment `i`.
    pub fn segment_ends(&self, i: usize) -> Option<(usize, usize)> {
        if i >= self.segment_count() {
            return None;
        }
        Some((i, (i + 1) % self.nodes.len()))
    }

    pub fn segment(&self, i: usize) -> Option<[Point; 4]> {
        let (a, b) = self.segment_ends(i)?;
        let (a, b) = (self.nodes.get(a)?, self.nodes.get(b)?);
        Some([a.anchor, a.handle_out, b.handle_in, b.anchor])
    }

    /// The polyline drawn for this path. Straight segments add only their end
    /// point, so a path made from a polyline flattens back to it exactly. A
    /// closed path repeats its first anchor at the end.
    pub fn flatten(&self) -> Vec<Point> {
        let Some(first) = self.nodes.first() else { return Vec::new() };
        let mut out = vec![first.anchor];
        for i in 0..self.segment_count() {
            let Some(seg) = self.segment(i) else { continue };
            if !is_straight(seg) {
                let n = samples(seg);
                for k in 1..n {
                    out.push(evaluate(seg, k as f32 / n as f32));
                }
            }
            out.push(seg[3]);
        }
        out
    }

    pub fn is_finite(&self) -> bool {
        self.nodes
            .iter()
            .all(|n| [n.anchor, n.handle_in, n.handle_out].iter().flatten().all(|v| v.is_finite()))
    }

    /// Applies `f` to every anchor and handle.
    pub fn mapped(&self, f: impl Fn(Point) -> Point) -> Self {
        Self {
            nodes: self
                .nodes
                .iter()
                .map(|n| Node {
                    anchor: f(n.anchor),
                    handle_in: f(n.handle_in),
                    handle_out: f(n.handle_out),
                })
                .collect(),
            closed: self.closed,
        }
    }

    /// Moves the given anchors, with their handles, by `d`.
    pub fn translate_nodes(&mut self, nodes: &BTreeSet<usize>, d: Point) {
        for &i in nodes {
            if let Some(n) = self.nodes.get_mut(i) {
                n.translate(d);
            }
        }
    }

    /// Moves one handle. With `linked`, an existing opposite handle turns to
    /// stay in line through the anchor and keeps its own length, so the curve
    /// stays smooth through the anchor.
    pub fn set_handle(&mut self, node: usize, side: Side, to: Point, linked: bool) {
        let Some(n) = self.nodes.get_mut(node) else { return };
        *n.handle_mut(side) = to;
        let other = side.opposite();
        if linked && n.has_handle(other) {
            let reach = distance(n.anchor, n.handle(other));
            let away = sub(n.anchor, to);
            let len = length(away);
            if len > f32::EPSILON {
                *n.handle_mut(other) = add(n.anchor, scale(away, reach / len));
            }
        }
    }

    /// Bends segment `i` so that its point at `t` moves by `delta`, by moving
    /// both of its inner handles. The anchors stay where they are.
    pub fn bend(&mut self, i: usize, t: f32, delta: Point, linked: bool) {
        let Some((a, b)) = self.segment_ends(i) else { return };
        let Some([_, p1, p2, _]) = self.segment(i) else { return };
        let t = t.clamp(0.15, 0.85);
        // Moving both inner control points by d moves B(t) by 3t(1-t)d.
        let d = scale(delta, 1. / (3. * t * (1. - t)));
        self.set_handle(a, Side::Out, add(p1, d), linked);
        self.set_handle(b, Side::In, add(p2, d), linked);
    }

    /// Adds an anchor on segment `i` at `t`. With `smooth` the new anchor keeps
    /// the segment's exact shape; otherwise it is a sharp point whose handles
    /// sit on it. Returns the new anchor's index.
    pub fn insert(&mut self, i: usize, t: f32, smooth: bool) -> Option<usize> {
        if self.nodes.len() >= MAX_NODES {
            return None;
        }
        let (a, b) = self.segment_ends(i)?;
        let seg = self.segment(i)?;
        let t = t.clamp(0.001, 0.999);
        if is_straight(seg) {
            // A sharp point on a straight segment leaves both halves straight.
            let at = a + 1;
            self.nodes.insert(at, Node::corner(evaluate(seg, t)));
            return Some(at);
        }
        let (left, right) = split(seg, t);
        let mut node = Node {
            anchor: left[3],
            handle_in: left[2],
            handle_out: right[1],
        };
        if !smooth {
            node = Node::corner(node.anchor);
        }
        if let Some(n) = self.nodes.get_mut(a) {
            n.handle_out = left[1];
        }
        if let Some(n) = self.nodes.get_mut(b) {
            n.handle_in = right[2];
        }
        let at = a + 1;
        self.nodes.insert(at, node);
        Some(at)
    }

    /// Removes the given anchors. Returns `None` when no anchor remains. A
    /// closed path left with fewer than three anchors opens.
    pub fn without(&self, nodes: &BTreeSet<usize>) -> Option<Self> {
        let kept: Vec<_> = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(i, _)| !nodes.contains(i))
            .map(|(_, n)| *n)
            .collect();
        if kept.is_empty() {
            return None;
        }
        Some(Self {
            closed: self.closed && kept.len() >= 3,
            nodes: kept,
        })
    }

    /// Gives the anchors handles along the line through their neighbours.
    pub fn make_smooth(&mut self, nodes: &BTreeSet<usize>) {
        let anchors: Vec<_> = self.nodes.iter().map(|n| n.anchor).collect();
        for &i in nodes {
            if let Some(tangent) = tangent(&anchors, i, self.closed)
                && let Some(n) = self.nodes.get_mut(i)
            {
                n.handle_in = sub(n.anchor, tangent);
                n.handle_out = add(n.anchor, tangent);
            }
        }
    }

    /// Puts the anchors' handles back on them, making sharp points.
    pub fn make_corner(&mut self, nodes: &BTreeSet<usize>) {
        for &i in nodes {
            if let Some(n) = self.nodes.get_mut(i) {
                *n = Node::corner(n.anchor);
            }
        }
    }

    /// A simplified, smooth version of the drawn line. `strength` from 0 to
    /// 100 sets how far the result may stray from it, relative to the line's
    /// size: anchors that the tolerance makes redundant are removed and the
    /// rest get smooth handles.
    pub fn smoothed(&self, strength: f32) -> Self {
        let mut points = self.flatten();
        if self.closed {
            points.pop();
        }
        points.dedup();
        let mut low = [f32::INFINITY; 2];
        let mut high = [f32::NEG_INFINITY; 2];
        for p in &points {
            for ((l, h), v) in low.iter_mut().zip(&mut high).zip(p) {
                *l = l.min(*v);
                *h = h.max(*v);
            }
        }
        let size = distance(low, high);
        let s = strength.clamp(0., 100.) / 100.;
        let tolerance = if size.is_finite() {
            (size * (0.002 + 0.028 * s)).max(0.05)
        } else {
            0.05
        };
        let closed = self.closed && points.len() >= 3;
        let kept = if closed {
            simplify_ring(&points, tolerance)
        } else {
            simplify(&points, tolerance)
        };
        let anchors: Vec<_> = kept.iter().filter_map(|&i| points.get(i).copied()).collect();
        let nodes = (0..anchors.len())
            .filter_map(|i| {
                let anchor = *anchors.get(i)?;
                Some(match tangent(&anchors, i, closed) {
                    Some(t) => Node {
                        anchor,
                        handle_in: sub(anchor, t),
                        handle_out: add(anchor, t),
                    },
                    None => Node::corner(anchor),
                })
            })
            .collect();
        Self { nodes, closed }
    }

    /// Nearest point on segment `i` to `p`: its curve parameter and distance.
    pub fn nearest_on_segment(&self, i: usize, p: Point) -> Option<(f32, f32)> {
        let seg = self.segment(i)?;
        let steps = 64;
        let mut best = (0., f32::INFINITY);
        for k in 0..steps {
            let (t0, t1) = (k as f32 / steps as f32, (k + 1) as f32 / steps as f32);
            let (a, b) = (evaluate(seg, t0), evaluate(seg, t1));
            let ab = sub(b, a);
            let len2 = ab[0] * ab[0] + ab[1] * ab[1];
            let u = if len2 > 0. {
                ((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / len2
            } else {
                0.
            }
            .clamp(0., 1.);
            let d = distance(p, lerp(a, b, u));
            if d < best.1 {
                best = (t0 + (t1 - t0) * u, d);
            }
        }
        Some(best)
    }
}

/// Catmull–Rom tangent at anchor `i`, scaled for a cubic handle.
fn tangent(anchors: &[Point], i: usize, closed: bool) -> Option<Point> {
    let n = anchors.len();
    if n < 2 {
        return None;
    }
    let here = *anchors.get(i)?;
    let prev = if i > 0 {
        *anchors.get(i - 1)?
    } else if closed {
        *anchors.last()?
    } else {
        here
    };
    let next = if i + 1 < n {
        *anchors.get(i + 1)?
    } else if closed {
        *anchors.first()?
    } else {
        here
    };
    Some(scale(sub(next, prev), 1. / 6.))
}

/// Ramer–Douglas–Peucker: indices of the points that keep a polyline within
/// `tolerance` of the original. The ends are always kept.
fn simplify(points: &[Point], tolerance: f32) -> Vec<usize> {
    let n = points.len();
    if n <= 2 {
        return (0..n).collect();
    }
    let mut keep = vec![false; n];
    if let Some(k) = keep.first_mut() {
        *k = true;
    }
    if let Some(k) = keep.last_mut() {
        *k = true;
    }
    let mut stack = vec![(0, n - 1)];
    while let Some((a, b)) = stack.pop() {
        let (Some(&pa), Some(&pb)) = (points.get(a), points.get(b)) else {
            continue;
        };
        let mut far = (0., a);
        for (i, &p) in points.iter().enumerate().take(b).skip(a + 1) {
            let d = crate::scene::distance_to_segment(p, pa, pb);
            if d > far.0 {
                far = (d, i);
            }
        }
        if far.0 > tolerance {
            if let Some(k) = keep.get_mut(far.1) {
                *k = true;
            }
            stack.push((a, far.1));
            stack.push((far.1, b));
        }
    }
    keep.iter().enumerate().filter(|(_, k)| **k).map(|(i, _)| i).collect()
}

/// Simplifies a closed ring, splitting it at the point farthest from the
/// first so both halves are open runs. At least three points are kept.
fn simplify_ring(points: &[Point], tolerance: f32) -> Vec<usize> {
    let n = points.len();
    let Some(&first) = points.first() else { return Vec::new() };
    let far = points
        .iter()
        .enumerate()
        .max_by(|a, b| distance(first, *a.1).total_cmp(&distance(first, *b.1)))
        .map_or(0, |(i, _)| i);
    let mut ring: Vec<Point> = points.to_vec();
    ring.push(first);
    let mut kept = simplify(ring.get(..=far).unwrap_or(&[]), tolerance);
    kept.extend(
        simplify(ring.get(far..).unwrap_or(&[]), tolerance)
            .into_iter()
            .map(|i| i + far)
            .filter(|&i| i > far && i < n),
    );
    if kept.len() < 3 && n >= 3 {
        kept = vec![0, n / 3, 2 * n / 3];
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(items: &[usize]) -> BTreeSet<usize> {
        items.iter().copied().collect()
    }

    #[test]
    fn polylines_round_trip_and_closed_rings_keep_their_seam() {
        let open = [[0., 0.], [10., 0.], [10., 10.]];
        let path = Path::from_polyline(&open);
        assert!(!path.closed);
        assert_eq!(path.flatten(), open);
        let ring = [[0., 0.], [10., 0.], [10., 10.], [0., 0.]];
        let path = Path::from_polyline(&ring);
        assert!(path.closed);
        assert_eq!(path.nodes.len(), 3);
        assert_eq!(path.flatten(), ring);
        assert_eq!(Path::from_polyline(&[[3., 4.]]).flatten(), [[3., 4.]]);
    }

    #[test]
    fn inserting_a_smooth_point_keeps_the_curve_and_a_corner_point_keeps_straight_lines() {
        let mut path = Path::from_polyline(&[[0., 0.], [100., 0.]]);
        path.make_smooth(&set(&[0, 1]));
        path.set_handle(0, Side::Out, [30., 60.], false);
        let before: Vec<_> = (0..=20)
            .map(|k| evaluate(path.segment(0).expect("segment"), k as f32 / 20.))
            .collect();
        let at = path.insert(0, 0.4, true).expect("inserted");
        assert_eq!(at, 1);
        assert_eq!(path.segment_count(), 2);
        for p in before {
            let nearest = (0..2)
                .filter_map(|i| path.nearest_on_segment(i, p))
                .map(|(_, d)| d)
                .fold(f32::INFINITY, f32::min);
            assert!(nearest < 0.05, "{p:?} moved by {nearest}");
        }
        let mut line = Path::from_polyline(&[[0., 0.], [100., 0.]]);
        let (t, _) = line.nearest_on_segment(0, [25., 3.]).expect("near");
        line.insert(0, t, true).expect("inserted");
        let drawn = line.flatten();
        assert_eq!(drawn.len(), 3, "straight halves need no samples");
        assert!(distance(drawn[1], [25., 0.]) < 0.01);
    }

    #[test]
    fn linked_handles_turn_together_and_keep_their_own_length() {
        let mut path = Path::from_polyline(&[[-10., 0.], [0., 0.], [10., 0.]]);
        path.make_smooth(&set(&[1]));
        let reach = distance(path.nodes[1].anchor, path.nodes[1].handle_in);
        path.set_handle(1, Side::Out, [0., 20.], true);
        let n = path.nodes[1];
        assert_eq!(n.handle_out, [0., 20.]);
        assert!(distance(n.handle_in, [0., -reach]) < 1e-4);
        path.set_handle(1, Side::Out, [5., 0.], false);
        assert!(distance(path.nodes[1].handle_in, [0., -reach]) < 1e-4);
    }

    #[test]
    fn bending_moves_the_grabbed_point_by_the_drag() {
        let mut path = Path::from_polyline(&[[0., 0.], [90., 0.]]);
        let (t, _) = path.nearest_on_segment(0, [45., 0.]).expect("near");
        path.bend(0, t, [0., 30.], false);
        let moved = evaluate(path.segment(0).expect("segment"), t);
        assert!(distance(moved, [45., 30.]) < 1e-3);
        assert_eq!(path.nodes[0].anchor, [0., 0.]);
        assert_eq!(path.nodes[1].anchor, [90., 0.]);
    }

    #[test]
    fn removing_points_reopens_small_rings_and_can_leave_nothing() {
        let ring = Path::from_polyline(&[[0., 0.], [10., 0.], [10., 10.], [0., 10.], [0., 0.]]);
        let fewer = ring.without(&set(&[0, 2])).expect("two left");
        assert!(!fewer.closed);
        assert_eq!(fewer.flatten(), [[10., 0.], [0., 10.]]);
        assert!(ring.without(&set(&[0, 1, 2, 3])).is_none());
    }

    #[test]
    fn smoothing_removes_extra_points_and_stays_near_the_line() {
        let wobbly: Vec<_> = (0..=200)
            .map(|i| {
                let x = i as f32;
                [x, 40. * (x / 40.).sin() + if i % 2 == 0 { 0.4 } else { -0.4 }]
            })
            .collect();
        let path = Path::from_polyline(&wobbly);
        let smooth = path.smoothed(50.);
        assert!(smooth.nodes.len() < wobbly.len() / 5, "{} anchors", smooth.nodes.len());
        assert_eq!(smooth.nodes.first().map(|n| n.anchor), wobbly.first().copied());
        assert_eq!(smooth.nodes.last().map(|n| n.anchor), wobbly.last().copied());
        let drawn = smooth.flatten();
        for p in wobbly.iter().step_by(7) {
            let d = drawn
                .windows(2)
                .map(|w| crate::scene::distance_to_segment(*p, w[0], w[1]))
                .fold(f32::INFINITY, f32::min);
            assert!(d < 8., "{p:?} is {d} away");
        }
        let ring: Vec<_> = (0..=64)
            .map(|i| {
                let a = if i == 64 { 0. } else { i as f32 / 64. * std::f32::consts::TAU };
                [50. * a.cos(), 50. * a.sin()]
            })
            .collect();
        let smooth = Path::from_polyline(&ring).smoothed(100.);
        assert!(smooth.closed && smooth.nodes.len() >= 3 && smooth.nodes.len() < 64);
        assert_eq!(smooth.flatten().first(), smooth.flatten().last());
    }

    #[test]
    fn flattening_commutes_with_rigid_moves_and_long_curves_get_more_samples() {
        let mut path = Path::from_polyline(&[[0., 0.], [40., 10.], [80., -20.]]);
        path.make_smooth(&set(&[1]));
        let f = |[x, y]: Point| [-y + 3., x - 7.];
        let a: Vec<_> = path.flatten().into_iter().map(f).collect();
        let b = path.mapped(f).flatten();
        assert_eq!(a.len(), b.len());
        for (p, q) in a.iter().zip(&b) {
            assert!(distance(*p, *q) < 1e-3);
        }
        let mut long = Path::from_polyline(&[[0., 0.], [1800., 0.]]);
        long.bend(0, 0.5, [0., -100.], false);
        let drawn = long.flatten();
        let widest = drawn.windows(2).map(|w| distance(w[0], w[1])).fold(0., f32::max);
        assert!(widest <= 3. * SAMPLE_SPACING, "{} samples, widest step {widest}", drawn.len());
    }
}
