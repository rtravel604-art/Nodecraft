# Nodecraft UI design

This document describes the proposed design. Its production behaviours and accessibility requirements are acceptance criteria. Experimental implementation and verification are tracked in issue #9.

**Status:** Proposed. Nothing described here is implemented in the production workspace. A prototype, where it exists, is labelled prototype-only and does not edit real documents.

Related: [workspace-design.md](workspace-design.md), [panel-design.md](panel-design.md), [design-system.md](design-system.md), [architecture.md](architecture.md), [ui-parity.md](ui-parity.md).

## 1. Goals

- An original, calm, professional desktop interface for frame-by-frame and cut-out animation.
- The drawing workspace shows only what drawing needs; every other panel is one action away.
- Every control works from the keyboard, exposes its role, name and state to assistive technology, and shows visible focus.
- The interface never edits the document directly. It issues registered engine commands, the same ones the CLI and agent adapters use.

Familiar desktop conventions (tool strip on the left, properties on the right, layers and timeline at the bottom) inform the arrangement, as permitted by AGENTS.md §2.12. Icons, colours, wording and proportions are our own.

## 2. Component architecture (L4 only)

All crates below sit in L4 (Application). Only `nc_shell` depends on the UI toolkit; everything else is toolkit-free and unit-testable.

| Crate (proposed) | Responsibility | Depends on |
|---|---|---|
| `nc_ui_model` | View-models: workspace layout tree, panel registry, tool registry, tool settings, layer/timeline view state, selection mirrors. Pure data + reducers. | engine (L3) command API, `nc_i18n` |
| `nc_ui_commands` | Maps UI intents (button, shortcut, menu) to engine command IDs; keymap and shortcut resolution; UI-only commands (switch workspace, toggle theme). | L3, `nc_ui_model` |
| `nc_theme` | Design tokens (colour, type, spacing, radius, motion), light and dark themes, contrast checks. | none |
| `nc_i18n` | Message catalogue lookup; every visible string goes through it. | none |
| `nc_icons` | Original icons drawn as code (vector paths), sized from tokens. | L0 geometry |
| `nc_shell` | The only toolkit crate: window, menus, docking host, widgets, canvas surface, accessibility wiring. | all of the above + toolkit |

Rules:

1. Panels render from view-models and emit `UiIntent` values. They hold no document data of their own beyond transient view state (scroll offset, hover).
2. `UiIntent` → `nc_ui_commands` → engine command (validated, undoable) → new engine state → view-models refreshed.
3. The layer list and the timeline read the **same** ordered layer list; they never keep separate orders.
4. A layering check (R-002/R-003) fails the build if any crate other than `nc_shell` depends on the toolkit.

### Module map inside `nc_shell`

`app` (lifecycle), `workspace` (docking host bindings), `panels/*` (one module per panel), `toolbars` (dockable main toolbar and tool strip), `tool_props` (property forms), `canvas` (view transform, hit-testing, overlay drawing), `widgets` (design-system components), `input` (pointer, pen, keyboard routing), `a11y` (roles and names for custom widgets).

## 3. Default Drawing workspace

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ Title bar: Nodecraft — scene name                                             │
├──────────────────────────────────────────────────────────────────────────────┤
│ Menu: File Edit View Drawing Animation Layer Window Help                     │
├──────────────────────────────────────────────────────────────────────────────┤
│ [New][Open][Save] │ [Undo][Redo] │                    Workspace: [Drawing ▾]  │
├────┬────────────────────────────────────────────────────┬────────────────────┤
│ ▣  │                                                    │ Tool properties    │
│ ✎  │                                                    │ (follows active    │
│ ⌫  │              Drawing canvas                        │  tool)             │
│ ◍  │      camera frame, artwork, overlays               │                    │
│ ⌖  │                                                    │                    │
├────┴──────────────┬─────────────────────────────────────┴────────────────────┤
│ Layers            │ Timeline  1   5   10   15   20   25   30 …              │
│ ☐ 🔒 Character    │ ████▏████▏    ████████▏                                  │
│ ☐ 🔒 Background   │ ██████████████████████████▏                              │
│ [+][⧉][−][↑][↓]   │ ⏮ ◀ ▶ ▶▶ ⏭   24 fps   zoom ─●─                            │
├───────────────────┴──────────────────────────────────────────────────────────┤
│ Status: Ready │ Frame 12 / 48 │ Zoom 100% │ Canvas 1920 × 1080                 │
└──────────────────────────────────────────────────────────────────────────────┘
```

Approximate default proportions at 1600×900 logical px: tool strip 50 px; properties 280 px; bottom area 30 % of height; layers 260 px wide. All are resizable and stored per workspace.

**Everything below the menu bar is dockable**, including the main toolbar (New … workspace selector) and the tool strip. Each has its own tab, so it can be dragged to any edge of any panel group, stacked as a tab, floated, or closed and reopened from Window ▸ Panels. Toolbars switch between horizontal and vertical arrangement to fit where they are docked. Only the menu bar and the status bar are fixed.

## 4. Tools

| Order | Label (proposed) | Internal ID | Shortcut | Purpose |
|---|---|---|---|---|
| 1 | Select | `tool.select` | V | Pick and transform strokes and shapes |
| 2 | Pencil | `tool.pencil` | P | Draw vector strokes |
| 3 | Eraser | `tool.eraser` | E | Remove parts of strokes |
| 4 | Paint | `tool.paint` | K | Fill closed regions |
| 5 | Point Edit | `tool.contour_edit` | A | Edit curve points and handles |

Naming note: the brief's working name "Contour Editor" may be a distinctive vendor feature name. Under AGENTS.md §2.6 the visible label is proposed as **Point Edit**, keeping `tool.contour_edit` as the internal ID and "contour" as a hidden search alias. Trademark and common-use checks are **not yet performed** and must be recorded in feature-names.md before release. Shortcuts are proposals and fully remappable.

Each tool button: original icon, tooltip "Label (Shortcut)" plus one-line description, toggle role with `pressed` state, active state shown by a filled background **and** an accent bar (not colour alone).

### Tool properties

The properties panel shows the form for the active tool. Each tool's settings live in `ToolSettings` inside `nc_ui_model`, keyed by tool ID, so switching tools never resets another tool's values. Settings persist with the workspace preferences, not the document.

| Tool | Setting | Control | Range / values (proposed) |
|---|---|---|---|
| Select | Selection mode | Segmented | Lasso traces on drag, Polygonal Lasso adds points on click, and Rectangle draws a box on drag |
| | Position X / Y | Numeric inputs | px, document units |
| | Rotation | Numeric input and drag just outside a box corner, indicated by the rotation cursor | Clockwise, [0°, 360°) |
| | Scale X / Y, lock ratio | Numeric + checkbox | 1…10 000 % |
| | Flip Horizontal / Flip Vertical | Buttons | About selection centre |
| Pencil | Stroke size | Slider + numeric | 0.5…200 px |
| | Colour | Swatch → palette popover | palette entry |
| | Opacity | Slider + numeric | 0…100 % |
| | Smoothing | Slider | 0…100 |
| | Pen pressure → size | Checkbox | on/off |
| Eraser | Size | Slider + numeric | 1…400 px |
| | Erasing mode | Dropdown | Whole stroke, Partial |
| | Pen pressure → size | Checkbox | on/off |
| Paint | Fill colour, Fill opacity | Swatch and slider | RGB and alpha |
| | Selection mode | Dropdown | Lasso, Rectangle, Polygonal Lasso |
| | Paint mode | Dropdown | Paint, Repaint, Paint Unpainted |
| | Gap tolerance | Dropdown | None, Small, Medium, Large |
| Point Edit | Point selection | Segmented | Single, Add to selection |
| | Curve type | Segmented | Smooth, Corner |
| | Handle editing | Dropdown | Linked, Independent |

The Select tool's position, rotation and scale fields show the current selection's values and are disabled with the reason "Nothing selected" when empty; edits become `transform_selection` commands.

The [prototype Paint interaction](../prototypes/ui-shell/README.md#paint-on-the-prototype-canvas) operates on closed faces of one drawing. Polygonal Lasso reserves ordinary clicks for vertices and uses a modified click for direct filling. Area gestures require complete containment.

The prototype uses a plain crosshair in idle region-selection areas and the default pointer over pickable strokes in Lasso and Rectangle, outside transform zones. All three selection modes show an outline around the painted bounds when a selection is idle. Hover inside for the move cursor, at an edge midpoint or corner to reveal one square resize handle and its cursor, or just outside a corner for the rotation cursor. The active resize handle stays visible during its drag. A region gesture shows its path or box as it progresses. Polygonal Lasso marks its starting point and snaps the preview to it when the path can close.

The [prototype Select contract](../prototypes/ui-shell/README.md#select-on-the-prototype-canvas) defines eligibility, polygon closure, region containment, selection modifiers, keyboard access and cancellation when the editing context changes. Regions test the full centreline with inclusive boundaries. Transform bounds account for fixed ink width independently of geometry scale. The synthetic scene stores stable stroke IDs, initial local points and one shared pose. The opposite handle position stays fixed during scaling unless Alt is down, which anchors the selection centre. With Lock ratio off, Scale X and Scale Y can change independently. Lock ratio couples both fields and constrains drag scaling to the current proportions. Shift also constrains proportions during a drag. Numeric scale, rotation and flips keep the pivot fixed. Reselection resets the relative axes and values. A drag preview changes only the view until release. The scene validates the targets and selection revision before applying a transform. Undo and Redo retain currently selected eligible strokes and restore their numerical pose when the same reference is available. Exposures of one drawing share transformed strokes.

## 5. Interaction specifications: layers and timeline

Both panels render one shared `LayerRows` view-model:

```
LayerRows { rows: Vec<LayerRow>, active: Option<LayerId>, row_height: f32, scroll_y: f32 }
LayerRow  { id, name, kind: Vector, visible, locked, exposures: Vec<ExposureSpan> }
```

| Behaviour | Specification |
|---|---|
| Order | Top row = front-most layer. Both panels iterate `rows` in the same order. |
| Row height | One token (`size.row.layer`, default 28 px); both panels use it. Timeline zoom changes column width only. |
| Vertical scroll | A single `scroll_y` drives both panels; scrolling either updates it. |
| Active layer | Click a layer row or any timeline cell in that row. Both highlight the row (background + left marker). |
| Create | "New vector layer" (button, menu, Ctrl+Shift+N) inserts above the active layer, names it "Layer N", makes it active, scrolls into view. |
| Delete | Deletes the active layer after confirmation if it has drawings; active moves to the row below, else above. Disabled when only one layer remains. |
| Rename | Double-click, F2 or menu; inline text field; Enter commits, Esc cancels; empty names rejected. |
| Duplicate | Copies the layer above itself, named "copy of …" (translatable). |
| Reorder | Up/down buttons, Alt+↑/↓, or drag a row; drop indicator line shown in both panels. |
| Visibility / lock | Toggle buttons with icon **and** state text in the accessible name. Locked layers reject drawing tools with a status message. |
| Frames | Columns numbered from 1. Each cell is exposure start, exposure hold or empty, drawn distinctly by shape as well as colour. |
| Frame selection | Click selects a cell; Shift-click extends a range in one row; Ctrl-click toggles. |
| Playhead | Vertical line spanning all rows; drag in the ruler, or ←/→ for previous/next frame, Home/End for first/last. |
| Playback | First, previous, play/pause (Space), next, last; loop toggle; frame-rate field (1–120). Playback never changes the document. |
| Zoom | Ctrl+scroll or slider: column width 6–48 px. |
| Scroll | Horizontal scroll moves frames only; the layers panel does not scroll horizontally. |

Every change above that touches the document (create, delete, rename, duplicate, reorder, visibility, lock, exposures) is an engine command and therefore undoable. Active row, scroll, zoom and playhead are view state.

## 6. Canvas

- View transform = pan (2D), zoom (2 %–6400 %), rotation (any angle, 15° snap with Shift). It is view state, never document state.
- Camera frame: the scene's output rectangle drawn as a bordered region; outside area dimmed.
- Current frame shown in the corner overlay and status bar.
- Input: middle-drag or Space+drag pans, Ctrl+scroll zooms around the pointer, Shift+R/Shift+drag rotates, `0` resets, `1` fits camera.
- Drawing input goes through the active tool's handler, which turns gestures into commands (e.g. `add_stroke`). In the prototype, strokes are kept in a prototype-only scratch list and the UI says so.
- Accessibility: the canvas has role `canvas`, name "Drawing canvas, frame N", and a text description of the view (zoom, rotation). Keyboard users can pan with arrow keys when the canvas has focus.

## 7. Accessibility requirements

From AGENTS.md §4 and the Craft accessibility standard:

1. Every control is reachable with Tab/Shift+Tab in reading order; panels are F6 regions.
2. Focus ring: 2 px `color.focus` outline with 2 px offset, ≥3:1 against both the control and its background.
3. Accessible names start with the visible label; toggles expose pressed/checked state; disabled controls expose a reason where possible.
4. Text contrast ≥4.5:1; meaningful non-text contrast ≥3:1, in both themes (checked by a unit test on the token table).
5. State never by colour alone (active tool, selected cell, locked layer each have a shape or icon cue).
6. Announcements for asynchronous results: layer created/deleted, save complete, errors.
7. No keyboard traps; Esc closes popovers and returns focus to the opener.
8. Respect OS reduced-motion and text scale; UI scale 100–300 %.

## 8. Localisation and high DPI

All strings via `nc_i18n` keys (e.g. `tool.pencil.label`). Layouts tolerate 40 % longer text and right-to-left mirroring is planned. Sizes are logical pixels scaled by the OS factor; icons are vector so they stay sharp at every scale.

## 9. Acceptance criteria for the UI shell (R-009 / F-001)

- [ ] Default Drawing workspace opens with the layout in §3 at 1280×720 and above without overlap.
- [ ] All five tools selectable by click and shortcut; active state visible; tooltips present.
- [ ] Properties panel switches with the tool and keeps each tool's values.
- [ ] Creating, duplicating, reordering and deleting layers updates layers and timeline identically (automated test on the shared view-model).
- [ ] Layers and timeline share row height and vertical scroll.
- [ ] Panels, the main toolbar and the tool strip resize, dock, tab, float and restore; invalid saved layouts fall back to default with a message.
- [ ] Light and dark themes pass the contrast test.
- [ ] Every control is keyboard reachable and appears in the accessibility tree with role, name and state.
- [ ] No string literal reaches the screen without the translation layer.
- [ ] `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, `cargo deny check` pass; results recorded in the PR.
