# Workspace and docking design

This document describes the proposed design. Its production behaviours and accessibility requirements are acceptance criteria. Experimental implementation and verification are tracked in issue #9.

**Status:** Proposed. See [ui-design.md](ui-design.md) for the overall architecture.

## 1. Concepts

| Term | Meaning |
|---|---|
| Panel | A registered UI unit with a stable ID (`panel.layers`), translated title, icon, default placement and "allow multiple" flag. |
| Dock area | A tree of splits (horizontal/vertical, with ratios) whose leaves are tab groups of panels. |
| Floating window | A tab group outside the main dock area; may be a separate OS window on any monitor. |
| Workspace | A named, saved layout: dock tree + floating windows + visible panels + per-panel view settings. |
| Fixed regions | Only the title bar, menu bar and status bar are fixed. The main toolbar and the tool strip are dockable panels (`panel.main_toolbar`, `panel.tools`) like the timeline and every other panel: they can be moved to any edge, tabbed, floated or closed and reopened. A docked toolbar lays itself out horizontally or vertically from the shape of the space it gets. |

## 2. Built-in workspaces

| Workspace | Purpose | Default panels (beyond fixed regions) |
|---|---|---|
| Drawing (default) | Drawing and cleanup | Main toolbar · Tools · Canvas · Tool properties · Layers · Timeline |
| Animation | Timing and review | Canvas · Exposure sheet · Layers · Timeline · Onion-skin settings (in properties) |
| Rigging | Cut-out set-up | Canvas · Rig controls · Node graph · Layers · Timeline · Object properties |
| Compositing | Effects and output | Node graph · Render preview · Object properties · Timeline |
| Audio | Lip-sync and sound | Canvas · Audio and waveform · Exposure sheet · Timeline |
| Custom | User-saved | Anything |

Every template starts with the main toolbar docked at the top and the tool strip at the left. Built-in workspaces are read-only templates. Editing one creates a modified copy shown as "Drawing (modified)", which the user can save under a new name or reset.

## 3. Operations

| Operation | Behaviour |
|---|---|
| Resize | Drag splitters (≥4 px hit area, 8 px with touch); keyboard: focus splitter, arrows move by 8 px, Shift+arrows 32 px. Minimum panel size from tokens. |
| Tab groups | Drag a tab onto another group's tab strip; reorder tabs by drag or Ctrl+Shift+PgUp/PgDn. |
| Split | Drag a tab to an edge of a group; drop preview shows the target half. Menu alternative: Window ▸ Move panel to ▸ left/right/top/bottom. |
| Float | Drag a tab outside the main window, or Window ▸ Float panel. Floating groups become native OS windows (multi-monitor). |
| Collapse | Double-click a tab strip or use the chevron; collapsed groups keep a thin header with the panel titles. |
| Close / reopen | Close button on tabs; reopen from Window ▸ Panels or the panel picker (Ctrl+Shift+P). |
| Switch workspace | Selector in the top toolbar or Window ▸ Workspace; Ctrl+Alt+1…5. |
| Save | Window ▸ Save workspace as…; names must be unique and non-empty. |
| Reset | Window ▸ Reset workspace restores the built-in template. |

Every docking action has a menu or keyboard alternative (drag is never the only way).

## 4. Persistence and recovery

Layouts are stored per user (not in the document) as a versioned file:

```
WorkspaceFile { format: "nodecraft.workspace", version: 1, name, dock: DockTree, floating: Vec<FloatingGroup>, panel_state: Map<PanelId, PanelState> }
```

Loading validates before applying:

1. Unknown version → try migration; otherwise reject.
2. Unknown panel IDs are dropped; duplicate single-instance panels are deduplicated.
3. Split ratios clamped to 0.02–0.95 (slim enough for a docked toolbar); empty tab groups removed; empty tree replaced by the template.
4. Floating windows off every connected monitor are moved to the primary monitor.
5. Required panels for the workspace (the canvas in Drawing) are re-inserted if missing.

If anything had to be repaired, the status bar says "Workspace layout was repaired" and the original file is kept as a backup. If parsing fails entirely, the built-in template loads and the user is told. Loading never panics.

Writes are atomic (write new file, then rename) through the virtual filesystem.

## 5. Implementation notes (egui)

- `nc_ui_model` defines its own layout tree (`Layout`: tab groups, and splits with an axis and a ratio) without toolkit types. Only `nc_shell` converts that tree to and from `egui_dock::DockState<PanelId>`, which it uses while drawing, so no crate except `nc_shell` depends on egui (see [ui-design.md](ui-design.md)).
- The dock's minimum leaf size is lowered so a toolbar leaf can be as thin as its buttons.
- Floating groups use egui_dock's floating windows inside the main window first; native OS windows use eframe viewports (multi-viewport) in a later step.
- Serialisation is our own `WorkspaceFile`, written from and read into the `nc_ui_model` layout tree, so the stored format does not depend on egui_dock internals.
