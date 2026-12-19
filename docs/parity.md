# Feature parity

The [experimental Paint tool](../prototypes/ui-shell/README.md#paint-on-the-prototype-canvas) is tracked by issue #18. Native Paint verification remains pending. Production status and F-007 stay open.

The [experimental Point Edit tool](../prototypes/ui-shell/README.md#point-edit-on-the-prototype-canvas) is tracked by issue #17. It edits the synthetic prototype scene only. Native Windows verification remains pending. Bezier point editing stays Missing for the production application and F-005 stays open. Prototype interface coverage: GUI Unverified (automated shell tests only, no native confirmation), CLI Unsupported, AI agent or automation Unsupported.

Nodecraft is an independent 2D animation project. Harmony 25 Premium is the behavioural reference; Nodecraft is not affiliated with or endorsed by its publisher.

## Method and maintenance

**Clean-room research.** Nodecraft’s feature inventory is independently written using public documentation for Harmony 25 Premium and general knowledge of the reference application. Feature names are generic, and the inventory does not reproduce proprietary documentation text, screenshots or assets. All entries are Missing for the production application. The experimental UI shell in issue #9 uses synthetic scene data and does not change these counts. The research declaration follows [AniCraft](https://github.com/storytold/anicraft/blob/main/docs/parity.md); the five-document organization follows [CADCraft](https://github.com/storytold/cadcraft/blob/main/docs/target-app-parity.md). Follow [AGENTS.md](../AGENTS.md) and [PROVENANCE.md](../PROVENANCE.md). Update affected entries and counts when implementation status changes.

References are carried forward from the earlier research draft (2026-12-12); some were based on indexed excerpts rather than full-page review. Coverage is incomplete.


**Interface coverage.** [AGENTS.md](../AGENTS.md) section 6 requires applicable features to record GUI, CLI and AI agent or automation coverage as Supported, Partially supported, Unsupported, Not applicable or Unverified. No production feature has recorded coverage yet; all production entries remain Missing, and the prototype UI shell is not headless functionality. Add coverage to the relevant entry when it is implemented and verified.

Detailed entries live in exactly five specialized documents. Count each feature once; cross-link related behaviour rather than duplicating rows. Update the relevant document and this summary in the same change.

## Summary

| Area | Missing |
|---|---:|
| [Geometry and animation engine](geometry-parity.md) | 88 |
| [User interface](ui-parity.md) | 24 |
| [File formats](file-format-parity.md) | 0 |
| [Hardware](hardware-parity.md) | 2 |
| [Localization](localization-parity.md) | 0 |
| **Total** | **114** |

## Scope

- [Geometry and animation engine](geometry-parity.md): Drawing, brush engine, colour, timing, rigging, effects and compositing.
- [User interface](ui-parity.md): Tools, panels, controls, interaction and accessibility.
- [File formats](file-format-parity.md): Project persistence, import/export, interchange and fidelity.
- [Hardware](hardware-parity.md): Input devices, rendering backends, platforms and performance.
- [Localization](localization-parity.md): Languages, translation, text shaping and regional conventions.

## Research pending

See each specialized document. Cross-cutting release notes and studio/game workflows also remain to be reviewed. Zero tracked rows does not mean complete coverage or implementation. No new reference research was performed during this reorganization. 
