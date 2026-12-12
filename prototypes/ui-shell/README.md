# Nodecraft native UI prototype

**Prototype only.** This is an experimental, separate Cargo workspace that demonstrates the proposed desktop interface. It is not part of Nodecraft's production workspace, it does not open, edit or save real documents, and its layers, strokes and frames are synthetic demonstration data generated in code. Its extra dependency licences are proposed in [ADR 0003](../../docs/adr/0003-native-ui-toolkit.md) and are not approved until that ADR is merged.

Design documents: [UI design](../../docs/ui-design.md), [workspace and docking](../../docs/workspace-design.md), [panels](../../docs/panel-design.md), [design system](../../docs/design-system.md), [framework evaluation](../../docs/ui-framework-evaluation.md).

## What it demonstrates

- Default Drawing workspace: menu bar, main toolbar (New, Open, Save, Undo, Redo, workspace selector), tool strip, canvas, tool properties, layers, timeline and status bar.
- Docking for everything below the menu bar, including the main toolbar and tool strip: drag tabs to split, stack or float; resize with splitters; open and close panels from Window ▸ Panels; save a custom workspace; reset a workspace. Five built-in workspaces.
- Five tools (Select, Pencil, Eraser, Paint, Point Edit) with original code-drawn icons, tooltips, shortcuts (V, P, E, K, A) and visible active state. Tool properties follow the active tool and keep each tool's settings.
- Canvas zoom, pan, rotation, camera frame and current frame. Pencil and Eraser act on the prototype scene; the other tools say they are not available yet.
- Layers and timeline share layer order, active row, row height and vertical scroll. Create, duplicate, rename (F2 or double-click), reorder, hide, lock and delete layers; every change is undoable.
- Playback (Space), frame stepping (`,` and `.`), frame rate, timeline zoom and cell selection. Playback never changes the scene.
- Dark and light themes from tested design tokens, a visible focus ring, and accessible names, roles and states.

New, Open and Save are visibly disabled: there is no document model yet (roadmap R-005 to R-007).

## Layout

| Crate | Layer | Purpose |
|---|---|---|
| `nc_theme` | L4, toolkit-free | Design tokens and WCAG contrast checks |
| `nc_ui_model` | L4, toolkit-free | Tool registry and settings, layout model and recovery, layer/timeline view state, message catalogue, and a prototype stand-in for engine commands with undo |
| `nc_shell` | L4 shell | The only crate that depends on egui, eframe and egui_dock |

## Build and run

Requires Rust 1.95 or newer and an installed open-licensed sans serif font (DejaVu Sans or Noto Sans; or set `NODECRAFT_UI_FONT` to a `.ttf` file). On Linux, X11 sessions also need `libxkbcommon-x11`.

```sh
cd prototypes/ui-shell
cargo run --release
cargo run --release -- --workspace animation --theme light --tool eraser --frame 12
```

Checks:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo deny check
```

## Known limitations

- Floating panels are windows inside the main window. Separate OS windows on other monitors (eframe viewports) are planned.
- Custom workspaces are kept for the session only; they go through the same text format and recovery as a saved file would, but are not written to disk yet.
- Floating groups are not included when a custom workspace is saved.
- Tooltips appear on hover, not yet on keyboard focus. Layer rows expose their active state as a toggled state rather than a list selection.
- The accessibility tree is checked through AccessKit in automated tests; it has not been tested with a screen reader.
- Pen pressure settings are stored but no tablet input is read.
