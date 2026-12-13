# Nodecraft architecture

**Status:** Proposed design; application implementation has not begun.

Nodecraft is an independent, native Rust 2D animation project. This document describes the planned architecture, not implemented or verified functionality. Feature scope is maintained in [parity.md](parity.md), and development must follow [AGENTS.md](../AGENTS.md) and [PROVENANCE.md](../PROVENANCE.md).

## 1. Principles and workspace

- Organize Rust code into modules and crates with clear responsibilities.
- Keep the core engine independent of the graphical interface.
- Use shared commands for desktop operations and automation.
- Support headless operation without opening the desktop interface.
- Evaluate animation frames consistently from project data and time.
- Keep dependencies layered and avoid circular dependencies.
- Handle errors safely and avoid unnecessary computation.

### Workspace

The following are proposed logical layers, not existing crates. Split them into crates when justified by development needs.

| Layer | Responsibility |
|---|---|
| L0 — Foundation | Mathematics, geometry and common types |
| L1 — Document | Drawings, palettes, scenes, layers and animation data |
| L2 — Processing | Brushes, animation evaluation, rigging, effects, rendering, audio and file handling |
| L3 — Engine | Commands, editing sessions, selection and history |
| L4 — Application | Desktop interface, command-line tools and automation adapters |

Higher layers may depend on lower layers. Core document and processing logic must not depend on the desktop interface. Enforce dependency boundaries as the workspace develops.

## 2. Document model

The project model should represent scenes, vector and bitmap drawings, layers, palettes, frame exposures, keyframes, transforms, cameras, rigs, effect nodes, audio and project settings.

The timeline and exposure sheet should operate on the same underlying animation data. Frame evaluation should be shared by playback, previews and export. Editing and undo must preserve document consistency.

## 3. Engine

The engine manages document editing, selection, active tools, animation timing and undo/redo. User-visible document operations should use a shared command interface with validated parameters and structured errors.

The desktop interface, command-line tools and automation adapters should call the same engine operations. File handling should support reliable saving, loading and recovery. Native file format details and interchange support remain to be defined; see [file-format-parity.md](file-format-parity.md).

## 4. Rendering

Rendering converts evaluated drawings, camera transforms and effect graphs into visible frames. Support vector and bitmap artwork, compositing, masks and effects through a consistent rendering pipeline.

Use a deterministic CPU reference renderer and plan GPU acceleration for interactive workloads. Verify accelerated output against the reference within defined tolerances. Reuse cached results where appropriate and keep audio synchronized with animation playback.

## 5. Interface and automation

Provide an original native Rust interface without web views. The interface should manage tools, drawing views, properties, palettes, timelines, exposure sheets and node graphs while delegating document operations to the engine.

Plan for accessibility, localization and supported input devices. [ADR 0003](adr/0003-native-ui-toolkit.md) records the native toolkit and root licence decision; its configuration gates remain open. The experimental workspace provides a separate implementation of selected interface behaviours for evaluation. The production architecture and graphics decision remain subject to their planned gates.

### Headless operation

Provide command-line access to supported engine operations, including project inspection, editing and rendering. Automation must work without requiring a graphical interface and must respect explicit file-access permissions and repository privacy requirements.

Additional agent protocols may be introduced when needed; no specific protocol is selected by this document.

## 6. Safety and testing

- Follow the repository's clean-room, licensing, privacy and security requirements.
- Validate commands and imported data; bound input-driven resource usage.
- Test geometry, drawing, animation evaluation, rendering, command behavior and file round trips.
- Test dependency boundaries, error handling and performance as implementation progresses.
- Record implementation and verification status accurately; do not claim unsupported compatibility or performance.

Application implementation remains subject to the mandatory manual privacy review process in AGENTS.md.

**Architectural references**

The general organization and principles are informed by the public architecture documentation of [AniCraft](https://github.com/storytold/anicraft/blob/main/docs/architecture.md) and [CADCraft](https://github.com/storytold/cadcraft/blob/main/docs/architecture.md), reviewed 2026-12-12. AniCraft sections 1–8 describe animation architecture, layering, commands, rendering, automation and testing; CADCraft's Workspace, Commands, Files and Safety sections inform the concise organization and separation of responsibilities. These are architectural references, not imported implementation code or evidence of Nodecraft functionality.
