mod adversarial;
mod point_edit;

use nc_ui_model::paint::{PaintError, PaintTarget};
use nc_ui_model::scene::{DrawingId, LayerId, Outcome, PaintCommand, PrototypeScene, SceneCommand, SceneError, Stroke};
use nc_ui_model::tools::{FillMode, GapTolerance};

const RED: [u8; 4] = [230, 20, 40, 128];
const CLEAR: [u8; 4] = [0; 4];

fn outline(points: &[[f32; 2]]) -> Stroke {
    Stroke {
        points: points.to_vec(),
        width: 1.0,
        rgba: [0, 0, 0, 255],
    }
}

fn rectangle([x, y]: [f32; 2], [right, top]: [f32; 2]) -> Stroke {
    outline(&[[x, y], [right, y], [right, top], [x, top], [x, y]])
}

fn scene(strokes: Vec<Stroke>) -> Option<(PrototypeScene, LayerId)> {
    let mut scene = PrototypeScene::empty(3);
    let id = scene
        .apply(SceneCommand::CreateVectorLayer {
            name: "Drawing".into(),
            above: None,
        })
        .ok()?
        .created?;
    scene.demo_expose(id, 0..2, DrawingId(1), strokes);
    scene.clear_history();
    Some((scene, id))
}

fn paint(layer: LayerId, target: PaintTarget, gap: GapTolerance) -> PaintCommand {
    PaintCommand {
        layer,
        frame: 0,
        drawing: DrawingId(1),
        target,
        gap,
        mode: FillMode::Both,
        rgba: RED,
    }
}

fn apply(scene: &mut PrototypeScene, p: PaintCommand) -> Result<Outcome, SceneError> {
    scene.apply(SceneCommand::Paint(p))
}

#[test]
fn a_shared_edge_and_a_crossing_split_faces_without_painting_the_exterior() {
    let (mut scene, layer) = scene(vec![
        rectangle([0., 0.], [40., 40.]),
        outline(&[[20., 0.], [20., 40.]]),
        outline(&[[0., 20.], [40., 20.]]),
    ])
    .unwrap();
    for p in [[10., 10.], [30., 10.], [10., 30.], [30., 30.]] {
        assert_eq!(
            apply(&mut scene, paint(layer, PaintTarget::Point(p), GapTolerance::None))
                .unwrap()
                .painted,
            1
        );
    }
    assert_eq!(scene.layer(layer).unwrap().fills(DrawingId(1)).len(), 4);
    for (p, error) in [([-1., 10.], PaintError::Exterior), ([20., 30.], PaintError::OnBoundary)] {
        assert_eq!(
            apply(&mut scene, paint(layer, PaintTarget::Point(p), GapTolerance::None)),
            Err(SceneError::Paint(error))
        );
    }
}

#[test]
fn a_concave_face_with_a_hole_triangulates_only_the_painted_area() {
    let concave = outline(&[[0., 0.], [40., 0.], [40., 20.], [20., 20.], [20., 40.], [0., 40.], [0., 0.]]);
    let (mut scene, layer) = scene(vec![concave, rectangle([4., 4.], [14., 14.])]).unwrap();
    apply(&mut scene, paint(layer, PaintTarget::Point([10., 25.]), GapTolerance::None)).unwrap();
    let region = &scene.layer(layer).unwrap().fills(DrawingId(1))[0];
    let area: f32 = region
        .face
        .triangles
        .iter()
        .map(|&[[ax, ay], [bx, by], [cx, cy]]| ((bx - ax) * (cy - ay) - (by - ay) * (cx - ax)).abs() / 2.0)
        .sum();
    assert!((area - 1100.0).abs() < 0.01);
    assert_eq!(
        apply(&mut scene, paint(layer, PaintTarget::Point([8., 8.]), GapTolerance::None))
            .unwrap()
            .painted,
        1
    );
}

#[test]
fn a_stroke_connecting_nested_outlines_preserves_both_faces() {
    let strokes = vec![
        rectangle([0., 0.], [100., 100.]),
        rectangle([30., 30.], [70., 70.]),
        outline(&[[0., 50.], [30., 50.]]),
    ];
    for direction in [false, true] {
        let ordered = if direction {
            strokes.iter().rev().cloned().collect()
        } else {
            strokes.clone()
        };
        let (mut drawing, layer) = scene(ordered).unwrap();
        for (click, expected_area) in [([10., 45.], 8_400.), ([50., 50.], 1_600.)] {
            let command = paint(layer, PaintTarget::Point(click), GapTolerance::None);
            assert_eq!(apply(&mut drawing, command).unwrap().painted, 1);
            let fill = drawing.layer(layer).unwrap().fills(DrawingId(1)).last().unwrap();
            let area: f32 = fill
                .face
                .triangles
                .iter()
                .map(|&[[ax, ay], [bx, by], [cx, cy]]| ((bx - ax) * (cy - ay) - (by - ay) * (cx - ax)).abs() / 2.)
                .sum();
            assert!((area - expected_area).abs() < 0.01);
        }
    }
}

#[test]
fn gap_limits_are_inclusive_and_leaving_every_gap_open_preserves_history() {
    for (size, gap) in [(12., GapTolerance::Small), (18., GapTolerance::Medium), (24., GapTolerance::Large)] {
        for (length, permitted) in [(size - 0.01, true), (size, true), (size + 0.01, false)] {
            let (mut scene, layer) = scene(vec![outline(&[[length, 0.], [40., 0.], [40., 40.], [0., 40.], [0., 0.]])]).unwrap();
            let target = PaintTarget::Point([25., 25.]);
            assert!(apply(&mut scene, paint(layer, target.clone(), GapTolerance::None)).is_err());
            assert!(!scene.can_undo());
            assert!(apply(&mut scene, paint(layer, PaintTarget::Point([-5., 25.]), gap)).is_err());
            let before = scene.layer(layer).unwrap().clone();
            let result = apply(&mut scene, paint(layer, target, gap));
            if permitted {
                assert_eq!(result.unwrap().painted_with_gaps, 1);
                assert_eq!(scene.layer(layer).unwrap().drawings, before.drawings);
            } else {
                let reason = if gap == GapTolerance::Large {
                    PaintError::GapBeyondMaximum
                } else {
                    PaintError::ExcessiveGap
                };
                assert_eq!(result, Err(SceneError::Paint(reason)));
                assert_eq!(scene.layer(layer).unwrap(), &before);
            }
            assert_eq!(scene.can_undo(), permitted);
        }
    }
}

#[test]
fn a_batch_respects_complete_containment_and_preserves_transparent_occupancy() {
    let (mut scene, layer) = scene(vec![rectangle([0., 0.], [10., 10.]), rectangle([15., 0.], [25., 10.])]).unwrap();
    let mut transparent = paint(layer, PaintTarget::Point([5., 5.]), GapTolerance::None);
    transparent.rgba = CLEAR;
    apply(&mut scene, transparent).unwrap();
    let partly_enclosed = vec![[-2., -2.], [22., -2.], [22., 12.], [-2., 12.]];
    let mut batch = paint(layer, PaintTarget::Area(partly_enclosed), GapTolerance::None);
    batch.mode = FillMode::Empty;
    assert_eq!(apply(&mut scene, batch.clone()), Err(SceneError::Paint(PaintError::AlreadyPainted)));
    batch.target = PaintTarget::Area(vec![[-2., -2.], [27., -2.], [27., 12.], [-2., 12.]]);
    assert_eq!(apply(&mut scene, batch.clone()).unwrap().painted, 1);
    assert!(scene.undo());
    assert_eq!(scene.layer(layer).unwrap().fills(DrawingId(1))[0].rgba, CLEAR);
    batch.mode = FillMode::Recolour;
    batch.rgba = CLEAR;
    assert_eq!(
        apply(&mut scene, batch),
        Err(SceneError::PaintBatchUnchanged(Outcome {
            unchanged: 1,
            mode_skipped: 1,
            ..Outcome::default()
        }))
    );
    assert!(scene.can_redo());
    assert!(scene.redo());
    assert_eq!(scene.layer(layer).unwrap().fills(DrawingId(1)).len(), 2);
}

#[test]
fn mixed_batches_count_identical_and_mode_skipped_regions_separately() {
    for (mode, expected) in [
        (FillMode::Both, (1, 2, 1, 0)),
        (FillMode::Recolour, (0, 2, 1, 1)),
        (FillMode::Empty, (1, 0, 0, 3)),
    ] {
        let (mut scene, layer) = scene(
            (0..4)
                .map(|i| {
                    let x = i as f32 * 20.;
                    rectangle([x, 0.], [x + 10., 10.])
                })
                .collect(),
        )
        .unwrap();
        for (x, rgba) in [(5., CLEAR), (25., RED), (45., [25, 60, 200, 255])] {
            let mut command = paint(layer, PaintTarget::Point([x, 5.]), GapTolerance::None);
            command.rgba = rgba;
            apply(&mut scene, command).unwrap();
        }
        scene.clear_history();
        let before = scene.layer(layer).unwrap().fills(DrawingId(1)).to_vec();
        let mask = PaintTarget::Area(vec![[-2., -2.], [72., -2.], [72., 12.], [-2., 12.]]);
        let mut batch = paint(layer, mask, GapTolerance::None);
        batch.mode = mode;
        batch.rgba = CLEAR;
        let out = apply(&mut scene, batch).unwrap();
        assert_eq!((out.painted, out.repainted, out.unchanged, out.mode_skipped), expected);
        assert!(scene.undo());
        assert!(!scene.can_undo());
        assert_eq!(scene.layer(layer).unwrap().fills(DrawingId(1)), before);
        assert!(scene.redo());
    }
}

#[test]
fn only_a_locally_plausible_gap_can_explain_a_missed_click() {
    let (mut scene, layer) = scene(vec![
        rectangle([0., 0.], [40., 40.]),
        outline(&[[73., 60.], [100., 60.], [100., 100.], [60., 100.], [60., 60.]]),
        outline(&[[150., 60.], [180., 60.], [180., 100.]]),
    ])
    .unwrap();
    for (at, gap, error) in [
        ([-800., -600.], GapTolerance::None, PaintError::Exterior),
        ([45., 25.], GapTolerance::Small, PaintError::Exterior),
        ([165., 70.], GapTolerance::Small, PaintError::ExcessiveGap),
        ([80., 75.], GapTolerance::None, PaintError::OpenBoundary),
        ([80., 75.], GapTolerance::Small, PaintError::ExcessiveGap),
        ([80., 60.], GapTolerance::Small, PaintError::OnBoundary),
    ] {
        assert_eq!(
            apply(&mut scene, paint(layer, PaintTarget::Point(at), gap)),
            Err(SceneError::Paint(error))
        );
        assert!(!scene.can_undo());
    }
    assert_eq!(
        apply(&mut scene, paint(layer, PaintTarget::Point([80., 75.]), GapTolerance::Medium))
            .unwrap()
            .painted,
        1
    );
}

#[test]
fn an_edit_over_the_geometry_budget_only_clears_the_fill_it_touches() {
    let (mut scene, layer) = scene(vec![
        rectangle([0., 0.], [40., 40.]),
        rectangle([200., 0.], [240., 40.]),
        rectangle([280., 0.], [320., 40.]),
    ])
    .unwrap();
    let drawing = DrawingId(1);
    for x in [20., 220.] {
        apply(&mut scene, paint(layer, PaintTarget::Point([x, 20.]), GapTolerance::None)).unwrap();
    }
    scene.clear_history();
    let before = scene.layer(layer).unwrap().clone();
    let distant = outline(&(0..1022).map(|i| [200. + i as f32, 500.]).collect::<Vec<_>>());
    let out = scene
        .apply(SceneCommand::AddStroke {
            layer,
            frame: 0,
            stroke: distant,
        })
        .unwrap();
    assert_eq!(out.cleared_fills, 0);
    assert_eq!(scene.layer(layer).unwrap().fills(drawing), before.fills(drawing));
    let after_distant = scene.layer(layer).unwrap().clone();
    // The distant stroke no longer consumes the local graph budget.
    let probe = paint(layer, PaintTarget::Point([300., 20.]), GapTolerance::None);
    assert_eq!(apply(&mut scene, probe).unwrap().painted, 1);
    assert!(scene.undo());
    assert_eq!(scene.layer(layer).unwrap(), &after_distant);
    let area = PaintTarget::Area(vec![[-5., -5.], [325., -5.], [325., 45.], [-5., 45.]]);
    let mut probe = paint(layer, area, GapTolerance::None);
    probe.rgba = CLEAR;
    let painted = apply(&mut scene, probe).unwrap();
    assert_eq!((painted.painted, painted.repainted), (1, 2));
    assert!(scene.undo());
    assert_eq!(scene.layer(layer).unwrap(), &after_distant);
    assert!(scene.undo());
    assert_eq!(scene.layer(layer).unwrap(), &before);
    assert!(scene.redo());
    assert_eq!(scene.layer(layer).unwrap(), &after_distant);

    assert!(scene.undo());
    let oversized_divider = outline(&(0..1022).map(|i| [20., -500. + i as f32]).collect::<Vec<_>>());
    scene.clear_history();
    assert_eq!(
        scene.apply(SceneCommand::AddStroke {
            layer,
            frame: 0,
            stroke: oversized_divider
        }),
        Err(SceneError::Paint(PaintError::Complexity))
    );
    assert_eq!(scene.layer(layer).unwrap(), &before);
    assert!(!scene.can_undo());
    let divider = outline(&[[20., -10.], [20., 50.]]);
    let out = scene
        .apply(SceneCommand::AddStroke {
            layer,
            frame: 0,
            stroke: divider,
        })
        .unwrap();
    assert_eq!(out.cleared_fills, 1);
    assert_eq!(scene.layer(layer).unwrap().fills(drawing), &before.fills(drawing)[1..]);
    let after_divider = scene.layer(layer).unwrap().clone();
    assert!(scene.undo());
    assert_eq!(scene.layer(layer).unwrap(), &before);
    assert!(scene.redo());
    assert_eq!(scene.layer(layer).unwrap(), &after_divider);
}

fn remote_grid() -> Vec<Stroke> {
    (1..=50)
        .flat_map(|i| {
            let offset = 500. + i as f32;
            [
                outline(&[[500., offset], [551., offset]]),
                outline(&[[offset, 500.], [offset, 551.]]),
            ]
        })
        .collect()
}

#[test]
fn a_long_concave_outline_does_not_consume_a_fill_in_its_empty_notch() {
    use nc_ui_model::selection::{Pose, Target};

    let mut outline_points: Vec<_> = (0..=1200).map(|x| [x as f32, 0.]).collect();
    outline_points.extend([[1200., 60.], [60., 60.], [60., 1200.], [0., 1200.], [0., 0.]]);
    let distant = outline(&outline_points);
    let exact = rectangle([200., 200.], [240., 240.]);
    let open = outline(&[[204., 200.], [240., 200.], [240., 240.], [200., 240.], [200., 200.]]);
    let side = outline(&[[220., 204.], [220., 240.], [260., 240.], [260., 200.], [200., 200.]]);
    let area = PaintTarget::Area(vec![[190., 190.], [270., 190.], [270., 250.], [190., 250.]]);
    for (local, target, gap, mode, joins) in [
        (
            exact.clone(),
            PaintTarget::Point([230., 220.]),
            GapTolerance::None,
            FillMode::Both,
            0,
        ),
        (
            exact.clone(),
            PaintTarget::Point([230., 220.]),
            GapTolerance::Small,
            FillMode::Empty,
            0,
        ),
        (open, PaintTarget::Point([230., 220.]), GapTolerance::Small, FillMode::Both, 1),
        (side, PaintTarget::Point([230., 220.]), GapTolerance::Small, FillMode::Empty, 1),
        (exact.clone(), area, GapTolerance::Small, FillMode::Both, 0),
    ] {
        for strokes in [vec![local.clone(), distant.clone()], vec![distant.clone(), local.clone()]] {
            let (mut drawing, layer) = scene(strokes).unwrap();
            let initial = drawing.layer(layer).unwrap().clone();
            let mut command = paint(layer, target.clone(), gap);
            command.mode = mode;
            let outcome = apply(&mut drawing, command).unwrap();
            assert_eq!((outcome.painted, outcome.painted_with_gaps), (1, joins));
            let painted = drawing.layer(layer).unwrap().clone();
            let id = painted.fills(DrawingId(1))[0].id;
            assert_eq!(initial.drawings, painted.drawings);
            assert!(drawing.undo());
            assert_eq!(drawing.layer(layer).unwrap(), &initial);
            assert!(drawing.redo());
            let boundary = painted.fills(DrawingId(1))[0]
                .face
                .boundary_strokes()
                .map(|id| Target(layer, DrawingId(1), id))
                .collect();
            drawing.select(0, boundary);
            drawing.clear_history();
            let pose = drawing.selection().unwrap().pose;
            let edit = drawing
                .transform_selection(Pose {
                    center: [pose.center[0] + 7., pose.center[1] + 9.],
                    ..pose
                })
                .unwrap();
            assert_eq!(drawing.apply(edit).unwrap().cleared_fills, 0);
            let moved = drawing.layer(layer).unwrap().clone();
            assert_eq!(moved.fills(DrawingId(1))[0].id, id);
            assert!(moved.drawings[&DrawingId(1)].iter().any(|s| s.points == distant.points));
            assert!(drawing.undo());
            assert_eq!(drawing.layer(layer).unwrap(), &painted);
            assert!(!drawing.can_undo());
            assert!(drawing.redo());
            assert_eq!(drawing.layer(layer).unwrap(), &moved);
        }
    }
}

#[test]
fn closed_neighbours_do_not_relay_gap_reach_to_an_unrelated_outline() {
    let local = rectangle([0., 0.], [40., 40.]);
    let open = outline(&[[4., 0.], [40., 0.], [40., 40.], [0., 40.], [0., 0.]]);
    let intermediate = rectangle([45., 0.], [85., 40.]);
    let mut oversize: Vec<_> = (0..=1280).map(|i| [90. + i as f32 / 32., 0.]).collect();
    oversize.extend([[130., 40.], [90., 40.], [90., 0.]]);
    let oversize = outline(&oversize);
    let area = PaintTarget::Area(vec![[-1., -1.], [41., -1.], [41., 41.], [-1., 41.]]);
    let click = PaintTarget::Point([20., 20.]);
    for gap in [GapTolerance::None, GapTolerance::Small, GapTolerance::Medium, GapTolerance::Large] {
        for distant in [true, false] {
            for (stroke, target) in [(local.clone(), area.clone()), (open.clone(), click.clone())] {
                let strokes = if distant {
                    vec![stroke, intermediate.clone(), oversize.clone()]
                } else {
                    vec![stroke]
                };
                for ordered in [strokes.clone(), strokes.into_iter().rev().collect()] {
                    let (mut drawing, layer) = scene(ordered).unwrap();
                    let before = drawing.layer(layer).unwrap().clone();
                    let mut cmd = paint(layer, target.clone(), gap);
                    if target == click {
                        cmd.mode = FillMode::Empty;
                    }
                    let result = apply(&mut drawing, cmd);
                    if target == click && gap == GapTolerance::None {
                        assert_eq!(result, Err(SceneError::Paint(PaintError::OpenBoundary)));
                        assert_eq!(drawing.layer(layer).unwrap(), &before);
                        assert!(!drawing.can_undo());
                        continue;
                    }
                    let outcome = result.unwrap();
                    assert_eq!((outcome.painted, outcome.painted_with_gaps), (1, usize::from(target == click)));
                    let filled = drawing.layer(layer).unwrap().clone();
                    assert_eq!(filled.drawings, before.drawings);
                    assert_eq!(filled.fills(DrawingId(1)).len(), 1);
                    let mut repaint = paint(layer, target.clone(), gap);
                    repaint.mode = FillMode::Recolour;
                    repaint.rgba = CLEAR;
                    assert_eq!(apply(&mut drawing, repaint).unwrap().repainted, 1);
                    let repainted = drawing.layer(layer).unwrap();
                    assert_eq!(repainted.drawings, before.drawings);
                    assert_eq!(repainted.fills(DrawingId(1))[0].face, filled.fills(DrawingId(1))[0].face);
                    assert!(drawing.undo());
                    assert_eq!(drawing.layer(layer).unwrap(), &filled);
                    assert!(drawing.undo());
                    assert_eq!(drawing.layer(layer).unwrap(), &before);
                    assert!(!drawing.can_undo());
                    assert!(drawing.redo());
                    assert_eq!(drawing.layer(layer).unwrap(), &filled);
                }
            }
        }
    }
}

#[test]
fn overlapping_axis_projections_do_not_charge_every_pair_of_disconnected_rectangles() {
    let rectangles: Vec<_> = (0..3001)
        .map(|index| {
            let x = 2. * index as f32;
            let y = 2. * ((index * 2) % 3001) as f32;
            rectangle([x, y], [x + 3., y + 3.])
        })
        .collect();
    for strokes in [rectangles.clone(), rectangles.into_iter().rev().collect()] {
        let (mut drawing, layer) = scene(strokes).unwrap();
        let before = drawing.layer(layer).unwrap().clone();
        let target = PaintTarget::Point([1., 1.]);
        assert_eq!(apply(&mut drawing, paint(layer, target, GapTolerance::None)).unwrap().painted, 1);
        let painted = drawing.layer(layer).unwrap().clone();
        assert_eq!(painted.drawings, before.drawings);
        assert_eq!(painted.fills(DrawingId(1)).len(), 1);
        assert!(drawing.undo());
        assert_eq!(drawing.layer(layer).unwrap(), &before);
        assert!(!drawing.can_undo());
        assert!(drawing.redo());
        assert_eq!(drawing.layer(layer).unwrap(), &painted);
    }
}

#[test]
fn region_discovery_uses_local_topology_across_remote_graph_and_connector_budgets() {
    let outer = rectangle([0., 0.], [60., 60.]);
    let inner = rectangle([15., 15.], [45., 45.]);
    let adjacent = rectangle([60., 0.], [100., 60.]);
    let open = outline(&[[4., 0.], [60., 0.], [60., 60.], [0., 60.], [0., 0.]]);
    let side = outline(&[[20., 4.], [20., 60.], [60., 60.], [60., 0.], [0., 0.]]);
    let unoccupied = rectangle([120., 0.], [155., 40.]);
    let rect = PaintTarget::Area(vec![[-10., -10.], [170., -10.], [170., 70.], [-10., 70.]]);
    let polygon = PaintTarget::Area(vec![[-20., 20.], [-10., -20.], [165., -15.], [175., 80.], [-10., 75.]]);
    let lasso = PaintTarget::Area(vec![[-10., 15.], [-5., -10.], [165., -8.], [170., 45.], [160., 72.], [-8., 69.]]);
    let concave = PaintTarget::Area(vec![
        [-10., -10.],
        [560., -10.],
        [560., 80.],
        [110., 80.],
        [110., 560.],
        [-10., 560.],
    ]);
    let containing = vec![outer.clone(), inner, adjacent, unoccupied.clone()];
    let notched = outline(&[[0., 0.], [600., 0.], [600., 60.], [60., 60.], [60., 600.], [0., 600.], [0., 0.]]);
    let exact_and_open = vec![open.clone(), unoccupied];
    let cases = [
        (
            containing.clone(),
            PaintTarget::Point([8., 20.]),
            GapTolerance::None,
            FillMode::Both,
            false,
            (1, 0, 0),
        ),
        (
            containing.clone(),
            PaintTarget::Point([30., 30.]),
            GapTolerance::None,
            FillMode::Empty,
            false,
            (1, 0, 0),
        ),
        (
            containing.clone(),
            PaintTarget::Point([80., 30.]),
            GapTolerance::Small,
            FillMode::Both,
            false,
            (1, 0, 0),
        ),
        (
            vec![open],
            PaintTarget::Point([30., 30.]),
            GapTolerance::Small,
            FillMode::Both,
            false,
            (1, 0, 1),
        ),
        (
            vec![side.clone()],
            PaintTarget::Point([30., 30.]),
            GapTolerance::Small,
            FillMode::Empty,
            false,
            (1, 0, 1),
        ),
        (
            vec![side],
            PaintTarget::Point([30., 30.]),
            GapTolerance::None,
            FillMode::Recolour,
            true,
            (0, 1, 0),
        ),
        (containing.clone(), concave, GapTolerance::None, FillMode::Both, false, (4, 0, 0)),
        (
            vec![notched],
            PaintTarget::Point([20., 30.]),
            GapTolerance::None,
            FillMode::Both,
            false,
            (1, 0, 0),
        ),
        (containing, polygon, GapTolerance::None, FillMode::Both, false, (4, 0, 0)),
        (
            exact_and_open.clone(),
            lasso,
            GapTolerance::Small,
            FillMode::Recolour,
            true,
            (0, 1, 0),
        ),
        (exact_and_open, rect, GapTolerance::Small, FillMode::Empty, true, (1, 0, 0)),
    ];
    let crowds = [
        Vec::new(),
        vec![rectangle([450., 500.], [480., 520.])],
        distant_crowd().take(60).collect(),
        distant_crowd().collect(),
        vec![outline(&(0..1025).map(|i| [500. + i as f32, 500.]).collect::<Vec<_>>())],
        remote_grid(),
    ];
    for (local, target, gap, mode, occupied, expected) in cases {
        for crowd in &crowds {
            let strokes: Vec<_> = local.iter().chain(crowd).cloned().collect();
            for ordered in [strokes.clone(), strokes.into_iter().rev().collect()] {
                let (mut drawing, layer) = scene(ordered).unwrap();
                if occupied {
                    apply(&mut drawing, paint(layer, PaintTarget::Point([30., 30.]), GapTolerance::Medium)).unwrap();
                }
                drawing.clear_history();
                let before = drawing.layer(layer).unwrap().clone();
                let mut command = paint(layer, target.clone(), gap);
                command.mode = mode;
                command.rgba = CLEAR;
                let result = apply(&mut drawing, command).unwrap();
                assert_eq!((result.painted, result.repainted, result.painted_with_gaps), expected);
                let after = drawing.layer(layer).unwrap().clone();
                assert_eq!(before.drawings, after.drawings);
                if occupied {
                    assert_eq!(before.fills(DrawingId(1))[0].id, after.fills(DrawingId(1))[0].id);
                }
                assert!(drawing.undo());
                assert_eq!(drawing.layer(layer).unwrap(), &before);
                assert!(!drawing.can_undo());
                assert!(drawing.redo());
                assert_eq!(drawing.layer(layer).unwrap(), &after);
            }
        }
    }
}

#[test]
fn complete_boundary_transforms_preserve_virtual_anchors_and_reject_unresolved_geometry() {
    use nc_ui_model::selection::{Pose, Target};
    let (mut drawing, layer) = scene(vec![
        outline(&[[13., 0.], [60., 0.], [60., 60.], [0., 60.], [0., 0.]]),
        outline(&[[120., 13.], [120., 60.], [160., 60.], [160., 0.], [90., 0.]]),
    ])
    .unwrap();
    let drawing_id = DrawingId(1);
    for click in [[30., 30.], [140., 30.]] {
        assert_eq!(
            apply(&mut drawing, paint(layer, PaintTarget::Point(click), GapTolerance::Medium))
                .unwrap()
                .painted_with_gaps,
            1
        );
    }
    let owned = drawing.layer(layer).unwrap().drawings[&drawing_id]
        .iter()
        .map(|stroke| Target(layer, drawing_id, stroke.id))
        .collect();
    for stroke in remote_grid() {
        drawing.apply(SceneCommand::AddStroke { layer, frame: 0, stroke }).unwrap();
    }
    drawing.select(0, owned);
    drawing.clear_history();
    let before = drawing.layer(layer).unwrap().clone();
    let pose = drawing.selection().unwrap().pose;
    let translation = Pose {
        center: [pose.center[0] + 20., pose.center[1] - 35.],
        ..pose
    };
    let rotated = Pose {
        degrees: 37.,
        ..translation
    };
    let stretched = Pose {
        percent: [165., 82.],
        flipped: [true, false],
        ..rotated
    };
    for next in [translation, rotated, stretched] {
        let command = drawing.transform_selection(next).unwrap();
        assert_eq!(drawing.apply(command).unwrap().cleared_fills, 0);
        let layer = drawing.layers().first().unwrap();
        for (old, new) in before.fills(drawing_id).iter().zip(layer.fills(drawing_id)) {
            assert_eq!(
                (old.id, old.rgba, old.face.gap_bridges().len()),
                (new.id, new.rgba, new.face.gap_bridges().len())
            );
            assert!(old.face.boundary_strokes().eq(new.face.boundary_strokes()));
        }
        assert_eq!(layer.fills(drawing_id).len(), 2);
        assert_eq!(layer.drawings[&drawing_id][2..], before.drawings[&drawing_id][2..]);
    }
    let after = drawing.layer(layer).unwrap().clone();
    for _ in 0..3 {
        assert!(drawing.undo());
    }
    assert_eq!(drawing.layer(layer).unwrap(), &before);
    for _ in 0..3 {
        assert!(drawing.redo());
    }
    assert_eq!(drawing.layer(layer).unwrap(), &after);
    drawing.clear_history();
    let command = drawing
        .transform_selection(Pose {
            center: [530., 530.],
            ..stretched
        })
        .unwrap();
    assert_eq!(drawing.apply(command), Err(SceneError::Paint(PaintError::Complexity)));
    assert_eq!(drawing.layer(layer).unwrap(), &after);
    assert!(!drawing.can_undo());
}

#[test]
fn an_invalid_or_stale_command_cannot_change_history_or_create_a_drawing() {
    let (mut scene, layer) = scene(vec![rectangle([0., 0.], [10., 10.])]).unwrap();
    for target in [
        PaintTarget::Point([f32::NAN, 0.]),
        PaintTarget::Point([f32::INFINITY, 0.]),
        PaintTarget::Point([f32::MAX, 0.]),
        PaintTarget::Area(vec![[0., 0.], [10., 10.], [0., 10.], [10., 0.]]),
    ] {
        assert_eq!(
            apply(&mut scene, paint(layer, target, GapTolerance::None)),
            Err(SceneError::Paint(PaintError::InvalidGeometry))
        );
    }
    let mut command = paint(layer, PaintTarget::Point([5., 5.]), GapTolerance::None);
    command.frame = 2;
    assert_eq!(apply(&mut scene, command), Err(SceneError::Paint(PaintError::MissingDrawing)));
    assert!(!scene.can_undo());
    assert!(scene.layer(layer).unwrap().drawing_at(2).is_none());
}

#[test]
fn a_held_drawing_shares_paint_and_eraser_invalidation_round_trips() {
    let (mut scene, layer) = scene(vec![rectangle([0., 0.], [10., 10.])]).unwrap();
    let mut command = paint(layer, PaintTarget::Point([5., 5.]), GapTolerance::None);
    command.frame = 1;
    apply(&mut scene, command).unwrap();
    let drawing = scene.layer(layer).unwrap().drawing_at(0).unwrap();
    let ids = scene.layer(layer).unwrap().drawings[&drawing]
        .iter()
        .map(|stroke| stroke.id)
        .collect();
    let result = scene.apply(SceneCommand::RemoveStrokes { layer, frame: 0, ids }).unwrap();
    assert_eq!(result.cleared_fills, 1);
    assert!(scene.undo());
    assert_eq!(scene.layer(layer).unwrap().fills(drawing)[0].rgba, RED);
    assert!(scene.redo());
    assert!(scene.layer(layer).unwrap().fills(drawing).is_empty());
}

#[test]
fn a_complete_selection_carries_the_fill_through_rotation_scaling_and_flip() {
    use nc_ui_model::selection::{Pose, Target};
    let (mut scene, layer) = scene(vec![rectangle([-6., -5.], [6., 5.])]).unwrap();
    let drawing = DrawingId(1);
    apply(&mut scene, paint(layer, PaintTarget::Point([0., 0.]), GapTolerance::None)).unwrap();
    let fill_id = scene.layer(layer).unwrap().fills(drawing)[0].id;
    let stroke = scene.layer(layer).unwrap().drawings[&drawing][0].id;
    scene.select(0, [Target(layer, drawing, stroke)].into());
    let pose = Pose {
        center: [22., -19.],
        degrees: 38.,
        percent: [180., 83.],
        flipped: [true, false],
    };
    let result = scene.apply(scene.transform_selection(pose).unwrap()).unwrap();
    assert_eq!(result.cleared_fills, 0);
    assert_eq!(scene.layer(layer).unwrap().fills(drawing)[0].id, fill_id);
    let mut recolour = paint(layer, PaintTarget::Point(pose.center), GapTolerance::None);
    recolour.mode = FillMode::Recolour;
    recolour.rgba = CLEAR;
    assert_eq!(apply(&mut scene, recolour).unwrap().repainted, 1);
}

#[test]
fn moving_a_filled_sampled_ellipse_preserves_fill_and_history() {
    use nc_ui_model::selection::{Pose, Target};
    let mut points: Vec<_> = (0..36)
        .map(|i| {
            let t = (i as f32 / 36.) * std::f32::consts::TAU;
            [-700. + 80. * t.cos(), 190. + 45. * t.sin()]
        })
        .collect();
    points.push(points[0]);
    let (mut scene, layer) = scene(vec![outline(&points)]).unwrap();
    let drawing = DrawingId(1);
    apply(&mut scene, paint(layer, PaintTarget::Point([-700., 190.]), GapTolerance::None)).unwrap();
    let before = scene.layer(layer).unwrap().clone();
    let stroke = before.drawings[&drawing][0].id;
    let id = before.fills(drawing)[0].id;
    scene.select(0, [Target(layer, drawing, stroke)].into());
    for pose in [
        Pose {
            center: [-410.9489, -33.35765],
            ..Pose::default()
        },
        Pose {
            center: [230.0468, -115.57784],
            degrees: 32.7,
            percent: [152., 70.],
            flipped: [true, true],
        },
    ] {
        let outcome = scene.apply(scene.transform_selection(pose).unwrap()).unwrap();
        assert_eq!(outcome.cleared_fills, 0, "a complete transform must retain the fill");
        let transformed = scene.layer(layer).unwrap();
        assert_eq!((transformed.fills(drawing)[0].id, transformed.fills(drawing)[0].rgba), (id, RED));
        let mut probe = paint(layer, PaintTarget::Point(pose.center), GapTolerance::None);
        probe.mode = FillMode::Recolour;
        assert_eq!(apply(&mut scene, probe), Err(SceneError::Paint(PaintError::SameColour)));
    }
    let transformed = scene.layer(layer).unwrap().clone();
    assert!(scene.undo() && scene.undo());
    assert_eq!(scene.layer(layer), Some(&before));
    assert!(scene.redo() && scene.redo());
    assert_eq!(scene.layer(layer), Some(&transformed));
}

#[test]
fn partial_boundary_move_clears_a_fill_and_undo_restores_it() {
    use nc_ui_model::selection::Target;
    let (mut scene, layer) = scene(vec![
        outline(&[[0., 0.], [20., 0.], [20., 20.]]),
        outline(&[[20., 20.], [0., 20.], [0., 0.]]),
        rectangle([100., 0.], [120., 20.]),
    ])
    .unwrap();
    let drawing = DrawingId(1);
    apply(&mut scene, paint(layer, PaintTarget::Point([5., 5.]), GapTolerance::None)).unwrap();
    apply(&mut scene, paint(layer, PaintTarget::Point([110., 10.]), GapTolerance::None)).unwrap();
    let before = scene.layer(layer).unwrap().clone();
    scene.select(0, [Target(layer, drawing, before.drawings[&drawing][0].id)].into());
    let mut pose = scene.selection().unwrap().pose;
    pose.center[0] += 6.0;
    assert_eq!(scene.apply(scene.transform_selection(pose).unwrap()).unwrap().cleared_fills, 1);
    assert_eq!(scene.layer(layer).unwrap().fills(drawing), &before.fills(drawing)[1..]);
    let after = scene.layer(layer).unwrap().clone();
    assert!(scene.undo());
    assert_eq!(scene.layer(layer), Some(&before));
    assert!(scene.redo());
    assert_eq!(scene.layer(layer), Some(&after));
}

#[test]
fn a_transformed_gap_bridge_stays_virtual_after_the_gap_grows() {
    use nc_ui_model::selection::{Pose, Target};
    let (mut scene, layer) = scene(vec![outline(&[[2., 0.], [20., 0.], [20., 20.], [0., 20.], [0., 0.]])]).unwrap();
    let drawing = DrawingId(1);
    let before = scene.layer(layer).unwrap().drawings[&drawing].clone();
    apply(&mut scene, paint(layer, PaintTarget::Point([5., 5.]), GapTolerance::Small)).unwrap();
    assert_eq!(scene.layer(layer).unwrap().drawings[&drawing], before);
    scene.select(0, [Target(layer, drawing, before[0].id)].into());
    let pose = Pose {
        center: [680.5767, -220.6568],
        degrees: 16.1,
        percent: [200., 180.],
        ..Pose::default()
    };
    assert_eq!(scene.apply(scene.transform_selection(pose).unwrap()).unwrap().cleared_fills, 0);
    let after = scene.layer(layer).unwrap();
    assert_eq!(after.drawings[&drawing][0].points.len(), before[0].points.len());
    assert_eq!(after.fills(drawing)[0].rgba, RED);
}

#[test]
fn an_obstructed_endpoint_does_not_block_a_safe_small_gap() {
    let (mut scene, layer) = scene(vec![
        outline(&[[2., 0.], [60., 0.], [60., 60.], [0., 60.], [0., 0.]]),
        outline(&[[-40., -1.], [40., -1.]]),
        outline(&[[1., -2.], [1., -40.]]),
    ])
    .unwrap();
    let drawing = DrawingId(1);
    for gap in [GapTolerance::Small, GapTolerance::Large] {
        assert!(!scene.can_undo());
        let outcome = apply(&mut scene, paint(layer, PaintTarget::Point([20., 20.]), gap)).unwrap();
        assert_eq!(outcome.painted_with_gaps, 1);
        assert_eq!(scene.layer(layer).unwrap().fills(drawing).len(), 1);
        assert!(scene.undo());
    }
}

#[test]
fn tolerance_closes_small_gaps_to_the_side_of_a_stroke() {
    use nc_ui_model::selection::Target;
    for (length, fills) in [(12., true), (12.125, false)] {
        let (mut scene, layer) = scene(vec![
            outline(&[[-25., 0.], [85., 0.]]),
            outline(&[[0., length], [0., 60.], [60., 60.], [60., length]]),
        ])
        .unwrap();
        let drawing = DrawingId(1);
        let point = PaintTarget::Point([20., 20.]);
        assert!(apply(&mut scene, paint(layer, point.clone(), GapTolerance::None)).is_err());
        assert_eq!(apply(&mut scene, paint(layer, point, GapTolerance::Small)).is_ok(), fills);
        if fills {
            let layer_before = scene.layer(layer).unwrap();
            let original = layer_before.fills(drawing)[0].id;
            assert_eq!(layer_before.fills(drawing)[0].face.gap_bridges().len(), 2);
            let targets = layer_before.drawings[&drawing]
                .iter()
                .map(|stroke| Target(layer, drawing, stroke.id))
                .collect();
            scene.select(0, targets);
            let mut pose = scene.selection().unwrap().pose;
            pose.center[0] += 23.;
            pose.degrees = 17.;
            assert_eq!(scene.apply(scene.transform_selection(pose).unwrap()).unwrap().cleared_fills, 0);
            assert_eq!(scene.layer(layer).unwrap().fills(drawing)[0].id, original);
        } else {
            assert!(!scene.can_undo());
        }
    }
}

#[test]
fn gap_rejections_distinguish_blocked_open_exterior_and_over_limit() {
    let (mut blocked, layer) = scene(vec![
        outline(&[[2., 0.], [60., 0.], [60., 60.], [0., 60.], [0., 0.]]),
        outline(&[[1., -10.], [1., 10.]]),
    ])
    .unwrap();
    let before = blocked.layer(layer).unwrap().clone();
    let command = paint(layer, PaintTarget::Point([20., 20.]), GapTolerance::Small);
    assert_eq!(apply(&mut blocked, command), Err(SceneError::Paint(PaintError::BlockedGap)));
    assert_eq!(blocked.layer(layer).unwrap(), &before);
    assert!(!blocked.can_undo());

    for (limit, gap) in [(12., GapTolerance::Small), (18., GapTolerance::Medium), (24., GapTolerance::Large)] {
        for distance in [limit - 0.125, limit, limit + 0.125] {
            // Two side joins are needed, and the endpoints of the receiving
            // stroke are outside the bounded diagnostic search.
            let (mut drawing, layer) = scene(vec![
                outline(&[[-65., 0.], [125., 0.]]),
                outline(&[[0., distance], [0., 60.], [60., 60.], [60., distance]]),
            ])
            .unwrap();
            let before = drawing.layer(layer).unwrap().clone();
            for (at, setting, error) in [
                ([20., 35.], GapTolerance::None, PaintError::OpenBoundary),
                ([100., 20.], gap, PaintError::Exterior),
            ] {
                assert_eq!(
                    apply(&mut drawing, paint(layer, PaintTarget::Point(at), setting)),
                    Err(SceneError::Paint(error))
                );
                assert_eq!(drawing.layer(layer).unwrap(), &before);
                assert!(!drawing.can_undo());
            }
            let outcome = apply(&mut drawing, paint(layer, PaintTarget::Point([20., 35.]), gap));
            if distance <= limit {
                assert_eq!(outcome.unwrap().painted_with_gaps, 1);
                assert_eq!(drawing.layer(layer).unwrap().drawings, before.drawings);
            } else {
                let reason = if gap == GapTolerance::Large {
                    PaintError::GapBeyondMaximum
                } else {
                    PaintError::ExcessiveGap
                };
                assert_eq!(outcome, Err(SceneError::Paint(reason)));
                assert_eq!(drawing.layer(layer).unwrap(), &before);
                assert!(!drawing.can_undo());
            }
        }
    }
}

#[test]
fn a_nearby_dangling_end_does_not_disqualify_the_only_closure_at_the_click() {
    let (mut drawing, layer) = scene(vec![
        outline(&[[4., 0.], [60., 0.], [60., 60.], [0., 60.], [0., 0.]]),
        outline(&[[2., -2.], [2., -40.]]),
    ])
    .unwrap();
    let before = drawing.layer(layer).unwrap().clone();
    let target = PaintTarget::Point([20., 20.]);
    assert!(apply(&mut drawing, paint(layer, target.clone(), GapTolerance::None)).is_err());
    assert!(!drawing.can_undo());
    let outcome = apply(&mut drawing, paint(layer, target, GapTolerance::Small)).unwrap();
    assert_eq!(outcome.painted_with_gaps, 1);
    let after = drawing.layer(layer).unwrap();
    assert_eq!(after.drawings, before.drawings);
    let face = &after.fills(DrawingId(1))[0].face;
    assert!(
        face.gap_bridges()
            .any(|span| span == [[0., 0.], [4., 0.]] || span == [[4., 0.], [0., 0.]])
    );
    assert!(drawing.undo());
    assert_eq!(drawing.layer(layer).unwrap(), &before);
    assert!(drawing.redo());
}

#[test]
fn distant_joins_do_not_suppress_or_exhaust_the_clicked_closure() {
    let opening = outline(&[[4., 0.], [60., 0.], [60., 60.], [0., 60.], [0., 0.]]);
    let decoy = outline(&[[2., -2.], [2., -40.]]);
    let distant = (1..=10).map(|index| {
        let x = index as f32 * 200.0;
        outline(&[[x + 4., 0.], [x + 60., 0.], [x + 60., 60.], [x, 60.], [x, 0.]])
    });
    let mut strokes: Vec<_> = distant.chain([opening, decoy]).collect();
    for _ in 0..2 {
        let (mut drawing, layer) = scene(strokes.clone()).unwrap();
        let before = drawing.layer(layer).unwrap().clone();
        let command = paint(layer, PaintTarget::Point([20., 20.]), GapTolerance::Small);
        assert_eq!(apply(&mut drawing, command).unwrap().painted_with_gaps, 1);
        let after = drawing.layer(layer).unwrap();
        assert_eq!(after.drawings, before.drawings);
        assert_eq!(after.fills(DrawingId(1)).len(), 1);
        assert_eq!(after.fills(DrawingId(1))[0].face.gap_bridges().len(), 1);
        assert!(drawing.undo());
        assert_eq!(drawing.layer(layer).unwrap(), &before);
        assert!(drawing.redo());
        strokes.reverse();
    }
}

#[test]
fn distant_crowding_does_not_hide_exact_faces_or_prevent_local_recovery() {
    let distant = (0..240).map(|index| {
        let y = 500. + index as f32 / 100.;
        outline(&[[400., y], [405., y]])
    });
    for (local, joins) in [
        (vec![rectangle([0., 0.], [60., 60.])], 0),
        (
            vec![
                outline(&[[4., 0.], [60., 0.], [60., 60.], [0., 60.], [0., 0.]]),
                outline(&[[2., -2.], [2., -40.]]),
            ],
            1,
        ),
    ] {
        let (mut drawing, layer) = scene(distant.clone().chain(local).collect()).unwrap();
        let before = drawing.layer(layer).unwrap().clone();
        let command = paint(layer, PaintTarget::Point([20., 20.]), GapTolerance::Small);
        let outcome = apply(&mut drawing, command).unwrap();
        assert_eq!((outcome.painted, outcome.painted_with_gaps), (1, joins));
        let after = drawing.layer(layer).unwrap().clone();
        assert_eq!(after.drawings, before.drawings);
        assert_eq!(after.fills(DrawingId(1)).len(), 1);
        assert!(drawing.undo());
        assert_eq!(drawing.layer(layer).unwrap(), &before);
        assert!(drawing.redo());
        assert_eq!(drawing.layer(layer).unwrap(), &after);
    }
}

#[test]
fn stored_point_fills_keep_their_ownership_when_distant_search_exhausts_its_budget() {
    let open = outline(&[[13., 0.], [60., 0.], [60., 60.], [0., 60.], [0., 0.]]);
    let closed = rectangle([100., 0.], [160., 60.]);
    let click = PaintTarget::Point([20., 20.]);
    for crowded in [false, true] {
        let distant = distant_crowd().take(if crowded { 240 } else { 0 });
        let strokes: Vec<_> = distant.chain([open.clone(), closed.clone()]).collect();
        for ordered in [strokes.clone(), strokes.into_iter().rev().collect()] {
            let (mut drawing, layer) = scene(ordered).unwrap();
            let assisted = paint(layer, click.clone(), GapTolerance::Medium);
            assert_eq!(apply(&mut drawing, assisted).unwrap().painted_with_gaps, 1);
            let exact = paint(layer, PaintTarget::Point([120., 20.]), GapTolerance::None);
            assert_eq!(apply(&mut drawing, exact).unwrap().painted, 1);
            let mut repaint = paint(layer, click.clone(), GapTolerance::Small);
            repaint.mode = FillMode::Recolour;
            repaint.rgba = [20, 230, 40, 0];
            drawing.clear_history();
            let before = drawing.layer(layer).unwrap().clone();
            let result = apply(&mut drawing, repaint.clone()).unwrap();
            assert_eq!((result.painted, result.repainted), (0, 1));
            let mut expected = before.clone();
            let drawing_id = DrawingId(1);
            let after = drawing.layer(layer).unwrap().clone();
            assert_eq!(after.drawings, expected.drawings);
            let old_fills = expected.fills(drawing_id);
            let new_fills = after.fills(drawing_id);
            assert_eq!(new_fills.len(), 2);
            assert_eq!(
                (new_fills[0].id, &new_fills[0].face, new_fills[0].rgba),
                (old_fills[0].id, &old_fills[0].face, repaint.rgba)
            );
            assert_eq!(new_fills[1], old_fills[1]);
            assert!(drawing.undo());
            assert_eq!(drawing.layer(layer).unwrap(), &expected);
            assert!(!drawing.can_undo());
            assert!(drawing.redo());
            assert_eq!(drawing.layer(layer).unwrap(), &after);
            let mut unpainted = repaint.clone();
            unpainted.mode = FillMode::Empty;
            assert_eq!(apply(&mut drawing, unpainted), Err(SceneError::Paint(PaintError::AlreadyPainted)));
            assert_eq!(apply(&mut drawing, repaint.clone()), Err(SceneError::Paint(PaintError::SameColour)));
            assert!(drawing.undo());
            assert_eq!(drawing.layer(layer).unwrap(), &expected);
            assert!(drawing.redo());
            let open_id = after
                .drawings
                .get(&drawing_id)
                .unwrap()
                .iter()
                .find(|stroke| stroke.points == open.points)
                .unwrap()
                .id;
            drawing
                .apply(SceneCommand::RemoveStrokes {
                    layer,
                    frame: 0,
                    ids: [open_id].into(),
                })
                .unwrap();
            expected = drawing.layer(layer).unwrap().clone();
            assert_eq!(expected.fills(drawing_id), &new_fills[1..]);
            drawing.clear_history();
            assert!(apply(&mut drawing, repaint).is_err());
            assert_eq!(drawing.layer(layer).unwrap(), &expected);
            assert!(!drawing.can_undo());
        }
    }
}

fn distant_crowd() -> impl Iterator<Item = Stroke> + Clone {
    (0..240).map(|index| {
        let y = 500. + index as f32 / 100.;
        outline(&[[400., y], [405., y]])
    })
}

#[test]
fn directional_side_recovery_is_inclusive_and_rejects_competing_or_blocked_closures() {
    let contour = |gap| outline(&[[20., gap], [20., 60.], [60., 60.], [60., 0.], [0., 0.]]);
    let obstruction = outline(&[[17., 1.], [23., 1.]]);
    let competitor = outline(&[[35., 60.], [35., 2.]]);
    for (local, click, expected_bridge) in [
        (vec![contour(2.)], [30., 20.], Some([[20., 2.], [20., 0.]])),
        (vec![contour(12.)], [30., 20.], Some([[20., 12.], [20., 0.]])),
        (vec![contour(12.125)], [30., 20.], None),
        (vec![contour(2.), obstruction], [30., 20.], None),
        (vec![contour(2.), competitor], [45., 20.], None),
    ] {
        let strokes: Vec<_> = distant_crowd().chain(local).collect();
        for ordered in [strokes.clone(), strokes.into_iter().rev().collect()] {
            let (mut drawing, layer) = scene(ordered).unwrap();
            let before = drawing.layer(layer).unwrap().clone();
            let result = apply(&mut drawing, paint(layer, PaintTarget::Point(click), GapTolerance::Small));
            if let Some(bridge) = expected_bridge {
                assert_eq!(result.unwrap().painted_with_gaps, 1);
                let after = drawing.layer(layer).unwrap().clone();
                let fills = after.fills(DrawingId(1));
                assert_eq!(fills.len(), 1);
                let bridges: Vec<_> = fills[0].face.gap_bridges().collect();
                assert!(bridges == [bridge] || bridges == [[bridge[1], bridge[0]]]);
                assert_eq!(after.drawings, before.drawings);
                assert!(drawing.undo());
                assert_eq!(drawing.layer(layer).unwrap(), &before);
                assert!(!drawing.can_undo());
                assert!(drawing.redo());
                assert_eq!(drawing.layer(layer).unwrap(), &after);
            } else {
                assert!(result.is_err(), "{result:?}");
                assert_eq!(drawing.layer(layer).unwrap(), &before);
                assert!(!drawing.can_undo());
            }
        }
    }
}

#[test]
fn multiple_unambiguous_openings_can_close_without_bridging_to_a_third_endpoint() {
    let a = outline(&[[1., 0.], [30., 0.], [30., 29.]]);
    let b = outline(&[[30., 31.], [30., 60.], [0., 60.], [0., 0.]]);
    let (mut drawing, layer) = scene(vec![a.clone(), b.clone()]).unwrap();
    let command = paint(layer, PaintTarget::Point([15., 15.]), GapTolerance::Small);
    assert_eq!(apply(&mut drawing, command.clone()).unwrap().painted, 1);
    let third = outline(&[[1., -1.], [10., -10.]]);
    let (mut ambiguous, _) = scene(vec![a, b, third]).unwrap();
    assert_eq!(apply(&mut ambiguous, command), Err(SceneError::Paint(PaintError::AmbiguousGap)));
    assert!(!ambiguous.can_undo());
}

#[test]
fn a_pencil_divider_clears_the_old_face_and_undo_reunites_its_paint() {
    let (mut scene, layer) = scene(vec![rectangle([0., 0.], [20., 20.])]).unwrap();
    let target = PaintTarget::Point([5., 5.]);
    apply(&mut scene, paint(layer, target, GapTolerance::None)).unwrap();
    let edit = SceneCommand::AddStroke {
        layer,
        frame: 1,
        stroke: outline(&[[10., 0.], [10., 20.]]),
    };
    assert_eq!(scene.apply(edit).unwrap().cleared_fills, 1);
    assert!(scene.layer(layer).unwrap().fills(DrawingId(1)).is_empty());
    assert!(scene.undo());
    assert_eq!(scene.layer(layer).unwrap().fills(DrawingId(1))[0].rgba, RED);
}

#[test]
fn a_copy_owns_its_fills_and_hidden_or_locked_sources_reject_paint() {
    let (mut scene, layer) = scene(vec![rectangle([0., 0.], [20., 20.])]).unwrap();
    let command = paint(layer, PaintTarget::Point([5., 5.]), GapTolerance::None);
    apply(&mut scene, command.clone()).unwrap();
    let copy = scene
        .apply(SceneCommand::DuplicateLayer {
            id: layer,
            copy_name: "Copy".into(),
        })
        .unwrap()
        .created
        .unwrap();
    let mut recolour = command.clone();
    recolour.layer = copy;
    recolour.rgba = CLEAR;
    apply(&mut scene, recolour).unwrap();
    assert_eq!(scene.layer(layer).unwrap().fills(DrawingId(1))[0].rgba, RED);
    assert_eq!(scene.layer(copy).unwrap().fills(DrawingId(1))[0].rgba, CLEAR);
    scene.apply(SceneCommand::SetVisible(layer, false)).unwrap();
    assert_eq!(apply(&mut scene, command.clone()), Err(SceneError::Paint(PaintError::Hidden)));
    scene.apply(SceneCommand::SetLocked(layer, true)).unwrap();
    assert_eq!(apply(&mut scene, command), Err(SceneError::LayerLocked));
}

#[test]
fn a_subpixel_tip_does_not_prevent_gap_fill_or_unrelated_fills() {
    let (mut drawing, layer) = scene(vec![
        outline(&[[100., 98.], [0.001, 100.], [0., 100.], [100., 100.1]]),
        rectangle([120., 80.], [160., 120.]),
    ])
    .unwrap();
    let before = drawing.layer(layer).unwrap().drawings.clone();
    let gap = GapTolerance::Small;
    let open = PaintTarget::Point([60., 99.5]);
    assert!(apply(&mut drawing, paint(layer, open.clone(), GapTolerance::None)).is_err());
    assert!(!drawing.can_undo());
    let exact = apply(&mut drawing, paint(layer, PaintTarget::Point([130., 95.]), gap)).unwrap();
    assert_eq!((exact.painted, exact.painted_with_gaps), (1, 0));
    let joined = apply(&mut drawing, paint(layer, open, gap)).unwrap();
    assert_eq!((joined.painted, joined.painted_with_gaps), (1, 1));
    let fills = drawing.layer(layer).unwrap().fills(DrawingId(1));
    assert_eq!(fills[1].face.gap_bridges().len(), 1);
    assert!(!fills[1].face.triangles.is_empty());
    assert_eq!(drawing.layer(layer).unwrap().drawings, before);
    assert!(drawing.undo());
    assert_eq!(drawing.layer(layer).unwrap().fills(DrawingId(1)).len(), 1);
    assert!(drawing.redo());
}

#[test]
fn several_over_limit_openings_explain_an_interior_miss_without_filling() {
    for (width, gap, reason) in [
        (13., GapTolerance::Small, PaintError::ExcessiveGap),
        (25., GapTolerance::Large, PaintError::GapBeyondMaximum),
    ] {
        let (mut drawing, layer) = scene(vec![
            outline(&[[width, 0.], [100., 0.], [100., 35.]]),
            outline(&[[100., 35. + width], [100., 100.], [0., 100.], [0., 0.]]),
        ])
        .unwrap();
        let before = drawing.layer(layer).unwrap().clone();
        assert_eq!(
            apply(&mut drawing, paint(layer, PaintTarget::Point([50., 50.]), gap)),
            Err(SceneError::Paint(reason))
        );
        assert_eq!(drawing.layer(layer).unwrap(), &before);
        assert!(!drawing.can_undo());
        assert_eq!(
            apply(&mut drawing, paint(layer, PaintTarget::Point([120., 50.]), gap)),
            Err(SceneError::Paint(PaintError::Exterior))
        );
    }
}
