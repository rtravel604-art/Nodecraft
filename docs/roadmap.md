# Nodecraft roadmap

This is a proposed development order, not a delivery schedule. Nodecraft targets independent native Rust 2D animation for hand-drawn and cut-out workflows. Harmony 25 Premium is a behavioural reference only; no proprietary implementation, wording or assets are used.

Scope: [parity.md](parity.md). Design: [architecture.md](architecture.md). Follow [AGENTS.md](../AGENTS.md), [PROVENANCE.md](../PROVENANCE.md) and [feature-names.md](feature-names.md).

## 1. Development priorities

- Resolve security, privacy, crashes and data-loss risks before adding features.
- Establish the shared engine and a working drawing-to-animation workflow before advanced tools.
- Prefer correctness, completion of existing features, accessibility and reliability over feature counts.
- Research missing behaviour using permitted sources and independently written specifications. Do not treat incomplete parity research as verified scope.
- Claim an issue before implementation; keep each PR focused. Follow AGENTS.md section 8 for every change.

## 2. Milestones

All milestones are planned; no application implementation or readiness is claimed. Existing governance work is excluded from application progress. [ADR 0003](adr/0003-native-ui-toolkit.md) and the experimental UI review in issue #9 inform R-009 and F-001. R-002, R-003, R-009 and F-001 remain planned.

| ID | Milestone | Completion target |
|---|---|---|
| M0 | Foundation | Rust workspace, dependency checks and engineering test gates |
| M1 | Document and engine | Editable scene data, shared commands, history, safe project saving and loading |
| M2 | Interface and rendering | Native accessible workspace, canvas navigation and reference rendering |
| M3 | Drawing and colour | Vector and bitmap artwork, editing, palettes and drawing aids |
| M4 | Animation | Drawing exposures, timeline, exposure sheet, keyframes and playback |
| M5 | Character rigging | Hierarchies, pivots, drawing substitutions, constraints and deformation |
| M6 | Compositing | Connected processing nodes, masks, effects and camera output |
| M7 | Audio and interchange | Sound synchronization, documented import/export and rendered output |
| M8 | Workflow depth | Automation, localization, platform verification and remaining parity gaps |

## 3. Backlog

IDs remain stable when priorities change. R-nnn identifies foundation work; F-nnn identifies feature work. S = small, M = medium, L = large (split into focused issues before implementation). Needs lists prerequisites; lane identifies the main subsystem. All entries are planned, not verified implementations. The table groups work rather than duplicating every parity row. Research-pending areas require scope and source review before implementation; the proposed goals are not claims about the reference product.

| ID | Milestone | Goal | Size | Needs | Lane |
|---|---|---|---|---|---|
| R-001 | M0 | Superseded by [manual review](privacy.md) in #6. Scanner verification retired. | M | — | privacy |
| R-002 | M0 | Establish Rust workspace, crate map and layer enforcement | M | — | foundation |
| R-003 | M0 | Establish engineering CI, lint, test and dependency checks | M | R-002 | CI |
| R-004 | M1 | Geometry primitives, transforms and curve operations | M | R-002 | geometry |
| R-005 | M1 | Scene, drawing, layer and timing data model | L | R-004 | document |
| R-006 | M1 | Shared command registry, validation and undo/redo | L | R-005 | engine |
| R-007 | M1 | Virtual filesystem, versioned native persistence and recovery | L | R-006 | files |
| R-008 | M2 | Deterministic CPU rendering and frame evaluation | L | R-005 | render |
| R-009 | M2 | Native shell, theme tokens, keyboard focus and translation infrastructure | L | R-006 | UI |
| F-001 | M2 | Scene creation, canvas navigation and layer controls | M | R-008, R-009 | UI |
| F-002 | M3 | Solid vector brush, pencil and eraser | L | F-001 | drawing |
| F-003 | M3 | Bitmap drawing and textured strokes | L | F-002 | drawing |
| F-004 | M3 | Stroke settings, presets and pen pressure | L | F-002 | input |
| F-005 | M3 | Lines, shapes, text and curve editing | L | F-002 | geometry |
| F-006 | M3 | Selection, transforms, clipboard and drawing editing | L | F-002 | editing |
| F-007 | M3 | Fill operations, colour controls and reusable palettes | L | F-002 | colour |
| F-008 | M3 | Perspective and symmetry guides, alignment and stroke constraints | M | F-002 | drawing |
| F-009 | M4 | Drawing creation, exposure editing and drawing navigation | L | F-002 | timeline |
| F-010 | M4 | Timeline and exposure sheet controls | L | F-009 | UI |
| F-011 | M4 | Onion skin, frame navigation and playback | L | F-009, R-008 | playback |
| F-012 | M4 | Transform keyframes, interpolation and motion paths | L | F-009 | animation |
| F-013 | M5 | Reusable artwork, drawing substitutions and transform hierarchies | L | F-012 | rigging |
| F-014 | M5 | Bone controls, constraints and deformation | L | F-013 | rigging |
| F-015 | M6 | Node graph model, connection validation and evaluation | L | R-008, F-012 | compositing |
| F-016 | M6 | Node editor, masks, blending and animatable effects | L | F-015 | compositing |
| F-017 | M6 | Camera, staging, mapping and particle effects | L | F-015 | render |
| F-018 | M7 | Audio import, waveform and synchronized playback | L | F-011 | audio |
| F-019 | M7 | Image, vector and audio interchange from permitted specifications | L | R-007 | files |
| F-020 | M7 | Frame sequences and video export with sound | L | F-016, F-018, F-019 | export |
| F-021 | M8 | GPU acceleration with CPU correctness checks and fallback | L | R-008 | render |
| F-022 | M8 | Headless commands, scripting and agent access | L | R-006, R-007 | automation |
| F-023 | M8 | Tablet capabilities, display scaling and supported platform checks | L | F-004, R-009 | platform |
| F-024 | M8 | Translation coverage, text shaping and input methods | L | R-009, F-005 | localization |
| F-025 | M8 | Review remaining gaps across all five parity documents and split into new tasks | L | — | research |

Research and planning may proceed before the application gate; F-025 is ongoing scope maintenance, not a reason to defer research needed by earlier tasks. Advanced features, format selections and platform coverage remain subject to permitted research and applicable design decisions. No proprietary format compatibility is promised.

## 4. Completion criteria

- Implement the agreed behaviour through the shared engine and applicable user interfaces; do not report placeholders as success.
- Verify meaningful behaviour, error handling, accessibility and relevant save/reopen or rendering invariants using permitted fixtures.
- Run applicable engineering and privacy checks; record actual results and limitations. Obtain required reviews and ADRs before dependent work.
- Record sources, naming decisions and attribution in the same change as required. Update the affected specialized parity document and master summary; remove the backlog ID from parity when done and remove completed work from the active backlog.
- Before claiming alpha readiness, demonstrate an original short animation that can be drawn, timed, played, saved, reopened and exported without losing work. Verify supported platforms before making platform claims. This is a proposed readiness criterion, not a current result.

### Reference basis

The development order and task groupings are Nodecraft proposals. Existing [geometry](geometry-parity.md), [UI](ui-parity.md), [file format](file-format-parity.md), [hardware](hardware-parity.md) and [localization](localization-parity.md) records are the scope baseline; their research limitations remain in force.

Public vendor documentation, Harmony 25 Premium, accessed 2026-12-12 via indexed excerpts (not proprietary application observation or implementation verification):

- [About Toon Boom Harmony Premium](https://docs.toonboom.com/help/harmony-25/premium/about/about.html), overview and Harmony section: supports the broad drawing, cut-out, timing, camera and compositing workflow areas.
- [How to Draw](https://docs.toonboom.com/help/harmony-25/premium/getting-started/drawing.html), Adjusting Artwork and About Art Styles, Drawing Tools and Layer Types: supports editable vector artwork, bitmap drawing and stroke settings.
- [How to Create Paperless Traditional Animation](https://docs.toonboom.com/help/harmony-25/premium/getting-started/animation.html), Creating a Rough Animation and Reviewing your Animation: supports exposure-based drawing, adjacent-frame previews and playback.
- [How to Use Drawing Guides](https://docs.toonboom.com/help/harmony-25/premium/getting-started/guides.html), introductory guide descriptions: supports perspective and symmetry drawing aids.
- [How to Add Effects to a Scene](https://docs.toonboom.com/help/harmony-25/premium/getting-started/effects.html), Animating an Effect: supports changing effect parameters over time.

These sources establish broad workflow context only. Detailed behavioural specifications and naming checks are still required where applicable. Roadmap organization is inspired by the public [AniCraft roadmap](https://github.com/storytold/anicraft/blob/main/docs/roadmap.md) and [PhotoCraft roadmap](https://github.com/storytold/photocraft/blob/main/docs/roadmap.md), reviewed 2026-12-12; their implementation status and estimates are not transferred.
