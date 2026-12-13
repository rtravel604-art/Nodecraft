# Panel design

This document describes the proposed design. Its production behaviours and accessibility requirements are acceptance criteria. Experimental implementation and verification are tracked in issue #9.

**Status:** Proposed. Panels in **bold** are in the default Drawing workspace; others are registered but hidden until opened or a workspace shows them.

## Panel registry contract

```
PanelDescriptor { id: PanelId, title_key: MsgKey, icon: IconId, category, default_area: Area, multiple: bool, min_size: Vec2 }
trait PanelView { fn ui(&mut self, ctx: &PanelCtx, ui: &mut Ui) -> Vec<UiIntent>; fn a11y_label(&self) -> String; }
```

Panels receive read-only view-models and return intents. A panel that has no engine support yet shows an empty state that says so ("Not available yet"), never fake data presented as real.

## Panels

| Panel | ID | Purpose | Key contents | Default |
|---|---|---|---|---|
| **Main toolbar** | `panel.main_toolbar` | File, history, workspace and theme actions | New, Open, Save, Undo, Redo, workspace selector, theme | Top |
| **Tools** | `panel.tools` | Tool strip | Five tools, horizontal or vertical | Left |
| **Drawing canvas** | `panel.canvas` | Draw and edit artwork | View transform, camera frame, overlays, current frame | Centre |
| **Tool properties** | `panel.tool_props` | Settings for the active tool | Per-tool form ([ui-design.md §4](ui-design.md)) | Right |
| **Layers** | `panel.layers` | Layer list and actions | Rows, visibility, lock, add/duplicate/delete/reorder | Bottom-left |
| **Timeline** | `panel.timeline` | Frames and exposures over time | Ruler, tracks, playhead, transport, fps, zoom | Bottom, right of layers |
| Camera view | `panel.camera` | Final framing through the scene camera | Read-only view, safe-area guides | Animation |
| Exposure sheet | `panel.exposure_sheet` | Vertical frame-by-layer grid | Same data as timeline, frames as rows | Animation, Audio |
| Colour palette | `panel.palette` | Palette swatches and editing | Swatches, add/edit, RGB/HSV fields | Floating or right tab |
| Drawing library | `panel.drawing_library` | Drawings in the current layer | Thumbnails, rename, substitute | Right tab |
| Asset library | `panel.asset_library` | Reusable items across scenes | Folders, search, drag to canvas | Right tab |
| Node graph | `panel.node_graph` | Processing nodes and connections | Nodes, ports, links, minimap | Rigging, Compositing |
| Object properties | `panel.object_props` | Properties of selected layer/node | Transform, pivot, effect parameters | Rigging, Compositing |
| Rig controls | `panel.rig` | Hierarchy and bone controls | Tree, constraints | Rigging |
| Animation curve editor | `panel.curves` | Keyframe values over time | Curves, tangents, value/time fields | Hidden |
| Audio and waveform | `panel.audio` | Sound tracks | Waveform, scrub, lip-sync markers | Audio |
| History | `panel.history` | Undo stack | Command list, jump to state | Hidden |
| Navigator | `panel.navigator` | Overview of the canvas | Thumbnail with view rectangle | Hidden |
| Render preview | `panel.render_preview` | Rendered frame preview | Frame, resolution, refresh | Compositing |
| Diagnostics | `panel.diagnostics` | Logs and timings for developers | Frame time, command log | Hidden |

Hidden panels add nothing to the default workspace; they are reachable from Window ▸ Panels and the panel picker.

## Per-panel accessibility

- Each panel is a landmark region named by its title; F6 cycles regions.
- Grids (timeline, exposure sheet) use grid/row/cell roles, arrow-key navigation and announce "Layer, frame N, exposure start of drawing 3" style names.
- Node graph and canvas offer keyboard alternatives (list of nodes with connect/disconnect commands; arrow-key panning).
