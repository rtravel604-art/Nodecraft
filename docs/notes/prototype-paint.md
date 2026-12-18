# Prototype Paint · Issue #18

The inputs for this change were the maintainer's written scope for issue #18, the approved Gate A proposal based on `923229a`, and the merged Nodecraft prototype. Public application manuals informed naming review only. The region algorithm and fixture geometry were authored for Nodecraft. No proprietary application was run or inspected. No reference implementation, proprietary output measurement, legacy application material or new dependency was used. See [naming](../feature-names.md), [fixture attribution](../../ATTRIBUTION.md) and [issue #18](https://github.com/rtravel604-art/Nodecraft/issues/18).

## Behavior and bounds

- Paint constructs planar graphs from relevant groups of visible stroke centrelines in the active exposed drawing. It splits at intersections and collinear overlap endpoints, walks directed edges into face rings, and triangulates interior spans by bands. An inner bounded face can be filled independently. Positive gap tolerance allows mutually unique, noncrossing bridges between dangling endpoints. When an end has no safe endpoint partner, its stroke direction can reach the first nearby centreline. Virtual connections only fill bounded faces. Paint preserves faces that already close without tolerance and keeps the source strokes intact.
- Each drawing owns fill color, opacity, face rings and triangles, contributing stroke identities and bridge endpoints. Paint uses the existing scene command and undo/redo step. Complete boundary transforms attempt to match the mapped face and preserve its fill. Other edits keep equivalent faces and clear invalidated ones. Held frame exposures share fills. Duplicate layers keep separate copies and remap stroke identities.
- The geometry uses finite scene coordinates with magnitude up to 1,000,000, f64 calculations and f32 mesh output. Exact endpoint equality governs None. Computed intersections use a small joining tolerance to reconcile rounding. Dense or nearly coincident geometry can exceed the work limits or fail to produce an eligible face. Limits include 1,024 segments, 4,096 graph edges, 8,192 triangles, 512 gesture vertices and 256 fills in a drawing. The gap rule is conservative when more than one endpoint pair is possible. Meshes and fill records share backing storage across unchanged history entries.
- The prototype stays in memory. Supporting persistence in the production document, production palettes, cross-drawing boundaries and production graphics work are outside this change.

## Approved Gate A gap tolerance amendment

The maintainer explicitly approved this Issue #18 amendment. None uses exact closure. Small, Medium and Large use inclusive limits of 12, 18 and 24 scene units between centreline contacts. Exact faces take priority.

Virtual connections may join two real dangling endpoints or extend a dangling endpoint along its terminal segment to the first eligible real centreline contact. Paint splits the contacted edge for face detection and rejects crossings and overlaps with unrelated strokes. Virtual edges leave source strokes intact, stay within the active drawing and use deterministic ordering. Stored contact anchors support reconstruction through supported complete-boundary transforms. Drawing ownership and atomic Undo/Redo also apply to assisted fills.

When an ordinary point fill finds no region at the click, a bounded fallback tests at most eight eligible connections near real connected components whose bounds contain the click. It considers endpoint pairs and directional first side contacts from the ordinary connection rules. A single safe bridge must enclose the click, preserve existing faces and avoid accepted bridges. If multiple bridges can close a face at the click or the probe cannot finish within its bound, Paint leaves the fallback region unfilled. Joins on distant artwork do not consume the local probe budget. Dragged or polygonal area gestures use the ordinary gap-detection path. The fallback does not search for combinations of several local joins or later contacts along a ray.

Paint reports competition when it can identify competing endpoint partners or intersecting proposed joins and demonstrate an enclosing diagnostic face. A bounded check that cannot establish the cause leaves the generic no-region message available. Paint only displays join rings for connections used by a fill. Tool Properties has no Preview gap joins control.

This approval covers the gap tolerance amendment. Independent review, final Windows acceptance and publication authorization are separate. Production Paint remains under F-007.

## Windows native verification

Pending maintainer confirmation. From `prototypes/ui-shell` on Windows with the documented Rust toolchain and a usable installed font:

```powershell
cargo build --workspace --release --locked --target x86_64-pc-windows-msvc
cargo run -p nc_shell --release --locked --target x86_64-pc-windows-msvc -- --tool paint
```

| Check | Native walkthrough |
| --- | --- |
| Activation and tools | Toolbar, K, RGB and opacity, Lasso/Rectangle/Polygonal Lasso, click in each mode, two-click Rectangle, polygon vertex/closure feedback, and cancellation via Escape, mode/tool switch, focus loss and navigation. |
| Regions and compositing | Paint, Repaint and Paint Unpainted on mixed empty and filled regions. Check transparent occupancy, color replacement, one closed stroke and multi-stroke outlines, adjoining and nested faces and holes. Check zoom, pan, rotation and translucent edge alignment. |
| Gaps | Check None and values below, at and above Small 12, Medium 18 and Large 24. Check an ambiguous gap, an open contour with multiple gaps and a click in exterior space. |
| Drawing and history | Check hidden, locked, independent and held drawings, duplicate/delete layer, undo and redo, playback isolation, and Select move/rotate/scale/flip plus Pencil and Eraser. Verify original stroke width, color and opacity. |
| Access | Activate every control from the keyboard, confirm focus and announcements in Windows UI Automation, and record screen-reader behavior. Check both themes and minimum/default window sizes at 100%, 150% and 200% display scale where available. Inspect the accessibility tree whenever taking a verification screenshot. |

Record the candidate revision, Windows and assistive technology versions, actual observations and any unavailable checks. Keep raw logs and local reports out of Git. Scope this checklist to the prototype and retain the release gates in ADR 0003.

## Corrective regression coverage

The original walkthrough found that a complete boundary move could lose its fill, Finish polygon could cancel instead of completing, and hints could be clipped in Tool Properties. The regression suite exercises a sampled ellipse through translation, rotation, scaling, flips and undo/redo, a valid polygon completed after pointer departure, invalid and cancelled polygons, and instruction wrapping at default and narrow workspace widths.

The scene rebuilds fill geometry from the committed strokes after Select transforms. The roundoff allowance applies only when matching a fully selected face back to rebuilt geometry with the same supporting strokes. Partial edits still use strict boundary revalidation. Existing virtual bridges may follow unambiguous transformed endpoints during revalidation. New closure continues to use the selected gap threshold.

Boundary edits identify affected fills from supporting stroke IDs and contact between changed centreline segments and occupied faces or their rings. The scope includes old and new positions during Select transforms. Revalidation uses the expected face bounds and stored anchors. A completed check can clear an invalidated fill. A geometry error or budget exhaustion rejects the edit and preserves the original strokes, fills and history.

Missed point queries report a gap only when a bounded diagnostic closure contains the point. Diagnostic connectors are work-limited, remain separate from accepted geometry and never result in a fill. Mixed batches report changed, identical and mode-skipped face counts through the status live region.

Paint previews use a themed core with two contrasting edges. Canvas Space navigation tracks an accepted unmodified key press. Windows can retain the Alt+Space release while the system Size menu is active.

Paint shows gap limits in scene units in every selection mode. A successful fill reports how many regions used a gap connection. Rings on the Paint canvas mark the stored connections on the active drawing. Freehand Lasso keeps pointer samples in order, including when several arrive in one display frame.

Gap tolerance measures connections between centrelines on the active drawing. The panel also shows the limit in logical screen pixels at the current zoom. Start with Small and try filling the region. Use the next setting for a wider gap. Paint reports when a new fill used gap tolerance. Use Pencil to close a boundary explicitly when a safe automatic connection is unavailable. The [Krita 5.3 Fill Tool manual](https://docs.krita.org/en/reference_manual/tools/fill.html), the [Clip Studio Paint Advanced Fill manual](https://help.clip-studio.com/en-us/manual_en/420_fill/Advanced_Fill.htm) and [Harmony's public vector-shape help](https://helpcentre.toonboom.com/hc/en-ca/articles/48839955334547-How-do-I-close-a-vector-shape) were consulted on 2026-12-16 for gap-size terminology and workflow.

Only safe connectors count when checking whether an endpoint has multiple partners. An endpoint behind an intervening stroke can no longer disqualify a clear opening. Each candidate search has a four-million segment-check budget.

For a point inside a stored fill, Paint and Repaint change the fill's color and opacity using its existing ownership and boundary. The current gap setting governs new regions. Paint Unpainted reports that the region is already occupied, even at zero opacity. Clicks on visible stroke centrelines or fill boundaries are still rejected. Stroke edits, transforms and history continue to validate or restore the stored geometry.

For a new point target, an exact face is resolved before virtual joins are searched. An unresolved point can use the bounded single-bridge fallback. A retry after connector exhaustion has the same work cap and uses candidates near real components whose bounds contain the click. It checks each candidate against the relevant real strokes, and contact with the side of a stroke splits the graph at the contact. A local search that cannot establish a unique eligible face after budget exhaustion reports the geometry limit. It does not raise the selected tolerance.

Discovery and revalidation use a shared spatial pass over complete stroke and anchor envelopes. It first separates artwork across empty space wide enough to exclude both real and connector interactions. A balanced bounds index locates nearby groups. Overlapping real envelopes stay together unless a bounded stroke-and-anchor scan proves their separation. The scan first tests four axis-aligned corridors, then sweeps the directions blocked by actual segments and anchor envelopes. An open direction proves separation even when a notch opens diagonally. A growing group is indexed again so newly enclosed geometry can join it. Enclosing outlines, holes and crossings stay together.

Positive gap tolerance also considers possible terminal vertices, including sampled reversals. Nearby groups stay together when origins can pair within the selected limit, a directional ray can reach the other group's real geometry before its first local contact, or a potential bridge can touch another group's geometry or bridge span. Directional spans used to test bridge competition require a first contact. A closed outline with no possible terminal can still be reached or obstruct a bridge. The planar graph still decides which vertices dangle and which connectors meet the selected tolerance and all crossing and overlap safeguards.

After groups are complete, a point query can exclude a group if a clear direction leads from the click to infinity, even when the click lies inside its envelope. Area discovery and fill revalidation require contact between supporting segments or anchor envelopes and the gesture or validation window. These checks use the complete groups and preserve the exact containment and boundary-equivalence tests. One area command can still affect several disconnected groups atomically.

The spatial pass reads stroke coordinates to form envelopes. Its sorting, angular sweeps and dependency comparisons are bounded separately from graph construction. Each discovery pass shares its segment, real-edge, connector-validation and mesh budgets across the admitted groups. Strokes remain whole. Where a straight escape cannot be proved or bridge interactions are possible, the pass can retain extra geometry. Dense or inseparable local geometry can still exhaust the budget. Commands that depend on discovery reject atomically if it fails. Area Repaint uses stored boundaries to validate its recolours. Discovery can still count skipped unpainted regions when it succeeds, and a discovery failure leaves those counts unavailable without blocking stored recolours.

A stroke connecting nested outlines does not cut off part of the region between them. Paint retains the separate boundary loops of that face and treats the connecting stroke as part of the line work.
