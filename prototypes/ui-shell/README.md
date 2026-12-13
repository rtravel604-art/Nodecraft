# Nodecraft native UI prototype

**Prototype only.** This is an experimental, separate Cargo workspace that demonstrates the proposed desktop interface. It is not part of Nodecraft's production workspace, it does not open, edit or save real documents, and its layers, strokes and frames are synthetic demonstration data generated in code. Its extra dependency licences are allowed by the root licence policy approved in [ADR 0003](../../docs/adr/0003-native-ui-toolkit.md); that ADR's remaining gates still apply to this prototype.

Design documents: [UI design](../../docs/ui-design.md), [workspace and docking](../../docs/workspace-design.md), [panels](../../docs/panel-design.md), [design system](../../docs/design-system.md), [framework evaluation](../../docs/ui-framework-evaluation.md).

## What it demonstrates

- Default Drawing workspace: menu bar, main toolbar (New, Open, Save, Undo, Redo, workspace selector), tool strip, canvas, tool properties, layers, timeline and status bar.
- Docking for everything below the menu bar, including the main toolbar and tool strip: drag tabs to split, stack or float; resize with splitters; open and close panels from Window ▸ Panels; move a panel to an edge, to a floating window or into another panel's group from the keyboard with Window ▸ Move panel; save a custom workspace (built-in names are reserved); reset a workspace. Five built-in workspaces. Panels that a workspace requires have no close button.
- Five tools (Select, Pencil, Eraser, Paint, Point Edit) with original code-drawn icons, tooltips, shortcuts (V, P, E, K, A) and visible active state. Tool properties follow the active tool and keep each tool's settings.
- Canvas zoom, pan, rotation, camera frame and current frame. Pencil and Eraser act on the prototype scene and leave locked or hidden layers untouched; the other tools say they are not available yet. The eraser removes whole strokes; Tool Properties shows that mode and offers no other until the canvas performs it.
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

## Known limitations

- Floating panels are windows inside the main window. Separate OS windows on other monitors (eframe viewports) are planned.
- Custom workspaces are kept for the session only; they go through the same text format and recovery as a saved file would, but are not written to disk yet.
- Floating groups are not included when a custom workspace is saved.
- Tooltips of icon buttons also appear when the button receives keyboard focus. Window ▸ Move panel ▸ (panel) ▸ Into the group with is the keyboard equivalent of dropping a tab on another group's tab strip.
- The docking library's own text (tab menu, group and floating-window buttons, their tooltips) comes from the message catalogue through egui_dock's translation settings.
- egui 0.38 and egui_dock 0.23 draw some controls without an accessible name (dividers, scroll bars, the tab strip's scroll track) and name floating-window resize handles and colour buttons in English. No library setting covers these, so a plugin (`a11y.rs`, using egui's output hook) gives them catalogue names just before the accessibility tree reaches the platform. It recognises dividers, scroll bars and tab strips by their position in the dock, and the English names by egui 0.38.0's exact strings. A scroll bar or tab strip is named after the group that owns it even when a floating window lies over it: the accessibility tree shows whether a control is inside a floating window, and only that surface's groups are considered. Upgrading either library needs this checked again; the tests fail if a control loses its name or English text returns.
- Remaining library limitations: when a group's tab strip overflows (the narrow tool strip does), egui_dock adds a scroll track that takes keyboard focus but does nothing from the keyboard, and the strip scrolls only with a pointer. Fixing the track needs an egui_dock change.
- Automated AccessKit tests cover tools, layer rows, the canvas, the timeline grid's layer, frame and range text, divider names and toolkit wording. On Linux, the native AT-SPI tree was inspected and keyboard-equivalent actions were run through it. Operation with an actual screen reader (Orca, NVDA, Narrator, VoiceOver) has not been verified.
- Large layer counts and repeated workspace switching need native verification.
- Built and run on Linux x86_64 (X11) only. Windows and macOS builds have not been run. Linux is built for X11 only: on a Wayland desktop the prototype runs through XWayland, which has not been tested, and desktops without XWayland cannot start it. Two egui crates are built from vendored copies with changed manifests ([`vendor/README.md`](vendor/README.md)) so that no Wayland protocol bindings or EGL bindings are built (ADR 0003 option D, route 2). The maintainer approved that route on 2026-12-13 ([issue #10](https://github.com/rtravel604-art/Nodecraft/issues/10#issuecomment-7669263072), gate G4). Windows still needs native verification (G3 and G7). Native Wayland support is a later decision. Distributing a binary is blocked on every platform by the unresolved items in [NOTICE](../../NOTICE).
- Pen pressure settings are shown switched off and disabled, with a "Not available in the prototype" tooltip. Tablet input is outside this implementation.
- The prototype uses a standalone demonstration model. Production engine integration and Select, Paint and Point Edit canvas operations are outside this implementation.
