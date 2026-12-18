# Geometry and animation engine parity

Drawing, brush engine, colour, timing, rigging, effects and compositing.

The [Paint prototype](../prototypes/ui-shell/README.md#paint-on-the-prototype-canvas) puts bounded region fills into synthetic drawings. The production inventory below is unchanged.

Master overview: [parity.md](parity.md).

## Method and maintenance

**Clean-room research.** Nodecraft’s feature inventory is independently written using public documentation for Harmony 25 Premium and general knowledge of the reference application. Feature names are generic, and the inventory does not reproduce proprietary documentation text, screenshots or assets. All entries are Missing; no implementation or verification is claimed. The research declaration follows [AniCraft](https://github.com/storytold/anicraft/blob/main/docs/parity.md); the five-document organization follows [CADCraft](https://github.com/storytold/cadcraft/blob/main/docs/target-app-parity.md). Follow [AGENTS.md](../AGENTS.md) and [PROVENANCE.md](../PROVENANCE.md). Update affected entries and counts when implementation status changes.

References are carried forward from the earlier research draft (2026-12-12); some were based on indexed excerpts rather than full-page review. Coverage is incomplete.


## Summary

Tracked features: 88; missing: 88.

## Drawing tools

| Feature | Status | Notes |
|---|---|---|
| Cutting tool | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Reposition all drawings | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Contour editor | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Centerline editor | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Pencil editor | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Smooth editor | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Perspective transformation | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Envelope deformation tool | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Gradient and texture editing | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Brush | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Pencil | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Eraser | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Text | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Line | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Rectangle | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Ellipse | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Polyline | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Paint | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Ink | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Fill unpainted regions | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Replace colour | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Remove fills | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Invisible stroke | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Close gap | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Colour eyedropper | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |
| Pencil texture eyedropper | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-drawing-tool.html) |

## Drawing model and brush settings

| Feature | Status | Notes |
|---|---|---|
| Vector drawing | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/drawing.html) |
| Bitmap drawing | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/drawing.html) |
| Solid vector brush | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/drawing.html) |
| Textured vector brush | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/drawing.html) |
| Textured bitmap brush | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/drawing.html) |
| Solid pencil | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/drawing.html) |
| Textured pencil | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/drawing.html) |
| Brush size | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/drawing.html) |
| Brush shape | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/drawing.html) |
| Brush texture | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/drawing.html) |
| Feathering | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/drawing.html) |
| Smoothing | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/drawing.html) |
| Pencil line ends | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/drawing.html) |
| Bezier point editing | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/drawing.html) |
| Palette-linked vector colour | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/draw-brush-tool.html) |
| Independent bitmap colour | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/draw-brush-tool.html) |
| Dynamic brush tips | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-brush-tool.html) |
| Paper texture | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-brush-tool.html) |
| Hardness | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-brush-tool.html) |
| Randomness | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-brush-tool.html) |
| Antialiasing | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-brush-tool.html) |
| Transparency | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/about-brush-tool.html) |
| Tool presets | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/tool-presets.html) |
| Preset colour | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/drawing/tool-presets.html) |
| Stencil brush | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/toolbar/top/tools-toolbar.html) |
| Overlay brush mode | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/toolbar/top/tools-toolbar.html) |
| Repaint brush mode | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/toolbar/top/tools-toolbar.html) |

## Drawing editing and colour

| Feature | Status | Notes |
|---|---|---|
| Drawing pivot | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Morphing | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Repaint selection | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Repaint across drawings | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Repaint outside selection | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Pencil to brush conversion | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Brush to pencil conversion | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Invisible stroke conversion | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Separate text characters | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Flatten artwork | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Smooth geometry | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Invisible contour creation | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Line intersection breaks | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Automatic matte | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Line texture opacity | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Vector texture resolution | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Bitmap drawing resolution | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/drawing-menu.html) |
| Colour protection | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/view/drawing-view-menu.html) |

## Layers and timing

| Feature | Status | Notes |
|---|---|---|
| Drawing layer | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/insert-menu.html) |
| Transform parent layer | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/insert-menu.html) |
| Camera layer | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/insert-menu.html) |
| Group layer | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/insert-menu.html) |
| Colour background layer | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/insert-menu.html) |
| Keyframe | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/insert-menu.html) |
| Duplicate drawing with keyframe | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/insert-menu.html) |
| Position-only keyframe | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/insert-menu.html) |
| Trajectory control point | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/insert-menu.html) |
| Automatic drawing creation | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/animation.html) |
| Frame-based drawing naming | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/animation.html) |

## Rigging and effects

| Feature | Status | Notes |
|---|---|---|
| Bone layer | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/insert-menu.html) |
| Game-oriented skeletal layer | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/insert-menu.html) |
| Kinematic output control | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/insert-menu.html) |
| Four-corner mapping | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/insert-menu.html) |
| Basic particle system | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/insert-menu.html) |
| Gravity particle system | Missing | [Public documentation](https://docs.toonboom.com/help/harmony-25/premium/reference/menu/main/insert-menu.html) |

## Research pending

Additional brush settings, palettes, onion skin rendering, exposure operations, interpolation, rigging and deformers, camera and staging, node types and parameters, compositing, effects, audio processing and rendering. These are research topics, not verified reference features, and are excluded from counts.
