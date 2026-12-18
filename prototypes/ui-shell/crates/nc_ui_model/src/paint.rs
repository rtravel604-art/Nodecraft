//! Drawing-local Paint geometry. Input coordinates are scene coordinates.
use std::collections::{BTreeMap, BTreeSet};

use crate::scene::{StoredStroke, StrokeId};
use crate::tools::GapTolerance;

pub type Triangle = [[f32; 2]; 3];
type Point = [f64; 2];
type Edge = (usize, usize);
type Bounds = (Point, Point);

const MAX_SEGMENTS: usize = 1024;
const MAX_EDGES: usize = 4096;
const MAX_TRIANGLES: usize = 8192;
const MAX_CONNECTOR_CHECKS: usize = 4_000_000;
pub const MAX_GESTURE_POINTS: usize = 512;
const MAX_COORDINATE: f64 = 1_000_000.0;
const EPSILON: f64 = 1e-8;

#[derive(Clone, Debug, PartialEq)]
pub enum PaintTarget {
    Point([f32; 2]),
    Area(Vec<[f32; 2]>),
}

pub(crate) enum Query {
    Point(Point),
    Area(Vec<Point>, Bounds),
}

impl Query {
    pub(crate) fn new(target: &PaintTarget) -> Result<Self, PaintError> {
        match target {
            PaintTarget::Point(p) => point(*p).map(Self::Point),
            PaintTarget::Area(p) => {
                let ring = area_outline(p)?;
                let bounds = ring
                    .iter()
                    .map(|&p| (p, p))
                    .reduce(combined_bounds)
                    .ok_or(PaintError::InvalidGeometry)?;
                Ok(Self::Area(ring, bounds))
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintError {
    InvalidGeometry,
    Complexity,
    Exterior,
    OpenBoundary,
    ExcessiveGap,
    GapBeyondMaximum,
    BlockedGap,
    AmbiguousGap,
    OnBoundary,
    NoEnclosedRegion,
    AlreadyPainted,
    Unpainted,
    SameColour,
    Hidden,
    MissingDrawing,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    rings: Vec<Vec<Point>>,
    pub triangles: Vec<Triangle>,
    pub(crate) strokes: BTreeSet<StrokeId>,
    pub(crate) bridges: Vec<[Point; 2]>,
}

pub(crate) struct BridgeAnchor {
    pub(crate) endpoints: [Point; 2],
    pub(crate) tolerance: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RegionFill {
    pub id: u64,
    pub rgba: [u8; 4],
    pub face: Face,
}

#[derive(Clone, Copy)]
struct Segment {
    a: Point,
    b: Point,
    owner: Option<StrokeId>,
}

fn point(value: [f32; 2]) -> Result<Point, PaintError> {
    let p = value.map(f64::from);
    if p.into_iter().all(|v| v.is_finite() && v.abs() <= MAX_COORDINATE) {
        Ok(p)
    } else {
        Err(PaintError::InvalidGeometry)
    }
}

fn sub([ax, ay]: Point, [bx, by]: Point) -> Point {
    [ax - bx, ay - by]
}
fn cross([ax, ay]: Point, [bx, by]: Point) -> f64 {
    ax * by - ay * bx
}
fn dot([ax, ay]: Point, [bx, by]: Point) -> f64 {
    ax * bx + ay * by
}
fn dist2(a: Point, b: Point) -> f64 {
    let delta = sub(a, b);
    dot(delta, delta)
}
fn interpolate([ax, ay]: Point, [bx, by]: Point, t: f64) -> Point {
    [ax + (bx - ax) * t, ay + (by - ay) * t]
}
fn pairs<T>(ring: &[T]) -> impl Iterator<Item = (&T, &T)> {
    ring.iter().zip(ring.iter().cycle().skip(1))
}
fn on_edge(p: Point, a: Point, b: Point) -> bool {
    let d = sub(b, a);
    let offset = sub(p, a);
    if d == [0.0; 2] {
        return p == a;
    }
    cross(d, offset).abs() <= EPSILON * dot(d, d).sqrt() && dot(offset, d) >= 0.0 && dot(sub(p, b), d) <= 0.0
}

// Parameters of intersection along a--b, including the endpoints of overlaps.
fn cuts(a: Point, b: Point, c: Point, d: Point) -> impl Iterator<Item = f64> {
    let ab = sub(b, a);
    let cd = sub(d, c);
    let offset = sub(c, a);
    let denominator = cross(ab, cd);
    let mut result = [None; 2];
    if denominator != 0.0 {
        let t = cross(offset, cd) / denominator;
        let u = cross(offset, ab) / denominator;
        if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
            result = [Some(t), None];
        }
    } else if cross(ab, offset) == 0.0 && a != b {
        let length = dot(ab, ab);
        let t = dot(offset, ab) / length;
        let u = dot(sub(d, a), ab) / length;
        let lo = t.min(u).max(0.0);
        let hi = t.max(u).min(1.0);
        if lo <= hi {
            result = [Some(lo), Some(hi)];
        }
    }
    result.into_iter().flatten()
}

#[derive(Clone, Default)]
struct Graph {
    points: Vec<Point>,
    edges: BTreeMap<Edge, BTreeSet<StrokeId>>,
}

struct Ring {
    points: Vec<Point>,
    area: f64,
    edges: Vec<Edge>,
}

fn edge(a: usize, b: usize) -> Edge {
    (a.min(b), a.max(b))
}

impl Graph {
    fn build(segments: &[Segment]) -> Result<Self, PaintError> {
        if segments.len() > MAX_SEGMENTS {
            return Err(PaintError::Complexity);
        }
        let mut graph = Self::default();
        // Register exact input endpoints first so intersection rounding cannot
        // produce two vertices when a later stroke ends on an earlier segment.
        for endpoint in segments.iter().flat_map(|s| [s.a, s.b]) {
            if !graph.points.contains(&endpoint) {
                graph.points.push(endpoint);
            }
        }
        for (index, segment) in segments.iter().enumerate() {
            let mut split = vec![0.0, 1.0];
            for other in segments.iter().take(index).chain(segments.iter().skip(index + 1)) {
                split.extend(cuts(segment.a, segment.b, other.a, other.b));
            }
            split.sort_by(f64::total_cmp);
            split.dedup();
            let mut before = None;
            for t in split {
                let p = if t == 1.0 {
                    segment.b
                } else {
                    interpolate(segment.a, segment.b, t)
                };
                let mut existing = graph.points.iter().position(|&q| p == q);
                if existing.is_none() && 0.0 < t && t < 1.0 {
                    let mut nearby = graph
                        .points
                        .iter()
                        .enumerate()
                        .filter(|&(_, &q)| dist2(p, q) <= EPSILON * EPSILON)
                        .map(|(index, _)| index);
                    existing = nearby.next();
                    if nearby.next().is_some() {
                        return Err(PaintError::InvalidGeometry);
                    }
                }
                let next = existing.unwrap_or(graph.points.len());
                if existing.is_none() {
                    if graph.points.len() >= MAX_EDGES * 2 {
                        return Err(PaintError::Complexity);
                    }
                    graph.points.push(p);
                }
                if let Some(old) = before
                    && old != next
                {
                    let contributors = graph.edges.entry(edge(old, next)).or_default();
                    contributors.extend(segment.owner);
                    if graph.edges.len() > MAX_EDGES {
                        return Err(PaintError::Complexity);
                    }
                }
                before = Some(next);
            }
        }
        Ok(graph)
    }

    fn neighbours(&self) -> BTreeMap<usize, Vec<usize>> {
        let mut neighbours = BTreeMap::<usize, Vec<usize>>::new();
        for &(a, b) in self.edges.keys() {
            neighbours.entry(a).or_default().push(b);
            neighbours.entry(b).or_default().push(a);
        }
        neighbours
    }

    fn walk_rings(&self, walk: Vec<Edge>) -> Result<Vec<Ring>, PaintError> {
        let mut rings = Vec::new();
        let mut path = Vec::new();
        let mut vertices = BTreeMap::new();
        for (from, to) in walk {
            vertices.insert(from, path.len());
            path.push((from, to));
            let Some(&start) = vertices.get(&to) else { continue };
            let edges = path.split_off(start);
            let points = edges
                .iter()
                .map(|&(vertex, _)| self.points.get(vertex).copied().ok_or(PaintError::InvalidGeometry))
                .collect::<Result<Vec<_>, _>>()?;
            for &(vertex, _) in &edges {
                vertices.remove(&vertex);
            }
            // A traversed connector can lead into a different cycle of the
            // same face. Its out-and-back walk has no area of its own.
            let area = pairs(&points).map(|(&p, &q)| cross(p, q)).sum::<f64>() * 0.5;
            if area != 0.0 {
                rings.push(Ring { points, area, edges });
            }
        }
        Ok(rings)
    }

    fn faces(&self) -> Result<Vec<Face>, PaintError> {
        let mut neighbours = self.neighbours();
        for (vertex, links) in &mut neighbours {
            let origin = self.points.get(*vertex).ok_or(PaintError::InvalidGeometry)?;
            links.sort_by(|a, b| {
                let angle = |index| {
                    self.points.get(index).map_or(0.0, |&p| {
                        let [x, y] = sub(p, *origin);
                        y.atan2(x)
                    })
                };
                angle(*a).total_cmp(&angle(*b)).then(a.cmp(b))
            });
        }
        let mut visited = BTreeSet::new();
        let mut loops = Vec::new();
        for (&a, links) in &neighbours {
            for &b in links {
                if visited.contains(&(a, b)) {
                    continue;
                }
                let mut current = (a, b);
                let mut walk = Vec::new();
                while visited.insert(current) {
                    let (from, to) = current;
                    walk.push((from, to));
                    let links = neighbours.get(&to).ok_or(PaintError::InvalidGeometry)?;
                    let index = links.iter().position(|&n| n == from).ok_or(PaintError::InvalidGeometry)?;
                    let next = if index == 0 { links.last() } else { links.get(index - 1) };
                    current = (to, *next.ok_or(PaintError::InvalidGeometry)?);
                }
                if current != (a, b) {
                    return Err(PaintError::InvalidGeometry);
                }
                let mut rings = self.walk_rings(walk)?;
                if let Some(index) = rings.iter().position(|ring| ring.area > 0.0) {
                    let outer = rings.remove(index);
                    loops.push((outer, rings));
                }
            }
        }
        let mut holes = vec![Vec::new(); loops.len()];
        for (inner, (ring, _)) in loops.iter().enumerate() {
            let parent = loops
                .iter()
                .enumerate()
                .filter(|(_, (outer, existing_holes))| {
                    outer.area > ring.area
                        && ring
                            .points
                            .iter()
                            .all(|&p| locate(p, &outer.points) >= 0 && existing_holes.iter().all(|hole| locate(p, &hole.points) <= 0))
                        && ring
                            .points
                            .iter()
                            .any(|&p| locate(p, &outer.points) > 0 && existing_holes.iter().all(|hole| locate(p, &hole.points) < 0))
                })
                .min_by(|(_, (a, _)), (_, (b, _))| a.area.total_cmp(&b.area));
            if let Some((outer, _)) = parent {
                holes.get_mut(outer).ok_or(PaintError::InvalidGeometry)?.push(inner);
            }
        }
        let mut result = Vec::new();
        let mut triangle_count = 0;
        for (index, (outer, connected_holes)) in loops.iter().enumerate() {
            let mut face = Face {
                rings: Vec::new(),
                triangles: Vec::new(),
                strokes: BTreeSet::new(),
                bridges: Vec::new(),
            };
            let children = holes.get(index).ok_or(PaintError::InvalidGeometry)?;
            let detached_holes = children.iter().filter_map(|&child| loops.get(child).map(|(ring, _)| ring));
            for ring in std::iter::once(outer).chain(connected_holes).chain(detached_holes) {
                face.rings.push(ring.points.clone());
                for &(a, b) in &ring.edges {
                    let ids = self.edges.get(&edge(a, b)).ok_or(PaintError::InvalidGeometry)?;
                    face.strokes.extend(ids);
                    if ids.is_empty() {
                        let a = self.points.get(a).ok_or(PaintError::InvalidGeometry)?;
                        let b = self.points.get(b).ok_or(PaintError::InvalidGeometry)?;
                        face.bridges.push([*a, *b]);
                    }
                }
            }
            face.triangles = triangles(&face.rings, MAX_TRIANGLES - triangle_count)?;
            triangle_count += face.triangles.len();
            if !face.triangles.is_empty() {
                result.push(face);
            }
        }
        Ok(result)
    }

    fn contact(&mut self, point: Point) -> Result<usize, PaintError> {
        if let Some(index) = self.points.iter().position(|&p| dist2(p, point) <= EPSILON * EPSILON) {
            return Ok(index);
        }
        let (&(a, b), _) = self
            .edges
            .iter()
            .find(|&(&(a, b), ids)| {
                !ids.is_empty()
                    && self
                        .points
                        .get(a)
                        .zip(self.points.get(b))
                        .is_some_and(|(&p, &q)| on_edge(point, p, q))
            })
            .ok_or(PaintError::InvalidGeometry)?;
        if self.edges.len() >= MAX_EDGES || self.points.len() >= MAX_EDGES * 2 {
            return Err(PaintError::Complexity);
        }
        let ids = self.edges.remove(&edge(a, b)).ok_or(PaintError::InvalidGeometry)?;
        let index = self.points.len();
        self.points.push(point);
        self.edges.insert(edge(a, index), ids.clone());
        self.edges.insert(edge(index, b), ids);
        Ok(index)
    }
}

// Positive inside, zero on the boundary, negative outside.
fn locate([x, y]: Point, ring: &[Point]) -> i8 {
    let mut inside = false;
    for (&a, &b) in pairs(ring) {
        if on_edge([x, y], a, b) {
            return 0;
        }
        let ([ax, ay], [bx, by]) = (a, b);
        if (ay > y) != (by > y) && x < ax + (bx - ax) * (y - ay) / (by - ay) {
            inside = !inside;
        }
    }
    if inside { 1 } else { -1 }
}

fn y_at([ax, ay]: Point, [bx, by]: Point, x: f64) -> f64 {
    if x == ax {
        return ay;
    }
    if x == bx {
        return by;
    }
    ay + (by - ay) * (x - ax) / (bx - ax)
}

fn triangles(rings: &[Vec<Point>], limit: usize) -> Result<Vec<Triangle>, PaintError> {
    let mut levels: Vec<f64> = rings.iter().flatten().map(|&[x, _]| x).collect();
    levels.sort_by(f64::total_cmp);
    levels.dedup();
    let mut result = Vec::new();
    for (&left, &right) in levels.iter().zip(levels.iter().skip(1)) {
        let middle = left.midpoint(right);
        let mut crossings: Vec<_> = rings
            .iter()
            .flat_map(|ring| pairs(ring))
            .filter(|&(&[ax, _], &[bx, _])| ax.min(bx) <= left && right <= ax.max(bx))
            .collect();
        crossings.sort_by(|&(a, b), &(c, d)| y_at(*a, *b, middle).total_cmp(&y_at(*c, *d, middle)));
        let (bands, remaining) = crossings.as_chunks::<2>();
        if !remaining.is_empty() {
            return Err(PaintError::InvalidGeometry);
        }
        for [(a, b), (c, d)] in bands {
            let lo = [left, y_at(**a, **b, left)];
            let hi = [right, y_at(**a, **b, right)];
            let top = [right, y_at(**c, **d, right)];
            let end = [left, y_at(**c, **d, left)];
            for [a, b, c] in [[lo, hi, top], [lo, top, end]] {
                if cross(sub(b, a), sub(c, a)) > 0.0 {
                    let triangle = [a, b, c].map(|p| p.map(|v| v as f32));
                    let [u, v, w] = triangle.map(|p| p.map(f64::from));
                    let render_area = cross(sub(v, u), sub(w, u));
                    // A thin slice can collapse at rendering precision without
                    // invalidating the face or its scene-space boundary.
                    if render_area == 0.0 {
                        continue;
                    }
                    if render_area < 0.0 {
                        return Err(PaintError::InvalidGeometry);
                    }
                    if result.len() >= limit {
                        return Err(PaintError::Complexity);
                    }
                    result.push(triangle);
                }
            }
        }
    }
    Ok(result)
}

fn stroke_segments<'a>(strokes: impl IntoIterator<Item = &'a StoredStroke>) -> Result<Vec<Segment>, PaintError> {
    let mut segments = Vec::new();
    let mut points_seen = 0usize;
    for stroke in strokes.into_iter().filter(|stroke| stroke.rgba[3] != 0) {
        points_seen = points_seen.checked_add(stroke.points.len()).ok_or(PaintError::Complexity)?;
        if points_seen > MAX_SEGMENTS * 2 {
            return Err(PaintError::Complexity);
        }
        for (&a, &b) in stroke.points.iter().zip(stroke.points.iter().skip(1)) {
            let (a, b) = (point(a)?, point(b)?);
            if a != b {
                segments.push(Segment {
                    a,
                    b,
                    owner: Some(stroke.id),
                });
            }
        }
    }
    Ok(segments)
}

pub(crate) fn on_real_boundary(strokes: &[StoredStroke], click: Point) -> bool {
    strokes.iter().filter(|stroke| stroke.rgba[3] != 0).any(|stroke| {
        stroke
            .points
            .windows(2)
            .any(|pair| matches!(pair, [a, b] if a != b && on_edge(click, a.map(f64::from), b.map(f64::from))))
    })
}

fn safe_bridge(a: Point, b: Point, segments: &[Segment]) -> bool {
    a != b
        && segments
            .iter()
            .all(|s| cuts(a, b, s.a, s.b).all(|t| (t == 0.0 && (a == s.a || a == s.b)) || (t == 1.0 && (b == s.a || b == s.b))))
}

fn ray_tip(origin: Point, inside: Point, limit: f64) -> Point {
    let [dx, dy] = sub(origin, inside);
    let scale = limit / dx.hypot(dy);
    [origin[0] + dx * scale, origin[1] + dy * scale]
}

fn extend_to_side(origin: Point, inside: Point, limit: f64, segments: &[Segment]) -> Option<Point> {
    let tip = ray_tip(origin, inside, limit);
    segments
        .iter()
        .flat_map(|segment| cuts(origin, tip, segment.a, segment.b))
        .filter(|&t| t * limit > EPSILON)
        .min_by(f64::total_cmp)
        .map(|t| interpolate(origin, tip, t))
}

fn anchored_contact(expected: Point, tolerance: f64, ends: &[Point], segments: &[Segment]) -> Option<Point> {
    if ends.contains(&expected) {
        return Some(expected);
    }
    let mut nearby = ends.iter().copied().filter(|&end| dist2(expected, end) <= tolerance.powi(2));
    if let Some(end) = nearby.next() {
        return nearby.next().is_none().then_some(end);
    }
    segments
        .iter()
        .map(|segment| {
            let delta = sub(segment.b, segment.a);
            let t = (dot(sub(expected, segment.a), delta) / dot(delta, delta)).clamp(0.0, 1.0);
            interpolate(segment.a, segment.b, t)
        })
        .filter(|&point| dist2(expected, point) <= tolerance.max(EPSILON).powi(2))
        .min_by(|&a, &b| dist2(expected, a).total_cmp(&dist2(expected, b)))
}

fn safe_contact_bridge(a: Point, b: Point, segments: &[Segment]) -> bool {
    let length = dist2(a, b).sqrt();
    length > EPSILON
        && segments.iter().all(|segment| {
            cuts(a, b, segment.a, segment.b).all(|t| {
                (t * length <= EPSILON && on_edge(a, segment.a, segment.b))
                    || ((1.0 - t) * length <= EPSILON && on_edge(b, segment.a, segment.b))
            })
        })
}

fn unique_bridge_candidates(ends: &[Point], segments: &[Segment], limit: f64, budget: &mut usize) -> Result<Vec<Vec<usize>>, PaintError> {
    // Two safe options are enough to disqualify an endpoint. Bound the
    // segment checks as well as the number of candidates we store.
    let mut candidates = vec![Vec::new(); ends.len()];
    for (i, &a) in ends.iter().enumerate() {
        for (j, &b) in ends.iter().enumerate().skip(i + 1) {
            if dist2(a, b) > limit * limit
                || (candidates.get(i).is_some_and(|options| options.len() > 1)
                    && candidates.get(j).is_some_and(|options| options.len() > 1))
            {
                continue;
            }
            *budget = budget.checked_sub(segments.len()).ok_or(PaintError::Complexity)?;
            if safe_bridge(a, b, segments) {
                for (index, partner) in [(i, j), (j, i)] {
                    if let Some(options) = candidates.get_mut(index)
                        && options.len() < 2
                    {
                        options.push(partner);
                    }
                }
            }
        }
    }
    Ok(candidates)
}

fn component_bounds(graph: &Graph) -> (BTreeMap<usize, usize>, Vec<(Point, Point)>) {
    let neighbours = graph.neighbours();
    let mut component = BTreeMap::new();
    let mut bounds = Vec::new();
    for &root in neighbours.keys() {
        if component.contains_key(&root) {
            continue;
        }
        let mut pending = vec![root];
        let Some(&origin) = graph.points.get(root) else { continue };
        let index = bounds.len();
        component.insert(root, index);
        let (mut low, mut high) = (origin, origin);
        while let Some(vertex) = pending.pop() {
            if let Some(&[x, y]) = graph.points.get(vertex) {
                low = [low[0].min(x), low[1].min(y)];
                high = [high[0].max(x), high[1].max(y)];
            }
            for &next in neighbours.get(&vertex).into_iter().flatten() {
                if let std::collections::btree_map::Entry::Vacant(entry) = component.entry(next) {
                    entry.insert(index);
                    pending.push(next);
                }
            }
        }
        bounds.push((low, high));
    }

    (component, bounds)
}

fn in_bounds([x, y]: Point, ([left, bottom], [right, top]): (Point, Point), margin: f64) -> bool {
    x >= left - margin && x <= right + margin && y >= bottom - margin && y <= top + margin
}

// Use potential closures for feedback only. A rejected connector must
// actually bound the clicked point before it can explain the miss.
fn diagnose_miss(
    graph: &Graph,
    ends: &[Point],
    segments: &[Segment],
    candidates: &[Vec<usize>],
    proposed: &[Segment],
    threshold: f64,
    click: Point,
) -> PaintError {
    if graph.edges.len() >= MAX_EDGES {
        return PaintError::Exterior;
    }
    let (component, bounds) = component_bounds(graph);
    let local_ends: Vec<_> = ends
        .iter()
        .filter_map(|&end| {
            let vertex = graph.points.iter().position(|&p| p == end)?;
            let &(low, high) = bounds.get(*component.get(&vertex)?)?;
            Some((vertex, end, low, high))
        })
        .collect();
    let mut blocked = false;
    for within_limit in [true, false] {
        let pairs = local_ends
            .iter()
            .copied()
            .enumerate()
            .flat_map(|(i, left)| local_ends.iter().copied().skip(i + 1).map(move |right| (left, right)));
        let relevant = pairs.filter(|&((_, a, low_a, high_a), (_, b, low_b, high_b))| {
            (dist2(a, b) <= threshold * threshold) == within_limit
                && click[0] >= low_a[0].min(low_b[0])
                && click[0] <= high_a[0].max(high_b[0])
                && click[1] >= low_a[1].min(low_b[1])
                && click[1] <= high_a[1].max(high_b[1])
        });
        for ((i, a, _, _), (j, b, _, _)) in relevant.take(8) {
            let connector = edge(i, j);
            if graph.edges.contains_key(&connector) {
                continue;
            }
            let safe = safe_bridge(a, b, segments);
            if !safe && (!within_limit || threshold == 0.0) {
                continue;
            }
            let mut diagnostic = graph.clone();
            diagnostic.edges.insert(connector, BTreeSet::new());
            if let Ok(faces) = diagnostic.faces()
                && faces.iter().any(|face| {
                    face.locate(click) > 0
                        && face.bridges.iter().any(|&span| span == [a, b] || span == [b, a])
                        && (safe || face.rings.iter().all(|ring| simple_ring(ring)))
                })
            {
                if !safe {
                    blocked = true;
                    continue;
                }
                if threshold == 0.0 {
                    return PaintError::OpenBoundary;
                }
                if !within_limit {
                    return PaintError::ExcessiveGap;
                }
                let competing_endpoint = [a, b].iter().any(|p| {
                    ends.iter()
                        .position(|end| end == p)
                        .and_then(|index| candidates.get(index))
                        .is_some_and(|choices| choices.len() > 1)
                });
                let competing_bridge = proposed
                    .iter()
                    .any(|s| !((s.a == a && s.b == b) || (s.a == b && s.b == a)) && cuts(a, b, s.a, s.b).next().is_some());
                if competing_endpoint || competing_bridge {
                    return PaintError::AmbiguousGap;
                }
            }
        }
        if blocked {
            return PaintError::BlockedGap;
        }
    }
    diagnose_side_gap(graph, segments, threshold, click).unwrap_or(PaintError::Exterior)
}

fn simple_ring(ring: &[Point]) -> bool {
    pairs(ring).enumerate().all(|(i, (&a, &b))| {
        pairs(ring)
            .take(ring.len() - usize::from(i == 0))
            .skip(i + 2)
            .all(|(&c, &d)| cuts(a, b, c, d).next().is_none())
    })
}

// Inspect farther than the selected tolerance on a disposable graph. Several
// side contacts may be needed to demonstrate a bounded region at the click.
fn diagnose_side_gap(graph: &Graph, segments: &[Segment], threshold: f64, click: Point) -> Option<PaintError> {
    let reach = GapTolerance::Large.scene_limit() * 2.0;
    let mut joins = Vec::new();
    for (vertex, links) in graph.neighbours() {
        if let [inside] = links.as_slice()
            && let (Some(&a), Some(&inside)) = (graph.points.get(vertex), graph.points.get(*inside))
            && let Some(b) = extend_to_side(a, inside, reach, segments)
            && safe_contact_bridge(a, b, segments)
        {
            joins.push([a, b]);
        }
    }
    let mut diagnostic = graph.clone();
    let mut wider = Vec::new();
    for (index, &[a, b]) in joins.iter().enumerate() {
        if joins
            .iter()
            .enumerate()
            .any(|(other, &[c, d])| other != index && cuts(a, b, c, d).next().is_some())
        {
            continue;
        }
        let from = diagnostic.contact(a).ok()?;
        let to = diagnostic.contact(b).ok()?;
        if from != to && diagnostic.edges.len() < MAX_EDGES {
            diagnostic.edges.entry(edge(from, to)).or_default();
            if dist2(a, b) > threshold * threshold {
                wider.push([a, b]);
            }
        }
    }
    if wider.is_empty() {
        return None;
    }
    let reached = diagnostic.faces().ok()?.iter().any(|face| {
        face.locate(click) > 0
            && face
                .bridges
                .iter()
                .any(|&[a, b]| wider.contains(&[a, b]) || wider.contains(&[b, a]))
    });
    reached.then_some(if threshold == 0.0 {
        PaintError::OpenBoundary
    } else {
        PaintError::ExcessiveGap
    })
}

fn combined_bounds((low, high): Bounds, ([x0, y0], [x1, y1]): Bounds) -> Bounds {
    ([low[0].min(x0), low[1].min(y0)], [high[0].max(x1), high[1].max(y1)])
}

fn overlaps_bounds(([x0, y0], [x1, y1]): Bounds, ([a0, b0], [a1, b1]): Bounds, reach: f64) -> bool {
    x0 <= a1 + reach && a0 <= x1 + reach && y0 <= b1 + reach && b0 <= y1 + reach
}

fn bounds_corners(([left, bottom], [right, top]): Bounds) -> [Point; 4] {
    [[left, bottom], [right, bottom], [right, top], [left, top]]
}

fn area_reaches_bounds(area: &[Point], bounds: Bounds) -> bool {
    let corners = bounds_corners(bounds);
    area.iter().any(|&p| in_bounds(p, bounds, EPSILON))
        || corners.iter().any(|&p| locate(p, area) >= 0)
        || pairs(&corners).any(|(&a, &b)| pairs(area).any(|(&c, &d)| cuts(a, b, c, d).next().is_some()))
}

#[derive(Clone, Copy)]
enum RegionInput<'a> {
    Stroke(&'a StoredStroke),
    Anchor(&'a BridgeAnchor),
}

#[derive(Clone, Copy)]
struct RegionEntry<'a> {
    bounds: Bounds,
    input: RegionInput<'a>,
}

impl RegionEntry<'_> {
    fn segments(&self) -> impl Iterator<Item = [Point; 2]> + '_ {
        let points = match self.input {
            RegionInput::Stroke(stroke) => stroke.points.as_slice(),
            RegionInput::Anchor(_) => &[][..],
        };
        points.windows(2).filter_map(|pair| match pair {
            [a, b] if a != b => Some([a.map(f64::from), b.map(f64::from)]),
            _ => None,
        })
    }

    fn influences(&self) -> impl Iterator<Item = Bounds> + '_ {
        self.segments()
            .map(|[a, b]| combined_bounds((a, a), (b, b)))
            .chain(matches!(self.input, RegionInput::Anchor(_)).then_some(self.bounds))
    }
}

struct RegionGroup<'a> {
    bounds: Bounds,
    entries: Vec<RegionEntry<'a>>,
    terminals: Vec<[Point; 2]>,
}

// Splitting an ordinary segment at a contact adds two directions, never a
// dangling end. At a sampled reversal the two directions can coincide, so
// keep those vertices as well as the ends of open strokes. The planar graph
// will decide which of these conservative candidates really dangle.
fn possible_terminals(entry: RegionEntry<'_>, work: &mut usize) -> Result<Vec<[Point; 2]>, PaintError> {
    let RegionInput::Stroke(stroke) = entry.input else {
        return Ok(Vec::new());
    };
    *work = work.checked_sub(stroke.points.len()).ok_or(PaintError::Complexity)?;
    let mut points: Vec<_> = stroke.points.iter().map(|p| p.map(f64::from)).collect();
    points.dedup();
    if points.len() < 2 {
        return Ok(Vec::new());
    }
    let mut terminals = Vec::new();
    let mut reversal = |origin: Point, a: Point, b: Point| {
        let u = sub(a, origin);
        let v = sub(b, origin);
        if dot(u, v) > 0. && cross(u, v).abs() <= EPSILON * dot(u, u).sqrt().max(dot(v, v).sqrt()) {
            terminals.extend([[origin, a], [origin, b]]);
        }
    };
    for pair in points.windows(3) {
        if let &[a, origin, b] = pair {
            reversal(origin, a, b);
        }
    }
    if let ([first, next, ..], [.., previous, last]) = (points.as_slice(), points.as_slice()) {
        if first == last {
            reversal(*first, *next, *previous);
        } else {
            terminals.extend([[*first, *next], [*last, *previous]]);
        }
    }
    Ok(terminals)
}

fn touches_connector(group: &RegionGroup<'_>, a: Point, b: Point, work: &mut usize) -> Result<bool, PaintError> {
    let span = combined_bounds((a, a), (b, b));
    if overlaps_bounds(group.bounds, span, EPSILON) {
        for entry in &group.entries {
            *work = work.checked_sub(1).ok_or(PaintError::Complexity)?;
            if overlaps_bounds(entry.bounds, span, EPSILON) {
                for [c, d] in entry.segments() {
                    *work = work.checked_sub(1).ok_or(PaintError::Complexity)?;
                    if cuts(a, b, c, d).next().is_some() || on_edge(c, a, b) || on_edge(d, a, b) || on_edge(a, c, d) || on_edge(b, c, d) {
                        return Ok(true);
                    }
                }
            }
        }
    }
    Ok(false)
}

fn first_local_contact(
    group: &RegionGroup<'_>,
    origin: Point,
    tip: Point,
    limit: f64,
    work: &mut usize,
) -> Result<Option<Point>, PaintError> {
    let span = combined_bounds((origin, origin), (tip, tip));
    let mut first = None::<f64>;
    for entry in &group.entries {
        *work = work.checked_sub(1).ok_or(PaintError::Complexity)?;
        if overlaps_bounds(entry.bounds, span, EPSILON) {
            for [a, b] in entry.segments() {
                *work = work.checked_sub(1).ok_or(PaintError::Complexity)?;
                for t in cuts(origin, tip, a, b).filter(|t| *t * limit > EPSILON) {
                    first = Some(first.map_or(t, |old| old.min(t)));
                }
            }
        }
    }
    Ok(first.map(|t| interpolate(origin, tip, t)))
}

// None means the groups have a direct dependency. Otherwise keep spans with
// possible contacts in this group, for crossing checks against the other one.
fn connector_spans(
    group: &RegionGroup<'_>,
    other: &RegionGroup<'_>,
    limit: f64,
    work: &mut usize,
) -> Result<Option<Vec<[Point; 2]>>, PaintError> {
    let mut spans = Vec::new();
    let reach = limit + EPSILON;
    for (index, &[origin, inside]) in group.terminals.iter().enumerate() {
        *work = work.checked_sub(1).ok_or(PaintError::Complexity)?;
        if !in_bounds(origin, other.bounds, 2. * reach) {
            continue;
        }
        if in_bounds(origin, other.bounds, reach) {
            for &[end, _] in &other.terminals {
                *work = work.checked_sub(1).ok_or(PaintError::Complexity)?;
                if dist2(origin, end) <= reach * reach {
                    return Ok(None);
                }
            }
        }
        let tip = ray_tip(origin, inside, limit);
        let ray_bounds = combined_bounds((origin, origin), (tip, tip));
        if overlaps_bounds(ray_bounds, other.bounds, reach) {
            let contact = first_local_contact(group, origin, tip, limit, work)?;
            if touches_connector(other, origin, contact.unwrap_or(tip), work)? {
                return Ok(None);
            }
            if let Some(contact) = contact {
                spans.push([origin, contact]);
            }
        }
        // Another group can obstruct a pair or cross its bridge even if its
        // own terminals cannot pair with either endpoint.
        for &[end, _] in group.terminals.iter().skip(index + 1) {
            *work = work.checked_sub(1).ok_or(PaintError::Complexity)?;
            let bounds = combined_bounds((origin, origin), (end, end));
            if end != origin && dist2(origin, end) <= reach * reach && overlaps_bounds(bounds, other.bounds, reach) {
                if touches_connector(other, origin, end, work)? {
                    return Ok(None);
                }
                spans.push([origin, end]);
            }
        }
    }
    Ok(Some(spans))
}

fn connector_dependency(a: &RegionGroup<'_>, b: &RegionGroup<'_>, limit: f64, work: &mut usize) -> Result<bool, PaintError> {
    let Some(left) = connector_spans(a, b, limit, work)? else {
        return Ok(true);
    };
    let Some(right) = connector_spans(b, a, limit, work)? else {
        return Ok(true);
    };
    for [a, b] in left {
        for &[c, d] in &right {
            *work = work.checked_sub(1).ok_or(PaintError::Complexity)?;
            if cuts(a, b, c, d).next().is_some() {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn groups_depend(a: &RegionGroup<'_>, b: &RegionGroup<'_>, limit: f64, work: &mut usize) -> Result<bool, PaintError> {
    let containment_reach = if a.terminals.is_empty() && b.terminals.is_empty() {
        EPSILON
    } else {
        limit.max(EPSILON)
    };
    if overlaps_bounds(a.bounds, b.bounds, EPSILON)
        && !clear_corridor(&a.entries, b.bounds, containment_reach, work)?
        && !clear_corridor(&b.entries, a.bounds, containment_reach, work)?
    {
        return Ok(true);
    }
    if limit == 0. {
        return Ok(false);
    }
    connector_dependency(a, b, limit, work)
}

#[derive(Clone, Copy)]
enum RegionFocus<'a> {
    Point(Point),
    Area(&'a [Point], Bounds),
    Validation(&'a [Bounds]),
}

impl RegionFocus<'_> {
    fn reaches(self, bounds: Bounds) -> bool {
        match self {
            Self::Point(p) => in_bounds(p, bounds, EPSILON),
            Self::Area(area, window) => overlaps_bounds(window, bounds, EPSILON) && area_reaches_bounds(area, bounds),
            Self::Validation(windows) => windows.iter().any(|&window| overlaps_bounds(window, bounds, EPSILON)),
        }
    }

    fn admits(self, group: &RegionGroup<'_>, reach: f64, work: &mut usize) -> Result<bool, PaintError> {
        if !self.reaches(group.bounds) {
            return Ok(false);
        }
        if let Self::Point(p) = self {
            return clear_corridor(&group.entries, (p, p), reach, work).map(|clear| !clear);
        }
        // A wholly contained face or a face equivalent to a stored boundary
        // must have supporting geometry in the gesture or validation window.
        for entry in &group.entries {
            if matches!(entry.input, RegionInput::Anchor(_)) {
                *work = work.checked_sub(1).ok_or(PaintError::Complexity)?;
                if self.reaches(entry.bounds) {
                    return Ok(true);
                }
            }
            for [a, b] in entry.segments() {
                *work = work.checked_sub(1).ok_or(PaintError::Complexity)?;
                let bounds = combined_bounds((a, a), (b, b));
                let contact = match self {
                    Self::Area(area, window) => {
                        overlaps_bounds(bounds, window, EPSILON)
                            && (locate(a, area) >= 0
                                || locate(b, area) >= 0
                                || pairs(area).any(|(&c, &d)| cuts(a, b, c, d).next().is_some()))
                    }
                    Self::Validation(windows) => windows.iter().any(|&window| {
                        overlaps_bounds(bounds, window, EPSILON)
                            && (in_bounds(a, window, EPSILON)
                                || in_bounds(b, window, EPSILON)
                                || pairs(&bounds_corners(window)).any(|(&c, &d)| cuts(a, b, c, d).next().is_some()))
                    }),
                    Self::Point(_) => false,
                };
                if contact {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

fn clear_corridor(entries: &[RegionEntry<'_>], bounds: Bounds, reach: f64, work: &mut usize) -> Result<bool, PaintError> {
    let ([left, bottom], [right, top]) = bounds;
    let mut open = [true; 4];
    for ([x0, y0], [x1, y1]) in entries.iter().flat_map(RegionEntry::influences) {
        *work = work.checked_sub(1).ok_or(PaintError::Complexity)?;
        if y0 <= top + reach && y1 >= bottom - reach {
            open[0] &= x1 < left - reach;
            open[1] &= x0 > right + reach;
        }
        if x0 <= right + reach && x1 >= left - reach {
            open[2] &= y1 < bottom - reach;
            open[3] &= y0 > top + reach;
        }
        if open == [false; 4] {
            return clear_angular_corridor(entries, bounds, reach, work);
        }
    }
    Ok(open.into_iter().any(|direction| direction))
}

// Sweep the ray directions obstructed by each obstacle. Expanding each
// segment by the query rectangle and the reach allows the same exterior
// proof for a point, a whole group, and stored anchors with tolerance.
fn clear_angular_corridor(entries: &[RegionEntry<'_>], (low, high): Bounds, reach: f64, work: &mut usize) -> Result<bool, PaintError> {
    let low = low.map(|v| v - reach);
    let high = high.map(|v| v + reach);
    let [c, d, e, f] = bounds_corners((low, high));
    let mut shadows = Vec::new();
    for entry in entries {
        *work = work.checked_sub(1).ok_or(PaintError::Complexity)?;
        if matches!(entry.input, RegionInput::Anchor(_)) {
            let (a, b) = entry.bounds;
            if !add_shadow(bounds_corners((sub(a, high), sub(b, low))), &mut shadows) {
                return Ok(false);
            }
        }
        for [a, b] in entry.segments() {
            *work = work.checked_sub(1).ok_or(PaintError::Complexity)?;
            if !add_shadow(
                [
                    sub(a, c),
                    sub(a, d),
                    sub(a, e),
                    sub(a, f),
                    sub(b, c),
                    sub(b, d),
                    sub(b, e),
                    sub(b, f),
                ],
                &mut shadows,
            ) {
                return Ok(false);
            }
        }
    }
    let sort_work = shadows.len().saturating_mul(shadows.len().max(1).ilog2() as usize + 1);
    *work = work.checked_sub(sort_work).ok_or(PaintError::Complexity)?;
    shadows.sort_unstable_by(|(a, _), (b, _)| a.total_cmp(b));
    let mut covered = 0.0f64;
    for (start, end) in shadows {
        if start > covered + EPSILON {
            return Ok(true);
        }
        covered = covered.max(end);
    }
    Ok(covered < std::f64::consts::TAU - EPSILON)
}

fn add_shadow<const N: usize>(points: [Point; N], shadows: &mut Vec<(f64, f64)>) -> bool {
    use std::f64::consts::{PI, TAU};

    if points.iter().any(|p| !p.iter().all(|v| v.is_finite()) || *p == [0.; 2]) {
        return false;
    }
    let mut angles = points.map(|[x, y]| y.atan2(x).rem_euclid(TAU));
    angles.sort_unstable_by(f64::total_cmp);
    let (Some(&first), Some(&last)) = (angles.first(), angles.last()) else {
        return false;
    };
    let mut widest = first + TAU - last;
    let mut interior_gap = None;
    for (&a, &b) in angles.iter().zip(angles.iter().skip(1)) {
        if b - a > widest {
            widest = b - a;
            interior_gap = Some((a, b));
        }
    }
    // A convex obstacle containing or touching the origin cannot be
    // confined to an open half-plane. Keep it as a dependency.
    if widest <= PI + EPSILON {
        return false;
    }
    if let Some((a, b)) = interior_gap {
        shadows.extend([(0., a), (b, TAU)]);
    } else {
        shadows.push((first, last));
    }
    true
}

struct BoundsIndex {
    bounds: Bounds,
    branch: BoundsBranch,
}

enum BoundsBranch {
    Leaf(usize),
    Split(Box<BoundsIndex>, Box<BoundsIndex>),
}

impl BoundsIndex {
    fn build(entries: &mut [(usize, Bounds)], work: &mut usize) -> Result<Self, PaintError> {
        *work = work.checked_sub(entries.len()).ok_or(PaintError::Complexity)?;
        if let [(index, bounds)] = entries {
            return Ok(Self {
                bounds: *bounds,
                branch: BoundsBranch::Leaf(*index),
            });
        }
        let bounds = entries
            .iter()
            .map(|(_, bounds)| *bounds)
            .reduce(combined_bounds)
            .ok_or(PaintError::InvalidGeometry)?;
        let ([left, bottom], [right, top]) = bounds;
        let centre = |([x0, y0], [x1, y1]): Bounds| {
            if right - left >= top - bottom {
                x0.midpoint(x1)
            } else {
                y0.midpoint(y1)
            }
        };
        let mid = entries.len() / 2;
        entries.select_nth_unstable_by(mid, |(i, a), (j, b)| centre(*a).total_cmp(&centre(*b)).then(i.cmp(j)));
        let (first, second) = entries.split_at_mut(mid);
        Ok(Self {
            bounds,
            branch: BoundsBranch::Split(Box::new(Self::build(first, work)?), Box::new(Self::build(second, work)?)),
        })
    }

    fn overlaps(&self, bounds: Bounds, reach: f64, matches: &mut Vec<usize>, work: &mut usize) -> Result<(), PaintError> {
        *work = work.checked_sub(1).ok_or(PaintError::Complexity)?;
        if overlaps_bounds(bounds, self.bounds, reach) {
            match &self.branch {
                BoundsBranch::Leaf(index) => matches.push(*index),
                BoundsBranch::Split(first, second) => {
                    first.overlaps(bounds, reach, matches, work)?;
                    second.overlaps(bounds, reach, matches, work)?;
                }
            }
        }
        Ok(())
    }
}

fn merge_overlapping_groups<'a>(
    mut groups: Vec<RegionGroup<'a>>,
    limit: f64,
    work: &mut usize,
) -> Result<Vec<RegionGroup<'a>>, PaintError> {
    loop {
        if groups.len() < 2 {
            return Ok(groups);
        }
        let count = groups.len();
        let mut bounds: Vec<_> = groups.iter().enumerate().map(|(index, group)| (index, group.bounds)).collect();
        let index = BoundsIndex::build(&mut bounds, work)?;
        let mut pending: Vec<_> = groups.into_iter().map(Some).collect();
        groups = Vec::new();
        let mut matches = Vec::new();
        for i in 0..count {
            let Some(mut group) = pending.get_mut(i).and_then(Option::take) else {
                continue;
            };
            matches.clear();
            index.overlaps(group.bounds, 2. * limit + EPSILON, &mut matches, work)?;
            matches.sort_unstable();
            for &other in &matches {
                let Some(slot) = pending.get_mut(other) else { continue };
                if let Some(neighbour) = slot.as_ref()
                    && groups_depend(&group, neighbour, limit, work)?
                    && let Some(neighbour) = slot.take()
                {
                    group.bounds = combined_bounds(group.bounds, neighbour.bounds);
                    group.entries.extend(neighbour.entries);
                    group.terminals.extend(neighbour.terminals);
                }
            }
            groups.push(group);
        }
        if groups.len() == count {
            return Ok(groups);
        }
        // A merged envelope can uncover a nested or crossing dependency.
        // Re-index that envelope before declaring the partition complete.
    }
}

// A spanning boundary, its nested outlines, and anything that can intersect
// or join it must reach the same graph. Treat whole stroke and anchor envelopes
// as conservative influences. Separate them only across empty space.
fn region_groups<'a>(
    strokes: &'a [StoredStroke],
    anchors: &'a [BridgeAnchor],
    focus: RegionFocus<'_>,
    limit: f64,
) -> Result<Vec<RegionGroup<'a>>, PaintError> {
    let reach = 2. * limit + EPSILON;
    let mut entries = Vec::new();
    for stroke in strokes.iter().filter(|s| s.rgba[3] != 0 && s.points.len() > 1) {
        let bounds = stroke
            .points
            .iter()
            .map(|&p| p.map(f64::from))
            .map(|p| (p, p))
            .reduce(combined_bounds);
        if let Some(bounds) = bounds {
            entries.push(RegionEntry {
                bounds,
                input: RegionInput::Stroke(stroke),
            });
        }
    }
    for anchor in anchors {
        let [a, b] = anchor.endpoints;
        let (low, high) = combined_bounds((a, a), (b, b));
        let tolerance = anchor.tolerance.max(EPSILON);
        let bounds = (low.map(|v| v - tolerance), high.map(|v| v + tolerance));
        entries.push(RegionEntry {
            bounds,
            input: RegionInput::Anchor(anchor),
        });
    }

    let mut pending = vec![entries];
    let mut regions = Vec::new();
    let mut work = 4_000_000usize;
    'partition: while let Some(mut entries) = pending.pop() {
        let Some(bounds) = entries.iter().map(|entry| entry.bounds).reduce(combined_bounds) else {
            continue;
        };
        if !focus.reaches(bounds) {
            continue;
        }
        // Fast split for separated artwork. An axis gap must exceed the
        // maximum distance between potentially competing bridge origins.
        let axes: [fn(Point) -> f64; 2] = [|[x, _]| x, |[_, y]| y];
        for coordinate in axes {
            work = work.checked_sub(entries.len()).ok_or(PaintError::Complexity)?;
            entries.sort_unstable_by(|a, b| coordinate(a.bounds.0).total_cmp(&coordinate(b.bounds.0)));
            let mut frontier = f64::NEG_INFINITY;
            let mut breaks = Vec::new();
            for (index, entry) in entries.iter().enumerate() {
                if index != 0 && coordinate(entry.bounds.0) > frontier + reach {
                    breaks.push(index);
                }
                frontier = frontier.max(coordinate(entry.bounds.1));
            }
            if !breaks.is_empty() {
                for index in breaks.into_iter().rev() {
                    pending.push(entries.split_off(index));
                }
                pending.push(entries);
                continue 'partition;
            }
        }

        let mut groups = Vec::with_capacity(entries.len());
        for entry in entries {
            let terminals = if limit > 0. {
                possible_terminals(entry, &mut work)?
            } else {
                Vec::new()
            };
            groups.push(RegionGroup {
                bounds: entry.bounds,
                entries: vec![entry],
                terminals,
            });
        }
        for group in merge_overlapping_groups(groups, limit, &mut work)? {
            if focus.admits(&group, limit.max(EPSILON), &mut work)? {
                regions.push(group);
            }
        }
    }
    Ok(regions)
}

fn detect_regions(
    strokes: &[StoredStroke],
    threshold: f64,
    anchors: &[BridgeAnchor],
    focus: RegionFocus<'_>,
    click: Option<Point>,
    explain: bool,
) -> Result<(Vec<Face>, PaintError), PaintError> {
    let mut faces = Vec::new();
    let mut reason = PaintError::Exterior;
    let mut segments_left = MAX_SEGMENTS;
    let mut triangles_left = MAX_TRIANGLES;
    let mut budget = GraphBudget {
        edges: MAX_EDGES,
        connector_checks: MAX_CONNECTOR_CHECKS,
    };
    for group in region_groups(strokes, anchors, focus, threshold)? {
        let mut local_strokes = Vec::new();
        let mut local_anchors = Vec::new();
        for entry in group.entries {
            match entry.input {
                RegionInput::Stroke(stroke) => local_strokes.push(stroke),
                RegionInput::Anchor(anchor) => local_anchors.push(anchor),
            }
        }
        local_strokes.sort_unstable_by_key(|stroke| stroke.id);
        let segments = stroke_segments(local_strokes)?;
        segments_left = segments_left.checked_sub(segments.len()).ok_or(PaintError::Complexity)?;
        let (found, feedback) = detect_at_limit(&segments, threshold, &local_anchors, click, explain, &mut budget)?;
        if feedback != PaintError::Exterior {
            reason = feedback;
        }
        for face in found {
            triangles_left = triangles_left.checked_sub(face.triangles.len()).ok_or(PaintError::Complexity)?;
            faces.push(face);
        }
    }
    Ok((faces, reason))
}

pub(crate) fn revalidate(strokes: &[StoredStroke], anchors: &[BridgeAnchor], expected: &[Bounds]) -> Result<Vec<Face>, PaintError> {
    detect_regions(strokes, 0., anchors, RegionFocus::Validation(expected), None, false).map(|(faces, _)| faces)
}

pub(crate) fn detect(strokes: &[StoredStroke], gap: GapTolerance, target: &Query) -> Result<(Vec<Face>, PaintError), PaintError> {
    let threshold = gap.scene_limit();
    let (focus, click) = match target {
        Query::Point(p) => (RegionFocus::Point(*p), Some(*p)),
        Query::Area(ring, bounds) => (RegionFocus::Area(ring, *bounds), None),
    };
    if let Some(p) = click
        && threshold > 0.
    {
        let (exact, reason) = detect_regions(strokes, 0., &[], focus, click, false)?;
        if reason == PaintError::OnBoundary || exact.iter().any(|face| face.locate(p) >= 0) {
            return Ok((exact, reason));
        }
    }
    let (faces, reason) = detect_regions(strokes, threshold, &[], focus, click, true)?;
    // Several openings may need to close together. A probe uses the same
    // acceptance rules, and its faces are used only to explain the miss.
    let wider = if let Some(click) = click
        && reason == PaintError::Exterior
        && !faces.iter().any(|face| face.locate(click) >= 0)
        && [
            GapTolerance::Small.scene_limit(),
            GapTolerance::Medium.scene_limit(),
            GapTolerance::Large.scene_limit(),
            GapTolerance::Large.scene_limit() * 2.0,
        ]
        .into_iter()
        .filter(|&limit| limit > threshold)
        .any(|limit| {
            detect_regions(strokes, limit, &[], focus, None, false).is_ok_and(|(possible, _)| {
                possible
                    .iter()
                    .any(|face| face.locate(click) > 0 && face.bridges.iter().any(|&[a, b]| dist2(a, b) > threshold * threshold))
            })
        }) {
        if gap == GapTolerance::None {
            PaintError::OpenBoundary
        } else {
            PaintError::ExcessiveGap
        }
    } else {
        reason
    };
    let reason = if wider == PaintError::ExcessiveGap && gap == GapTolerance::Large {
        PaintError::GapBeyondMaximum
    } else {
        wider
    };
    Ok((faces, reason))
}

struct GraphBudget {
    edges: usize,
    connector_checks: usize,
}

fn detect_at_limit(
    segments: &[Segment],
    threshold: f64,
    anchors: &[&BridgeAnchor],
    click: Option<Point>,
    explain: bool,
    budget: &mut GraphBudget,
) -> Result<(Vec<Face>, PaintError), PaintError> {
    let graph = Graph::build(segments)?;
    budget.edges = budget.edges.checked_sub(graph.edges.len()).ok_or(PaintError::Complexity)?;
    let exact = graph.faces()?;
    if let Some(click) = click {
        if segments.iter().any(|s| on_edge(click, s.a, s.b)) {
            return Ok((exact, PaintError::OnBoundary));
        }
        if exact.iter().any(|face| face.locate(click) > 0) {
            return Ok((exact, PaintError::Exterior));
        }
    }
    if threshold == 0.0 && anchors.is_empty() && !explain {
        return Ok((exact, PaintError::Exterior));
    }
    let neighbours = graph.neighbours();
    let mut ends: Vec<_> = neighbours
        .iter()
        .filter(|(_, links)| links.len() == 1)
        .filter_map(|(&index, _)| graph.points.get(index).copied())
        .collect();
    let mut local_recovery = false;
    let candidates = if threshold > 0.0 && !ends.is_empty() {
        match unique_bridge_candidates(&ends, segments, threshold, &mut budget.connector_checks) {
            Err(PaintError::Complexity) if click.is_some() => {
                let (_, bounds) = component_bounds(&graph);
                let local: Vec<_> = bounds
                    .into_iter()
                    .filter(|&bounds| click.is_some_and(|p| in_bounds(p, bounds, 0.0)))
                    .collect();
                if local.is_empty() {
                    return Err(PaintError::Complexity);
                }
                // A bridge crossing a local connector reaches at most one
                // limit beyond its component. Allow two more limits to check
                // its endpoint partners and whether those partners compete.
                ends.retain(|&end| local.iter().any(|&bounds| in_bounds(end, bounds, 3.0 * threshold)));
                local_recovery = true;
                let mut retry_budget = MAX_CONNECTOR_CHECKS;
                unique_bridge_candidates(&ends, segments, threshold, &mut retry_budget)?
            }
            other => other?,
        }
    } else {
        Vec::new()
    };
    let mut bridges = Vec::new();
    for anchor in anchors {
        let [a, b] = anchor.endpoints;
        if let (Some(a), Some(b)) = (
            anchored_contact(a, anchor.tolerance, &ends, segments),
            anchored_contact(b, anchor.tolerance, &ends, segments),
        ) && (ends.contains(&a) || ends.contains(&b))
            && safe_contact_bridge(a, b, segments)
            && !bridges.iter().any(|s: &Segment| (s.a == a && s.b == b) || (s.a == b && s.b == a))
        {
            bridges.push(Segment { a, b, owner: None });
        }
    }
    if threshold > 0.0 && !ends.is_empty() {
        for (i, choices) in candidates.iter().enumerate() {
            if let [j] = choices.as_slice()
                && i < *j
                && candidates.get(*j).is_some_and(|back| back.as_slice() == [i])
                && let (Some(&a), Some(&b)) = (ends.get(i), ends.get(*j))
            {
                bridges.push(Segment { a, b, owner: None });
            } else if choices.is_empty()
                && let Some(&a) = ends.get(i)
                && let Some(vertex) = graph.points.iter().position(|&point| point == a)
                && let Some(&inside) = neighbours
                    .get(&vertex)
                    .and_then(|links| links.first())
                    .and_then(|&index| graph.points.get(index))
                && let Some(b) = extend_to_side(a, inside, threshold, segments)
                && !ends.contains(&b)
                && safe_contact_bridge(a, b, segments)
            {
                bridges.push(Segment { a, b, owner: None });
            }
        }
    }
    bridges.dedup_by(|a, b| (a.a == b.a && a.b == b.b) || (a.a == b.b && a.b == b.a));
    let mut safe = Vec::new();
    for (i, &s) in bridges.iter().enumerate() {
        if bridges
            .iter()
            .enumerate()
            .all(|(j, t)| i == j || cuts(s.a, s.b, t.a, t.b).next().is_none())
        {
            safe.push(s);
        }
    }
    let mut result = exact;
    // Multiple ordinary side proposals can each bound the same point on
    // their own. Partitioning away remote artwork must not turn that
    // competition into an automatic choice between the resulting faces.
    let probe = click
        .filter(|_| local_recovery || safe.iter().filter(|s| !ends.contains(&s.b)).take(2).count() == 2)
        .map(|p| unique_clicked_closure(&graph, &ends, segments, &result, &safe, threshold, p));
    if matches!(probe, Some(Err(PaintError::AmbiguousGap))) {
        return Ok((result, PaintError::AmbiguousGap));
    }
    if local_recovery {
        let face = probe.ok_or(PaintError::Complexity)??.ok_or(PaintError::Complexity)?;
        result.push(face);
        return Ok((result, PaintError::Exterior));
    }
    let mut bridged = None;
    if !safe.is_empty() {
        let joined = bridged.insert(graph.clone());
        for join in &safe {
            let a = joined.contact(join.a)?;
            let b = joined.contact(join.b)?;
            if a != b {
                if joined.edges.len() >= MAX_EDGES {
                    return Err(PaintError::Complexity);
                }
                joined.edges.entry(edge(a, b)).or_default();
            }
        }
        for face in joined.faces()? {
            if !face.bridges.is_empty() && !result.iter().any(|old| old.overlaps(&face)) {
                result.push(face);
            }
        }
    }
    let reason = match click {
        Some(p) if !ends.is_empty() && !result.iter().any(|face| face.locate(p) >= 0) => {
            if threshold > 0.0
                && let Ok(Some(face)) =
                    probe.unwrap_or_else(|| unique_clicked_closure(&graph, &ends, segments, &result, &safe, threshold, p))
                && !result.iter().any(|old| old.overlaps(&face))
            {
                result.push(face);
                return Ok((result, PaintError::Exterior));
            }
            diagnose_miss(
                bridged.as_ref().unwrap_or(&graph),
                &ends,
                segments,
                &candidates,
                &bridges,
                threshold,
                p,
            )
        }
        _ => PaintError::Exterior,
    };
    Ok((result, reason))
}

// A nearby dangling end can compete by distance without being able to
// enclose the click. Accept a single bridge only after proving that it
// closes the requested region and ruling out other one-bridge closures.
fn unique_clicked_closure(
    graph: &Graph,
    ends: &[Point],
    segments: &[Segment],
    existing: &[Face],
    accepted: &[Segment],
    limit: f64,
    click: Point,
) -> Result<Option<Face>, PaintError> {
    if graph.edges.len() >= MAX_EDGES {
        return Err(PaintError::Complexity);
    }
    // Closing disconnected components with one edge cannot create a cycle.
    // A distant component cannot enclose the click, so it spends no probe budget.
    let (components, bounds) = component_bounds(graph);
    let local: Vec<_> = ends
        .iter()
        .filter_map(|&point| {
            let vertex = graph.points.iter().position(|&other| other == point)?;
            let component = *components.get(&vertex)?;
            let &(low, high) = bounds.get(component)?;
            in_bounds(click, (low, high), 0.0).then_some((vertex, point, component))
        })
        .collect();
    let endpoint_pairs = local.iter().enumerate().flat_map(|(index, &(from, a, component))| {
        local.iter().skip(index + 1).filter_map(move |&(to, b, other_component)| {
            (component == other_component && dist2(a, b) <= limit * limit).then_some((from, a, b, Some(to)))
        })
    });
    // Reuse the ordinary directional first-contact candidates. They have
    // already passed contact and proposed-join conflict checks.
    let side_contacts = accepted.iter().filter(|s| !ends.contains(&s.b)).filter_map(|s| {
        let &(from, _, _) = local.iter().find(|&&(_, point, _)| s.a == point)?;
        Some((from, s.a, s.b, None))
    });
    let mut closure = None;
    for (index, (from, a, b, endpoint)) in endpoint_pairs.chain(side_contacts).enumerate() {
        if index >= 8 {
            return Err(PaintError::Complexity);
        }
        if endpoint.is_some()
            && (!safe_bridge(a, b, segments)
                || accepted
                    .iter()
                    .any(|s| !((a == s.a && b == s.b) || (a == s.b && b == s.a)) && cuts(a, b, s.a, s.b).next().is_some()))
        {
            continue;
        }
        let mut probe = graph.clone();
        let to = match endpoint {
            Some(to) => to,
            None => probe.contact(b)?,
        };
        if from == to || probe.edges.len() >= MAX_EDGES || probe.edges.insert(edge(from, to), BTreeSet::new()).is_some() {
            continue;
        }
        for face in probe.faces()? {
            if face.bridges.len() == 1 && face.locate(click) > 0 && !existing.iter().any(|old| old.overlaps(&face)) {
                if closure.is_some() {
                    return Err(PaintError::AmbiguousGap);
                }
                closure = Some(face);
            }
        }
    }
    Ok(closure)
}

fn area_outline(points: &[[f32; 2]]) -> Result<Vec<Point>, PaintError> {
    if points.len() > MAX_GESTURE_POINTS {
        return Err(PaintError::Complexity);
    }
    let mut ring = points.iter().copied().map(point).collect::<Result<Vec<_>, _>>()?;
    ring.dedup();
    if ring.first() == ring.last() {
        ring.pop();
    }
    if ring.len() < 3 || pairs(&ring).map(|(&a, &b)| cross(a, b)).sum::<f64>() == 0.0 {
        return Err(PaintError::InvalidGeometry);
    }
    if !simple_ring(&ring) {
        return Err(PaintError::InvalidGeometry);
    }
    Ok(ring)
}

fn edge_inside(a: Point, b: Point, ring: &[Point]) -> bool {
    let mut splits = vec![0.0, 1.0];
    splits.extend(pairs(ring).flat_map(|(&c, &d)| cuts(a, b, c, d)));
    splits.sort_by(f64::total_cmp);
    locate(a, ring) >= 0
        && locate(b, ring) >= 0
        && splits
            .iter()
            .zip(splits.iter().skip(1))
            .all(|(&s, &t)| locate(interpolate(a, b, s.midpoint(t)), ring) >= 0)
}

impl Face {
    pub(crate) fn bounds(&self) -> Option<Bounds> {
        self.rings.first()?.iter().map(|&p| (p, p)).reduce(combined_bounds)
    }

    pub fn gap_bridges(&self) -> impl ExactSizeIterator<Item = [[f32; 2]; 2]> + '_ {
        self.bridges
            .iter()
            .map(|points| points.map(|point| point.map(|value| value as f32)))
    }

    pub fn boundary_strokes(&self) -> impl Iterator<Item = StrokeId> + Clone + '_ {
        self.strokes.iter().copied()
    }

    pub(crate) fn affected_by(&self, id: StrokeId, points: &[[f32; 2]]) -> bool {
        if self.strokes.contains(&id) {
            return true;
        }
        let Some(([left, bottom], [right, top])) = self.bounds() else {
            return false;
        };
        points.iter().zip(points.iter().skip(1)).any(|(&a, &b)| {
            let (a, b) = (a.map(f64::from), b.map(f64::from));
            a != b
                && a[0].min(b[0]) <= right + EPSILON
                && a[0].max(b[0]) >= left - EPSILON
                && a[1].min(b[1]) <= top + EPSILON
                && a[1].max(b[1]) >= bottom - EPSILON
                && (self.locate(a) >= 0
                    || self.locate(b) >= 0
                    || self
                        .rings
                        .iter()
                        .flat_map(|ring| pairs(ring))
                        .any(|(&c, &d)| cuts(a, b, c, d).next().is_some()))
        })
    }

    fn locate(&self, p: Point) -> i8 {
        let Some((outer, holes)) = self.rings.split_first() else {
            return -1;
        };
        let inside = locate(p, outer);
        if inside <= 0 {
            return inside;
        }
        for hole in holes {
            match locate(p, hole) {
                0 => return 0,
                1 => return -1,
                _ => {}
            }
        }
        1
    }

    pub(crate) fn enclosed(&self, target: &Query, budget: &mut usize) -> Result<bool, PaintError> {
        match target {
            Query::Point(p) => match self.locate(*p) {
                0 => Err(PaintError::OnBoundary),
                1 => Ok(true),
                _ => Ok(false),
            },
            Query::Area(ring, bounds) => {
                let Some(outer) = self.rings.first() else { return Ok(false) };
                let Some((low, high)) = self.bounds() else { return Ok(false) };
                if !in_bounds(low, *bounds, EPSILON) || !in_bounds(high, *bounds, EPSILON) {
                    return Ok(false);
                }
                // Each boundary edge can be split once per gesture segment and each
                // resulting interval can require a complete containment query.
                let work = outer.len().saturating_mul(ring.len()).saturating_mul(ring.len() + 2);
                *budget = budget.checked_sub(work).ok_or(PaintError::Complexity)?;
                Ok(pairs(outer).all(|(&a, &b)| edge_inside(a, b, ring)))
            }
        }
    }

    pub(crate) fn equivalent(&self, other: &Self, tolerance: f64) -> bool {
        let covers = |ring: &[Point], p| {
            pairs(ring).any(|(&a, &b)| {
                if tolerance == 0.0 {
                    return on_edge(p, a, b);
                }
                let d = sub(b, a);
                let length = dot(d, d);
                let nearest = if length == 0.0 {
                    a
                } else {
                    interpolate(a, b, (dot(sub(p, a), d) / length).clamp(0.0, 1.0))
                };
                dist2(nearest, p) <= tolerance.powi(2)
            })
        };
        self.rings.len() == other.rings.len()
            && self.rings.iter().all(|a| {
                let mut matches = other
                    .rings
                    .iter()
                    .filter(|b| a.iter().all(|&p| covers(b, p)) && b.iter().all(|&p| covers(a, p)));
                matches.next().is_some() && matches.next().is_none()
            })
    }

    pub(crate) fn overlaps(&self, other: &Self) -> bool {
        if !self
            .bounds()
            .zip(other.bounds())
            .is_some_and(|(a, b)| overlaps_bounds(a, b, EPSILON))
        {
            return false;
        }
        let includes_triangle_center = |outer: &Self, inner: &Self| {
            inner.triangles.iter().any(|&[a, b, c]| {
                let center = std::array::from_fn(|i| {
                    let [a, b, c] = [a, b, c].map(|p| p.get(i).copied().unwrap_or_default());
                    (f64::from(a) + f64::from(b) + f64::from(c)) / 3.0
                });
                outer.locate(center) > 0
            })
        };
        includes_triangle_center(self, other)
            || includes_triangle_center(other, self)
            || self.rings.iter().flat_map(|ring| pairs(ring)).any(|(&a, &b)| {
                other.rings.iter().flat_map(|ring| pairs(ring)).any(|(&c, &d)| {
                    cross(sub(b, a), sub(d, c)) != 0.0
                        && cuts(a, b, c, d).any(|t| 0.0 < t && t < 1.0)
                        && cuts(c, d, a, b).any(|t| 0.0 < t && t < 1.0)
                })
            })
    }

    pub(crate) fn mapped(&self, map: impl Fn([f32; 2]) -> [f32; 2]) -> Self {
        let mut face = self.clone();
        for p in face.rings.iter_mut().flatten() {
            *p = map(p.map(|v| v as f32)).map(f64::from);
        }
        for p in face.triangles.iter_mut().flatten() {
            *p = map(*p);
        }
        for p in face.bridges.iter_mut().flatten() {
            *p = map(p.map(|v| v as f32)).map(f64::from);
        }
        face
    }
}

#[cfg(test)]
mod rejection_tests {
    use super::*;
    use crate::scene::{DrawingId, PrototypeScene, SceneCommand, Stroke};

    #[test]
    fn directional_contacts_can_compete_even_when_origins_cannot_pair() {
        let mut scene = PrototypeScene::empty(1);
        let layer = scene
            .apply(SceneCommand::CreateVectorLayer {
                name: "Drawing".into(),
                above: None,
            })
            .unwrap()
            .created
            .unwrap();
        let drawing = DrawingId(1);
        let target = |bottom, top| vec![[-0.5, bottom], [0.5, bottom], [0.5, top], [-0.5, top], [-0.5, bottom]];
        for (target, crosses) in [(target(1., 2.), true), (target(-2., -1.), false)] {
            let strokes = [
                vec![[-11., 0.], [-10., 0.]],
                vec![[1., -1.], [2., -1.], [2., 1.], [1., 1.], [1., -1.]],
                vec![[0., -11.], [0., -10.]],
                target,
            ];
            scene.demo_expose(
                layer,
                0..1,
                drawing,
                strokes
                    .into_iter()
                    .map(|points| Stroke {
                        points,
                        width: 1.,
                        rgba: [0, 0, 0, 255],
                    })
                    .collect(),
            );
            let strokes = &scene.layer(layer).unwrap().drawings[&drawing];
            let mut work = 10_000;
            let groups: Vec<_> = strokes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|group| {
                    let entries: Vec<_> = group
                        .iter()
                        .map(|stroke| RegionEntry {
                            bounds: stroke
                                .points
                                .iter()
                                .map(|p| p.map(f64::from))
                                .map(|p| (p, p))
                                .reduce(combined_bounds)
                                .unwrap(),
                            input: RegionInput::Stroke(stroke),
                        })
                        .collect();
                    let terminals = entries
                        .iter()
                        .flat_map(|&entry| possible_terminals(entry, &mut work).unwrap())
                        .collect();
                    RegionGroup {
                        bounds: entries.iter().map(|entry| entry.bounds).reduce(combined_bounds).unwrap(),
                        entries,
                        terminals,
                    }
                })
                .collect();
            let [a, b] = groups.as_slice() else {
                panic!("expected two stroke groups")
            };
            assert_eq!(connector_dependency(a, b, 12., &mut work), Ok(crosses));
            assert_eq!(connector_dependency(b, a, 12., &mut work), Ok(crosses));
        }
    }

    #[test]
    fn a_hypothetical_face_without_conflict_evidence_is_not_an_ambiguity() {
        let mut scene = PrototypeScene::empty(1);
        let layer = scene
            .apply(SceneCommand::CreateVectorLayer {
                name: "Drawing".into(),
                above: None,
            })
            .unwrap()
            .created
            .unwrap();
        let drawing = DrawingId(1);
        scene.demo_expose(
            layer,
            0..1,
            drawing,
            vec![Stroke {
                points: vec![[4., 0.], [60., 0.], [60., 60.], [0., 60.], [0., 0.]],
                width: 1.,
                rgba: [0, 0, 0, 255],
            }],
        );
        let strokes = scene.layer(layer).unwrap().drawings.get(&drawing).unwrap();
        let segments = stroke_segments(strokes).unwrap();
        let graph = Graph::build(&segments).unwrap();
        let ends = [[4., 0.], [0., 0.]];
        let click = [20., 20.];
        assert_eq!(diagnose_miss(&graph, &ends, &segments, &[], &[], 12., click), PaintError::Exterior);
        assert_eq!(
            diagnose_miss(&graph, &ends, &segments, &[], &[], 3., click),
            PaintError::ExcessiveGap
        );
    }
}
