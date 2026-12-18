// SPDX-License-Identifier: MIT OR Apache-2.0
// Review-only original geometry. All inputs are generated below without external assets.
use nc_ui_model::paint::{PaintError, PaintTarget};
use nc_ui_model::scene::{DrawingId, LayerId, Outcome, PaintCommand, PrototypeScene, SceneCommand, SceneError, Stroke};
use nc_ui_model::selection::Target;
use nc_ui_model::tools::{FillMode, GapTolerance};

const DRAWING: DrawingId = DrawingId(1);
const COLOUR: [u8; 4] = [192, 32, 48, 128];
const REPAINT: [u8; 4] = [16, 64, 224, 192];

fn stroke(points: impl Into<Vec<[f32; 2]>>) -> Stroke {
    Stroke {
        points: points.into(),
        width: 1.,
        rgba: [0, 0, 0, 255],
    }
}

fn square() -> Stroke {
    stroke([[-4., -4.], [4., -4.], [4., 4.], [-4., 4.], [-4., -4.]])
}

fn scene(strokes: Vec<Stroke>) -> Option<(PrototypeScene, LayerId)> {
    let mut scene = PrototypeScene::empty(3);
    let layer = scene
        .apply(SceneCommand::CreateVectorLayer {
            name: "Fixture".into(),
            above: None,
        })
        .ok()?
        .created?;
    scene.demo_expose(layer, 0..2, DRAWING, strokes);
    scene.clear_history();
    Some((scene, layer))
}

fn paint(
    scene: &mut PrototypeScene,
    layer: LayerId,
    target: PaintTarget,
    gap: GapTolerance,
    mode: FillMode,
    rgba: [u8; 4],
) -> Result<Outcome, SceneError> {
    scene.apply(SceneCommand::Paint(PaintCommand {
        layer,
        frame: 0,
        drawing: DRAWING,
        target,
        gap,
        mode,
        rgba,
    }))
}

fn area(extent: f32) -> PaintTarget {
    PaintTarget::Area(vec![[-extent, -extent], [extent, -extent], [extent, extent], [-extent, extent]])
}

fn diagonal_notch() -> Stroke {
    let vertices = [
        [-60., -60.],
        [60., -60.],
        [60., 60.],
        [20., 60.],
        [20., -20.],
        [-20., -20.],
        [-20., 60.],
        [-60., 60.],
        [-60., -60.],
    ];
    let mut points = Vec::new();
    for (&[x, y], &[u, v]) in vertices.iter().zip(vertices.iter().skip(1)) {
        for index in 0..136 {
            let t = index as f32 / 136.;
            let a = x + (u - x) * t;
            let b = y + (v - y) * t;
            points.push([a + b, b - a]);
        }
    }
    if let Some(&first) = points.first() {
        points.push(first);
    }
    stroke(points)
}

#[test]
fn a_diagonally_open_notch_does_not_affect_exact_paint() {
    let mut results = Vec::new();
    for target in [PaintTarget::Point([0., 0.]), area(6.)] {
        let (mut clean, layer) = scene(vec![square()]).unwrap();
        assert_eq!(
            paint(&mut clean, layer, target.clone(), GapTolerance::None, FillMode::Both, COLOUR)
                .unwrap()
                .painted,
            1
        );
        for strokes in [vec![square(), diagonal_notch()], vec![diagonal_notch(), square()]] {
            let (mut crowded, layer) = scene(strokes).unwrap();
            let before = crowded.layer(layer).unwrap().clone();
            let result = paint(&mut crowded, layer, target.clone(), GapTolerance::None, FillMode::Both, COLOUR);
            if result.is_err() {
                assert_eq!(crowded.layer(layer).unwrap().clone(), before);
                assert!(!crowded.can_undo());
            }
            println!("{target:?}: {result:?}");
            results.push(result.map(|o| o.painted));
        }
    }
    assert_eq!(results, [const { Ok(1) }; 4]);
}

#[test]
fn an_unrelated_notch_can_extend_outside_the_paint_coordinate_range() {
    let outside = stroke(
        diagonal_notch()
            .points
            .into_iter()
            .map(|p| p.map(|v| v * 10_000.))
            .collect::<Vec<_>>(),
    );
    for strokes in [vec![square(), outside.clone()], vec![outside, square()]] {
        let (mut scene, layer) = scene(strokes).unwrap();
        let before = scene.layer(layer).unwrap().clone();
        let result = paint(
            &mut scene,
            layer,
            PaintTarget::Point([0., 0.]),
            GapTolerance::None,
            FillMode::Both,
            COLOUR,
        );
        assert_eq!(result.map(|outcome| outcome.painted), Ok(1));
        assert_eq!(scene.layer(layer).unwrap().drawings, before.drawings);
        assert!(scene.undo());
        assert_eq!(scene.layer(layer).unwrap(), &before);
    }
}

#[test]
fn a_noncontributing_notch_does_not_block_a_complete_boundary_move() {
    let mut results = Vec::new();
    for crowded in [false, true] {
        let (mut scene, layer) = scene(vec![square()]).unwrap();
        paint(
            &mut scene,
            layer,
            PaintTarget::Point([0., 0.]),
            GapTolerance::None,
            FillMode::Both,
            COLOUR,
        )
        .unwrap();
        let fill = scene.layer(layer).unwrap().fills(DRAWING)[0].clone();
        if crowded {
            scene
                .apply(SceneCommand::AddStroke {
                    layer,
                    frame: 0,
                    stroke: diagonal_notch(),
                })
                .unwrap();
            assert_eq!(scene.layer(layer).unwrap().fills(DRAWING)[0], fill);
        }
        let id = scene.layer(layer).unwrap().drawings[&DRAWING][0].id;
        scene.select(0, [Target(layer, DRAWING, id)].into());
        let mut pose = scene.selection().unwrap().pose;
        pose.center[0] += 3.;
        let command = scene.transform_selection(pose).unwrap();
        scene.clear_history();
        let before = scene.layer(layer).unwrap().clone();
        let result = scene.apply(command);
        if result.is_err() {
            assert_eq!(scene.layer(layer).unwrap().clone(), before);
            assert!(!scene.can_undo());
        } else {
            let after = scene.layer(layer).unwrap().fills(DRAWING)[0].clone();
            assert_eq!((after.id, after.rgba), (fill.id, fill.rgba));
            assert_ne!(after.face, fill.face);
        }
        println!("move, crowded={crowded}: {result:?}");
        results.push(result.map(|o| o.cleared_fills));
    }
    assert_eq!(results, [Ok(0), Ok(0)]);
}

#[test]
fn adding_moving_and_erasing_unrelated_art_preserves_stored_fill() {
    let (mut scene, layer) = scene(vec![square()]).unwrap();
    paint(
        &mut scene,
        layer,
        PaintTarget::Point([0., 0.]),
        GapTolerance::None,
        FillMode::Both,
        COLOUR,
    )
    .unwrap();
    let original = scene.layer(layer).unwrap().fills(DRAWING)[0].clone();
    let add = SceneCommand::AddStroke {
        layer,
        frame: 0,
        stroke: diagonal_notch(),
    };
    assert_eq!(scene.apply(add).unwrap().cleared_fills, 0);
    assert_eq!(scene.layer(layer).unwrap().fills(DRAWING)[0], original);
    let id = scene.layer(layer).unwrap().drawings[&DRAWING][1].id;
    scene.select(0, [Target(layer, DRAWING, id)].into());
    let mut pose = scene.selection().unwrap().pose;
    pose.center[1] += 2.;
    let command = scene.transform_selection(pose).unwrap();
    assert_eq!(scene.apply(command).unwrap().cleared_fills, 0);
    assert_eq!(scene.layer(layer).unwrap().fills(DRAWING)[0], original);
    let erase = SceneCommand::RemoveStrokes {
        layer,
        frame: 0,
        ids: [id].into(),
    };
    assert_eq!(scene.apply(erase).unwrap().cleared_fills, 0);
    assert_eq!(scene.layer(layer).unwrap().fills(DRAWING)[0], original);
    assert!(scene.undo());
    assert_eq!(scene.layer(layer).unwrap().drawings[&DRAWING].len(), 2);
    assert_eq!(scene.layer(layer).unwrap().fills(DRAWING)[0], original);
    assert!(scene.redo());
    assert_eq!(scene.layer(layer).unwrap().drawings[&DRAWING].len(), 1);
    assert_eq!(scene.layer(layer).unwrap().fills(DRAWING)[0], original);
}

#[test]
fn unrelated_open_strokes_do_not_consume_the_assisted_point_budget() {
    let mut results = Vec::new();
    let outlines = [
        (
            "endpoint pair",
            stroke([[4., 0.], [40., 0.], [40., 40.], [0., 40.], [0., 0.]]),
            [20., 20.],
        ),
        (
            "directional side",
            stroke([[20., 2.], [20., 60.], [60., 60.], [60., 0.], [0., 0.]]),
            [30., 20.],
        ),
    ];
    for (kind, gapped, click) in outlines {
        for (gap, spacing) in [(GapTolerance::Small, 20.), (GapTolerance::Medium, 30.), (GapTolerance::Large, 40.)] {
            let remote = stroke((0..=1088).map(|i| [-spacing - i as f32, 0.]).collect::<Vec<_>>());
            let target = PaintTarget::Point(click);
            let (mut clean, layer) = scene(vec![gapped.clone()]).unwrap();
            assert_eq!(
                paint(&mut clean, layer, target.clone(), gap, FillMode::Both, COLOUR)
                    .unwrap()
                    .painted_with_gaps,
                1
            );
            let control = &clean.layer(layer).unwrap().fills(DRAWING)[0].face;
            for strokes in [vec![gapped.clone(), remote.clone()], vec![remote.clone(), gapped.clone()]] {
                let (mut crowded, layer) = scene(strokes).unwrap();
                let before = crowded.layer(layer).unwrap().clone();
                let result = paint(&mut crowded, layer, target.clone(), gap, FillMode::Both, COLOUR);
                if result.is_err() {
                    assert_eq!(crowded.layer(layer).unwrap().clone(), before);
                    assert!(!crowded.can_undo());
                } else {
                    let after = crowded.layer(layer).unwrap().clone();
                    let face = &after.fills(DRAWING)[0].face;
                    assert_eq!(face.triangles, control.triangles);
                    assert!(face.gap_bridges().eq(control.gap_bridges()));
                    assert_eq!(after.drawings, before.drawings);
                    assert!(crowded.undo());
                    assert_eq!(crowded.layer(layer).unwrap(), &before);
                    assert!(crowded.redo());
                    assert_eq!(crowded.layer(layer).unwrap(), &after);
                    crowded.clear_history();
                    let exterior = PaintTarget::Point([20., -8.]);
                    assert!(paint(&mut crowded, layer, exterior, gap, FillMode::Both, REPAINT).is_err());
                    assert_eq!(crowded.layer(layer).unwrap(), &after);
                    assert!(!crowded.can_undo());
                }
                println!("{kind}, {gap:?}, distance {spacing}: {result:?}");
                results.push(result.map(|o| o.painted_with_gaps));
            }
        }
    }
    assert_eq!(results, [const { Ok(1) }; 12]);
}

#[test]
fn area_repaint_can_recolour_a_stored_face_with_unpainted_complex_art_in_the_mask() {
    let mut results = Vec::new();
    for crowded in [false, true] {
        let mut strokes = vec![square()];
        if crowded {
            strokes.push(stroke(
                (0..=1088).map(|i| [50. + i as f32, 40. + (i % 2) as f32]).collect::<Vec<_>>(),
            ));
        }
        for reversed in [false, true] {
            if reversed {
                strokes.reverse();
            }
            let (mut scene, layer) = scene(strokes.clone()).unwrap();
            let target = PaintTarget::Point([0., 0.]);
            paint(&mut scene, layer, target.clone(), GapTolerance::None, FillMode::Both, COLOUR).unwrap();
            scene.clear_history();
            let before = scene.layer(layer).unwrap().clone();
            let result = paint(&mut scene, layer, area(1200.), GapTolerance::None, FillMode::Recolour, REPAINT);
            if result == Err(SceneError::Paint(PaintError::Complexity)) {
                assert_eq!(scene.layer(layer).unwrap(), &before);
                assert!(!scene.can_undo());
                assert_eq!(
                    paint(&mut scene, layer, target, GapTolerance::None, FillMode::Recolour, REPAINT)
                        .unwrap()
                        .repainted,
                    1
                );
            } else {
                let after = scene.layer(layer).unwrap().clone();
                let fill = &after.fills(DRAWING)[0];
                assert_eq!(fill.id, before.fills(DRAWING)[0].id);
                assert_eq!(fill.face, before.fills(DRAWING)[0].face);
                assert_eq!(fill.rgba, REPAINT);
                assert_eq!(after.drawings, before.drawings);
                assert!(scene.undo());
                assert_eq!(scene.layer(layer).unwrap(), &before);
                assert!(scene.redo());
                assert_eq!(scene.layer(layer).unwrap(), &after);
                assert!(!scene.can_redo());
            }
            println!("area repaint, crowded={crowded}, reversed={reversed}: {result:?}");
            results.push(result.map(|o| o.repainted));
        }
    }
    assert_eq!(results, [const { Ok(1) }; 4]);
}
