# Prototype Point Edit · Issue #17

The inputs for this change were [issue #17](https://github.com/rtravel604-art/Nodecraft/issues/17) and the maintainer's written description of the wanted behaviour: reshape lines by moving, adding and removing points, turn and lengthen or shorten curve handles, drag the line between points to change its curve, select with Lasso or Rectangle as in Select, and a Smooth option that smooths selected strokes and removes extra points. The geometry follows textbook cubic Bézier evaluation and subdivision, Catmull–Rom tangents and Ramer–Douglas–Peucker simplification. No proprietary application was run or inspected, no reference implementation was read, and no dependency, asset or file fixture was added. Test geometry is generated in code. See [naming](../feature-names.md).

## Behavior and bounds

- Each stored stroke may carry an editable path: anchors joined by cubic segments, with incoming and outgoing handles stored as scene positions. A handle on its anchor has no effect. `Stroke::points` stays the drawn polyline and is rebuilt from the path on every edit, so rendering, hit testing, Select, Eraser and Paint keep using it unchanged. A stroke without a path is edited as one sharp anchor per polyline point. A polyline that returns to its start with at least three distinct points is a closed path.
- One scene command, `drawing.edit_paths` (`SceneCommand::EditPaths`), replaces the paths of eligible strokes on one frame, or removes a stroke whose every anchor was deleted. It is one undo step. It rejects locked layers, and treats hidden, transparent and unexposed strokes and unchanged paths as nothing to change. Empty paths, more than 4,096 anchors or non-finite coordinates are invalid. A rejected command leaves the scene and history unchanged.
- Curved segments are flattened with 8 to 256 samples, about one per 4 scene units of control-polygon length. Straight segments add no samples, so an unedited line flattens back to its original points.
- Select transforms map anchors and handles with the same pose as the drawn points. Duplicated layers copy paths with the new stroke identities. Paint revalidates affected fills after a point edit and may clear an invalidated fill in the same undo step.
- Smooth strokes flattens the line, simplifies it with a tolerance of 0.2 % to 3 % of the line's bounding-box diagonal (at least 0.05 scene units) as Smoothing goes from 0 to 100, and gives the remaining anchors Catmull–Rom handles. Closed lines keep at least three anchors.
- Point selection, shown lines and drag previews are view state in the shell. They are not saved or recorded in history.

## Windows native verification

Pending maintainer confirmation. From `prototypes/ui-shell` on Windows with the documented Rust toolchain and a usable installed font:

```powershell
cargo build --workspace --release --locked --target x86_64-pc-windows-msvc
cargo run -p nc_shell --release --locked --target x86_64-pc-windows-msvc -- --tool point-edit
```

| Check | Native walkthrough |
| --- | --- |
| Activation and selection | Toolbar and A. Click a line to show its points, click points with and without Shift and Ctrl and with Add to selection, Lasso and Rectangle, clearing with an empty click and Escape. |
| Reshaping | Move one and several points, turn and lengthen handles in Linked and Independent modes and with Alt, bend a straight and a curved segment, double-click to add Smooth and Corner points, Add points, Apply curve type, Delete points down to an empty line, Smooth strokes at 0, 50 and 100 on the sun, the hills and a long Pencil line. |
| View and history | Repeat in zoomed, panned and rotated views. Undo and Redo each step. Check hidden, locked, held and independent drawings, playback, frame changes, tool switches and Select transforms after point edits. Check a painted closed outline. |
| Access | Arrow keys with and without Shift, Delete, Ctrl+A, Show points checkboxes, Previous point and Next point, the six position fields (including invalid input and Escape) and every button from the keyboard. Confirm focus, names and announcements in Windows UI Automation and record screen-reader behaviour. Check both themes. Inspect the accessibility tree whenever taking a verification screenshot. |

Record the candidate revision, Windows and assistive technology versions, actual observations and any unavailable checks. Keep raw logs and local reports out of Git.

## Checks available without Windows

- The workspace passes `cargo check` and `cargo clippy -D warnings` for `x86_64-pc-windows-msvc` on Linux. This only shows that it compiles for Windows; it does not run it.
- An automated test inspects the AccessKit tree that egui hands to Windows UI Automation and Linux AT-SPI. The buttons, the six position fields, the selection modes and the Show points checkboxes have names that start with their visible labels. Buttons and fields are disabled when they have nothing to act on. The fields carry the selected point's coordinates as values. The selected-point count is a polite live region, and the canvas name includes it. This checks what the toolkit is given, not what Narrator or another screen reader says.
- Another test reaches the position fields with Tab alone and edits a point and a handle, including invalid input.

## Linux check during development

The release build was run under a virtual X11 display on Linux x86_64 with software OpenGL and driven by synthetic pointer input: a ground-line bend, showing the sun's points, a Lasso selection of all 32 sun points, Smooth strokes (32 to about 14 smooth points), selecting a point and dragging a linked handle all behaved as described. The virtual display had no window manager, so the window was given keyboard focus explicitly. This is not native Windows verification, and screen-reader output was not checked.
