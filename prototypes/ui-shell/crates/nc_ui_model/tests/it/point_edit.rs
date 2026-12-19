//! Point Edit's scene command: one undo step per edit, paths kept in step
//! with the drawn polyline, and no change to ineligible artwork.
use super::*;
use nc_ui_model::path::{Path, Side};
use nc_ui_model::selection::{Target, eligible};
use std::collections::{BTreeMap, BTreeSet};

fn only(scene: &PrototypeScene) -> Option<Target> {
    eligible(scene, 0).map(|(k, _)| k).next()
}

fn stroke(scene: &PrototypeScene, target: Target) -> Option<nc_ui_model::scene::StoredStroke> {
    eligible(scene, 0).find(|(k, _)| *k == target).map(|(_, s)| s.clone())
}

fn edit(target: Target, path: Option<Path>) -> SceneCommand {
    SceneCommand::EditPaths {
        frame: 0,
        edits: BTreeMap::from([(target, path)]),
    }
}

fn undo_depth(scene: &mut PrototypeScene) -> usize {
    let mut n = 0;
    while scene.undo() {
        n += 1;
    }
    for _ in 0..n {
        scene.redo();
    }
    n
}

#[test]
fn a_point_edit_is_one_undo_step_and_keeps_path_and_line_in_step() {
    let line = [[0., 0.], [40., 0.], [80., 0.]];
    let (mut scene, _) = scene(vec![outline(&line)]).unwrap();
    let target = only(&scene).unwrap();
    let mut path = stroke(&scene, target).unwrap().editable_path();
    path.translate_nodes(&BTreeSet::from([1]), [0., 30.]);
    path.make_smooth(&BTreeSet::from([1]));
    path.set_handle(1, Side::Out, [70., 40.], true);
    scene.apply(edit(target, Some(path.clone()))).unwrap();
    let edited = stroke(&scene, target).unwrap();
    assert_eq!(edited.points, path.flatten());
    assert!(edited.points.len() > line.len(), "curved segments are sampled");
    assert_eq!(edited.path.as_deref(), Some(&path));
    assert_eq!(undo_depth(&mut scene), 1);
    assert_eq!(scene.apply(edit(target, Some(path.clone()))), Err(SceneError::NothingToChange));
    assert_eq!(undo_depth(&mut scene), 1, "a rejected edit records no history");

    assert!(scene.undo());
    let restored = stroke(&scene, target).unwrap();
    assert_eq!(restored.points, line);
    assert!(restored.path.is_none());
    assert!(scene.redo());
    assert_eq!(stroke(&scene, target).unwrap().points, path.flatten());
}

#[test]
fn locked_hidden_unexposed_and_invalid_edits_change_nothing() {
    let line = [[0., 0.], [40., 0.]];
    let (mut scene, layer) = scene(vec![outline(&line)]).unwrap();
    let target = only(&scene).unwrap();
    let mut moved = Path::from_polyline(&line);
    moved.translate_nodes(&BTreeSet::from([0]), [5., 5.]);

    scene.apply(SceneCommand::SetLocked(layer, true)).unwrap();
    assert_eq!(scene.apply(edit(target, Some(moved.clone()))), Err(SceneError::LayerLocked));
    assert_eq!(scene.apply(edit(target, None)), Err(SceneError::LayerLocked));
    scene.apply(SceneCommand::SetLocked(layer, false)).unwrap();
    scene.apply(SceneCommand::SetVisible(layer, false)).unwrap();
    assert_eq!(scene.apply(edit(target, Some(moved.clone()))), Err(SceneError::NothingToChange));
    scene.apply(SceneCommand::SetVisible(layer, true)).unwrap();

    let unexposed = SceneCommand::EditPaths {
        frame: 2,
        edits: BTreeMap::from([(target, Some(moved.clone()))]),
    };
    assert_eq!(scene.apply(unexposed), Err(SceneError::NothingToChange));
    let beyond = SceneCommand::EditPaths {
        frame: 9,
        edits: BTreeMap::from([(target, Some(moved.clone()))]),
    };
    assert_eq!(scene.apply(beyond), Err(SceneError::FrameOutOfRange));
    let mut broken = moved.clone();
    broken.nodes[1].handle_in = [f32::NAN, 0.];
    assert_eq!(scene.apply(edit(target, Some(broken))), Err(SceneError::InvalidStroke));
    assert_eq!(scene.apply(edit(target, Some(Path::default()))), Err(SceneError::InvalidStroke));

    assert_eq!(stroke(&scene, target).unwrap().points, line);
    assert!(stroke(&scene, target).unwrap().path.is_none());
}

#[test]
fn deleting_every_point_removes_the_stroke_until_undo() {
    let (mut scene, layer) = scene(vec![outline(&[[0., 0.], [40., 0.]]), outline(&[[0., 9.], [40., 9.]])]).unwrap();
    let target = only(&scene).unwrap();
    let path = stroke(&scene, target).unwrap().editable_path();
    assert!(path.without(&BTreeSet::from([0, 1])).is_none());
    scene.apply(edit(target, None)).unwrap();
    let count = |scene: &PrototypeScene| scene.layer(layer).unwrap().drawings[&DrawingId(1)].len();
    assert_eq!(count(&scene), 1);
    assert!(eligible(&scene, 0).all(|(k, _)| k != target));
    assert!(scene.undo());
    assert_eq!(count(&scene), 2);
    assert_eq!(only(&scene).unwrap(), target, "the restored stroke keeps its identity");
}

#[test]
fn select_transforms_and_layer_copies_carry_edited_curves() {
    let (mut scene, layer) = scene(vec![outline(&[[0., 0.], [40., 0.], [80., 0.]])]).unwrap();
    let target = only(&scene).unwrap();
    let mut path = stroke(&scene, target).unwrap().editable_path();
    path.make_smooth(&BTreeSet::from([1]));
    path.bend(0, 0.5, [0., 25.], true);
    scene.apply(edit(target, Some(path))).unwrap();

    scene.select(0, BTreeSet::from([target]));
    let mut pose = scene.selection().unwrap().pose;
    pose.center[0] += 30.;
    pose.degrees = 90.;
    scene.apply(scene.transform_selection(pose).unwrap()).unwrap();
    let moved = stroke(&scene, target).unwrap();
    let redrawn = moved.path.as_deref().unwrap().flatten();
    assert_eq!(redrawn.len(), moved.points.len());
    for (a, b) in redrawn.iter().zip(&moved.points) {
        assert!((a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3, "{a:?} vs {b:?}");
    }

    scene
        .apply(SceneCommand::DuplicateLayer {
            id: layer,
            copy_name: "Copy".into(),
        })
        .unwrap();
    let copy = &scene.layers()[0];
    let copied = &copy.drawings[&DrawingId(1)][0];
    assert_ne!(copied.id, target.2);
    assert_eq!(copied.path, moved.path);
}

#[test]
fn reshaping_a_painted_outline_clears_its_fill_in_the_same_undo_step() {
    let (mut scene, layer) = scene(vec![rectangle([0., 0.], [40., 40.])]).unwrap();
    apply(&mut scene, paint(layer, PaintTarget::Point([20., 20.]), GapTolerance::None)).unwrap();
    let fills = |scene: &PrototypeScene| scene.layer(layer).unwrap().fills(DrawingId(1)).len();
    assert_eq!(fills(&scene), 1);
    let target = only(&scene).unwrap();
    let mut path = stroke(&scene, target).unwrap().editable_path();
    assert!(path.closed);
    path.translate_nodes(&BTreeSet::from([2]), [30., 30.]);
    let out = scene.apply(edit(target, Some(path))).unwrap();
    assert_eq!(out.cleared_fills, 1);
    assert_eq!(fills(&scene), 0);
    assert!(scene.undo());
    assert_eq!(fills(&scene), 1);
}
