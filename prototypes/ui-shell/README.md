# Nodecraft native UI prototype

**Prototype only.** This is an experimental, separate Cargo workspace that demonstrates the proposed desktop interface. It is not part of Nodecraft's production workspace, it does not open, edit or save real documents, and its layers, strokes and frames are synthetic demonstration data generated in code. Its extra dependency licences are allowed by the root licence policy approved in [ADR 0003](../../docs/adr/0003-native-ui-toolkit.md); that ADR's remaining gates still apply to this prototype.

Design documents: [UI design](../../docs/ui-design.md), [workspace and docking](../../docs/workspace-design.md), [panels](../../docs/panel-design.md), [design system](../../docs/design-system.md), [framework evaluation](../../docs/ui-framework-evaluation.md).

## What it demonstrates

- Default Drawing workspace: menu bar, main toolbar (New, Open, Save, Undo, Redo, workspace selector), tool strip, canvas, tool properties, layers, timeline and status bar.
- Docking for everything below the menu bar, including the main toolbar and tool strip: drag tabs to split, stack or float; resize with splitters; open and close panels from Window ▸ Panels; move a panel to an edge, to a floating window or into another panel's group from the keyboard with Window ▸ Move panel; save a custom workspace (built-in names are reserved); reset a workspace. Five built-in workspaces. Panels that a workspace requires have no close button.
- Five tools (Select, Pencil, Eraser, Paint, Point Edit) with original code-drawn icons, tooltips, shortcuts (V, P, E, K, A) and visible active state. Tool properties follow the active tool and keep each tool's settings.
- Canvas zoom, pan, rotation, camera frame and current frame. Select, Pencil, Eraser, Paint and Point Edit act on the prototype scene and leave locked or hidden layers untouched. The eraser removes whole strokes.
- Layers and timeline share layer order, active row, row height and a scroll offset. Create, duplicate, rename (F2 or double-click), reorder, hide, lock and delete layers; every change is undoable.
- Playback (Space when no control, the canvas or the timeline grid has focus; on a focused button Space activates the button; dragging with Space held pans the canvas without toggling playback), frame stepping (`,` and `.`), frame rate, timeline zoom and cell selection. Focus the grid to move with the arrows and extend a selection with Shift and the horizontal arrows. Playback never changes the scene.
- Dark and light themes from tested design tokens, a visible focus ring, and accessible names, roles and states.

New, Open and Save are visibly disabled: there is no document model yet (roadmap R-005 to R-007).

## Layout

| Crate | Layer | Purpose |
|---|---|---|
| `nc_theme` | L4, toolkit-free | Design tokens and WCAG contrast checks |
| `nc_ui_model` | L4, toolkit-free | Tool registry and settings, layout model and recovery, layer/timeline view state, message catalogue, and a prototype stand-in for engine commands with undo |
| `nc_shell` | L4 shell | The only crate that depends on egui, eframe and egui_dock |

## Build and run

Requires Rust 1.95 or newer and a user-installed sans serif font. The shell looks for common open fonts, then tries the system's Segoe UI on Windows or Arial on macOS. Set `NODECRAFT_UI_FONT` to select a TrueType or OpenType file. The shell checks the font's structure before use and exits with a message, not a crash, when no usable font is found or the selected file cannot be read or is not a usable font. No fonts are bundled. On Linux the prototype needs an X11 session or XWayland, and `libxkbcommon-x11`.

```sh
cd prototypes/ui-shell
cargo run --release
cargo run --release -- --workspace animation --theme light --tool eraser --frame 12
```

Checks:

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
cargo deny --config ../../deny.toml --target x86_64-pc-windows-msvc check
```

Repeat the last command with `--target x86_64-unknown-linux-gnu` and `--target aarch64-apple-darwin`. A passing `cargo deny` result does not establish licence compliance; see [NOTICE](../../NOTICE) and [DEPENDENCIES.md](DEPENDENCIES.md).

## Paint on the prototype canvas

Press **K**, choose a fill colour and opacity, then click inside a closed region on the active visible, unlocked drawing. Lasso and Rectangle also paint complete regions enclosed by a drag. To define a Rectangle with two clicks, hold Ctrl for the first corner and click the opposite corner. Polygonal Lasso adds vertices with clicks and closes near the first point. Shift+click fills directly while a polygon is idle.

**Target with keyboard** focuses the canvas and lets the arrows move a target. Enter places a point, Shift+Enter fills directly, Ctrl+Enter finishes a polygon and Escape cancels. Paint sets a colour in either an empty or occupied region. Repaint affects existing fills, and Paint Unpainted affects empty regions. Zero opacity still counts as occupied.

Gap Tolerance allows virtual connections up to 0, 12, 18 or 24 scene units. Boundaries use stroke centrelines and ambiguous connections fail safely. Fills render below the drawing's outlines and follow held exposures. A successful gesture is one undo step. A boundary edit can clear a fill as part of the same undo step. The [Paint record](../../docs/notes/prototype-paint.md) covers geometry limits and native Windows verification. Production F-007 remains open.

## Point Edit on the prototype canvas

Press **A**. Click a line to show its points. Square points are sharp, round points have curve handles, and selected points are drawn filled and ringed. Click a point to select it. Shift, or **Add to selection** in Tool properties, adds to the selection, and Ctrl toggles. Click empty canvas to clear. The topmost visible, unlocked, non-transparent line wins, as with Select.

- **Move points:** drag a point. Every selected point moves together.
- **Curve handles:** select a point to show its handles, then drag one to turn it or change its length. With **Linked** handle editing, the opposite handle turns to stay in line and keeps its own length, so the curve stays smooth through the point. **Independent** moves one handle only. Alt switches between the two for one drag.
- **Bend a line:** drag the line between two points. The spot under the pointer follows it, and the points stay where they are.
- **Add points:** double-click a line, or select neighbouring points and press **Add points** to add one halfway between each pair. With Curve type **Smooth** a new point keeps the line's shape. **Corner** adds a sharp point.
- **Remove points:** press Delete or **Delete points**. A line that loses every point is removed.
- **Apply curve type:** makes the selected points smooth (handles along the line through their neighbours) or sharp (handles removed).
- **Smooth strokes:** simplifies every line that has a selected point, or every line shown when no point is selected. Points that **Smoothing** (0 to 100) makes redundant are removed and the rest become smooth points. Higher values remove more points.

**Lasso** (default) selects the points inside a freehand outline. **Rectangle** selects the points inside a box. Both select from every visible, unlocked line on the current frame and work the same way as in Select, including Shift and Ctrl.

With the canvas focused, the arrow keys move the selected points 1 scene pixel along the screen axes, or 10 with Shift. They pan the view only when no point is selected. Ctrl+A selects every point of the lines shown, or of every eligible line when none is shown. Escape cancels a drag or clears the points. The **Show points** checkboxes in Tool properties reach each line from the keyboard. **Previous point** and **Next point** select one point at a time across the lines shown, wrapping at the ends. With one point selected, the **Point**, **Incoming handle** and **Outgoing handle** X and Y fields show its position and its handles' positions in scene pixels. Enter or leaving a field applies it as one undo step, and Escape discards the edit. A handle field follows the Handle editing mode.

A drag previews its result and changes the scene only on release. Each drag, key press, button or double-click is one undo step. Showing and selecting points is not recorded in history. Switching tools, changing frames, starting playback, hiding or locking a layer, or Undo drops points that are no longer editable.

Points and handles are stored beside each line in the prototype scene. Lines that were never point-edited get one sharp point per drawn point, so a long Pencil line starts with many points; **Smooth strokes** reduces them. Curves are cubic and are drawn from 8 to 256 samples per segment, depending on length. Select transforms move points and handles with their line, and duplicated layers keep them. Reshaping a painted outline can clear its fill as part of the same undo step, as other boundary edits do. Line width, colour and opacity stay fixed. This implements [issue #17](https://github.com/rtravel604-art/Nodecraft/issues/17) in the synthetic prototype; the [Point Edit record](../../docs/notes/prototype-point-edit.md) lists its limits and the native Windows checklist. Production curve editing (F-005) remains open.

## Select on the prototype canvas

Press **V**. In Lasso or Rectangle mode, click a stroke to replace the selection or click empty canvas to clear it. The topmost visible, unlocked stroke wins, with later strokes on a layer in front. Shift adds and Ctrl toggles. Fully transparent strokes are excluded. Use the checkboxes in Tool properties to reach overlapping strokes individually by keyboard, or Ctrl+A on the focused canvas to select all eligible strokes. Selection spans layers without changing the drawing layer.

**Lasso** is the default mode. Press and drag a freehand outline around the artwork, then release to close the outline and select.

In **Polygonal Lasso** mode, click to place points around the artwork, then click near the first point to close. A path needs at least three non-collinear points to enclose artwork.

In **Rectangle** mode, drag a box from outside any existing selection and release. All three modes select strokes whose entire centreline lies on or inside the outline. Hold Shift to add or Ctrl to toggle when starting a region. Switching modes cancels an unfinished outline and keeps the current selection.

The shared box encloses the painted strokes, including their width. With the pointer away from the selection, only the outline is visible. Hover inside for the move cursor. Hover near an edge midpoint or corner to reveal its square handle and resize cursor. Drag that handle to scale about the opposite handle position. Hover just outside a corner for the rotation cursor, then drag to rotate about the selection centre. Alt scales about the centre. Shift or **Lock ratio** preserves the current proportions. On small selections the handle positions spread apart while the outline still shows the ink bounds. Escape cancels a preview or clears an idle selection. When the About dialog is open, Escape dismisses it and preserves the selection. Focus or pointer loss and changes to the canvas or editing context also cancel a preview.

Position X and Y give the selection pivot in scene pixels from the camera centre, positive right and down. Rotation is clockwise and wraps into [0°, 360°). Scale is positive (1 to 10,000 percent) along the box axes. Enter or leave a field to apply it, or press Escape to discard. Numeric scaling and both flips use the pivot. Reselecting sets the current geometry as zero rotation and 100 percent scale. Switching tools, changing frames or starting playback clears the selection. Layer rename, active layer changes and workspace changes keep eligible strokes. Hiding, locking or deleting artwork drops affected strokes.

Each completed geometry change is one undo step. Selection alone does not change history. Undo and Redo keep eligible strokes from the current selection and recover its numerical values when the same transform reference is available. A restored erased stroke stays unselected until picked again. Stroke IDs stay with their geometry through transformations and history. Eraser removes whole strokes by ID, and new or duplicated strokes get fresh IDs. Stroke width, colour and opacity stay fixed. Held frames share edits to their drawing. Independent drawings keep their geometry. This implements [issue #16](https://github.com/rtravel604-art/Nodecraft/issues/16) in the synthetic prototype. Production F-006 remains open.

### Original Select verification on Windows x86_64, 2026-12-13

The release build based on a1cad97 was exercised with the generated scene. Windows UI Automation showed the disabled fields before selection and updated counts and values for single and grouped strokes. Native checks included V, Rectangle, group move, rotation and proportional resize, both flip buttons, Undo and Redo, keyboard edits of all five values and Escape. During testing, Tab from Scale X left the linked Scale Y stale. After correction, Tab showed 5% in both fields, zero scale was rejected and one Undo restored 100%.

The shell tests exercise freehand release, polygonal closure, rectangular release, mode switching, modified clicks, rotated views, cancellation, keyboard focus, linked scaling and history. On the three-mode Windows build, all three labels fit the default panel. A Lasso click picked a stroke. Rectangle selected a different stroke on release, and Polygonal Lasso retained that selection until closure, then selected the enclosed stroke. Undo stayed disabled. At that stage, a native freehand loop, every modifier and cursor at different window sizes, screen reader speech and a full native regression pass were still unverified. See [issue #9](https://github.com/rtravel604-art/Nodecraft/issues/9) for prototype review scope.

### Maintainer-confirmed Windows verification, 2026-12-14 to 2026-12-15

- **PR #19, 2026-12-14.** The maintainer confirmed native Windows F9. The PR records Rectangle and Polygonal Lasso, cancellation on mode switch, the idle selection outline, all eight hover resize handles and distinct move, resize and rotation zones in zoomed, rotated views. It also records keyboard transform edits, linked scaling, flips and Windows UI Automation. The original 88-test Windows run and locked release build, independent source review, and the later 89-test run and engineering CI for the About dialog Escape fix are recorded in the [PR verification](https://github.com/rtravel604-art/Nodecraft/pull/19) and [Escape fix discussion](https://github.com/rtravel604-art/Nodecraft/pull/19#discussion_r4908742052).
- **PR #20, 2026-12-15.** The maintainer built and launched the prototype on Windows and verified that Lasso, Rectangle and Polygonal Lasso showed no extra idle pointer marks. With Lock ratio enabled, scale changes remained proportional. Turning it off restored independent Scale X and Scale Y. The final manual regression confirmation covered selection gestures, move, resize handles, rotation, flips, Undo and Redo, mode switching and Escape cancellation. Both flip directions were exercised in the original Windows verification above. [Idle cursor confirmation](https://github.com/rtravel604-art/Nodecraft/pull/20#issuecomment-7734913528), [scaling confirmation](https://github.com/rtravel604-art/Nodecraft/pull/20#issuecomment-7735147303), [final regression confirmation](https://github.com/rtravel604-art/Nodecraft/pull/20#issuecomment-7735158807).
- **PR #20 automated checks and review.** The Rust engineering workflow passed formatting, locked compilation, Clippy, tests and dependency policy jobs. Codex code review reported no findings on `26e528f`. [Engineering CI](https://github.com/rtravel604-art/Nodecraft/actions/runs/49538317506), [code review summary](https://github.com/rtravel604-art/Nodecraft/pull/20#issuecomment-7734762761).

The PR #20 manual checklist covers Select. It gives no separate Pencil or Eraser regression result or breakdown of every gesture, modifier and window size. Select screen reader speech and complete accessibility coverage remain unverified, along with the platform and release items below.

## Known limitations

- Floating panels are windows inside the main window. Separate OS windows on other monitors (eframe viewports) are planned.
- Custom workspaces are kept for the session only; they go through the same text format and recovery as a saved file would, but are not written to disk yet.
- Floating groups are not included when a custom workspace is saved.
- Tooltips of icon buttons also appear when the button receives keyboard focus. Window ▸ Move panel ▸ (panel) ▸ Into the group with is the keyboard equivalent of dropping a tab on another group's tab strip.
- The docking library's own text (tab menu, group and floating-window buttons, their tooltips) comes from the message catalogue through egui_dock's translation settings.
- egui 0.38 and egui_dock 0.23 draw some controls without an accessible name (dividers, scroll bars, the tab strip's scroll track) and name floating-window resize handles and colour buttons in English. No library setting covers these, so a plugin (`a11y.rs`, using egui's output hook) gives them catalogue names just before the accessibility tree reaches the platform. It recognises dividers, scroll bars and tab strips by their position in the dock, and the English names by egui 0.38.0's exact strings. A scroll bar or tab strip is named after the group that owns it even when a floating window lies over it: the accessibility tree shows whether a control is inside a floating window, and only that surface's groups are considered. Upgrading either library needs this checked again; the tests fail if a control loses its name or English text returns.
- Remaining library limitations: when a group's tab strip overflows (the narrow tool strip does), egui_dock adds a scroll track that takes keyboard focus but does nothing from the keyboard, and the strip scrolls only with a pointer. Fixing the track needs an egui_dock change.
- Automated AccessKit tests cover tools, layer rows, the canvas, the timeline grid's layer, frame and range text, divider names and toolkit wording. On Linux, the native AT-SPI tree was inspected and keyboard-equivalent actions were run through it. ADR 0003 records an earlier maintainer Narrator check. Screen reader output for Select remains unverified.
- Large layer counts and repeated workspace switching need native verification.
- Built and run on Linux x86_64 (X11) and Windows x86_64. macOS remains unverified. Linux is built for X11 only: on a Wayland desktop the prototype runs through XWayland, which has not been tested, and desktops without XWayland cannot start it. Two egui crates are built from vendored copies with changed manifests ([`vendor/README.md`](vendor/README.md)) so that no Wayland protocol bindings or EGL bindings are built (ADR 0003 option D, route 2). The maintainer approved that route on 2026-12-13 ([issue #10](https://github.com/rtravel604-art/Nodecraft/issues/10#issuecomment-7669263072), gate G4). See ADR 0003 for Windows gate evidence. Select verification alone does not close release gates. Native Wayland support is a later decision. Distributing a binary is blocked on every platform by the unresolved items in [NOTICE](../../NOTICE).
- Pen pressure settings are shown switched off and disabled, with a "Not available in the prototype" tooltip. Tablet input is outside this implementation.
- The prototype uses a standalone demonstration model. Production engine integration and production curve editing are outside this implementation.
- Point Edit has no native Windows verification and no screen-reader check yet. Points cannot be joined, and lines cannot be split. Tablet input is not used.
