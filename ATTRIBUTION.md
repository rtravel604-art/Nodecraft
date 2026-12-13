# Attribution

Record every non-code asset, fixture and third-party component included, embedded, shipped or published by Nodecraft, with its author, source and licence. Nodecraft's own code and original assets are licensed under MIT OR Apache-2.0 (see [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE)). Third-party material retains its applicable licences. Follow AGENTS.md sections 2, 3, 5 and 8; retain licence texts and create or update NOTICE where required.

Add entries in the same change that introduces material. Use original sources, exact versions or revisions, and required copyright notices. Original work must be contributor-owned and appropriately licensed. Record generated assets as original, including generator and inputs where relevant. Do not include personal data or proprietary reference captures.

## Bundled in the app

| Path | Title | Author | Source | Licence |
|---|---|---|---|---|

Record fonts, icons, translations, artwork, audio, presets and other bundled assets here when introduced.

## Test fixtures and corpora

| Path | Title | Author | Source | Licence |
|---|---|---|---|---|
| tools/privacy/tests/it/main.rs | Historical synthetic Git privacy fixtures (retired with the scanner in #6) | Nodecraft contributors | Created at test time by the integration harness from invented text, paths and Git metadata, including generated token shapes and phone and code boundary controls | MIT OR Apache-2.0 |
| prototypes/ui-shell/crates/nc_ui_model/src/ and crates/nc_shell/src/ | Synthetic UI tests | Nodecraft contributors | Constructed in Rust from generated scene layers, layout strings, cells, coordinates, and widget input. No external fixture files. | MIT OR Apache-2.0 |

Record generator and original inputs, or original source/version and acquisition, or eligible contributor maker. External fixture manifests must include pinned URL, SHA-256 and licence as required by AGENTS.md. No arbitrary personal files or proprietary samples. Agents must not operate proprietary applications to generate fixtures.

## Documentation and demo assets

| Path | Title | Author | Source | Licence |
|---|---|---|---|---|
| prototypes/ui-shell/crates/nc_shell/src/icons.rs | Prototype UI icons | Nodecraft contributors | Original vector paths drawn in code on an 18-unit grid; not traced from any product | MIT OR Apache-2.0 |
| prototypes/ui-shell/crates/nc_shell/src/app.rs (`demo_scene`) | Prototype demonstration scene (hills, sun, bouncing ball, ground line) | Nodecraft contributors | Generated in code from parametric curves | MIT OR Apache-2.0 |

| prototypes/ui-shell/crates/nc_theme/src/lib.rs | Theme tokens and colour contrast samples | Nodecraft contributors | Numeric palette and sizes declared in Rust. Original authoring method unverified. | MIT OR Apache-2.0 |

Record original screenshots, demo artwork and documentation assets. Only approved original Nodecraft screenshots with permitted content may be published. Maintain `docs/images/SOURCES.md` when documentation images are introduced.

## Third-party components and permitted vendored code

| Path or component | Title/version | Author | Source/revision | Licence |
|---|---|---|---|---|
| prototypes/ui-shell (crates.io dependency, prototype only) | eframe 0.38.0, egui 0.38.0 | egui contributors | https://github.com/emilk/egui | MIT OR Apache-2.0 |
| prototypes/ui-shell (crates.io dependency, prototype only) | egui_dock 0.23.0 | egui_dock contributors | https://github.com/anhosh/egui_dock | MIT |
| prototypes/ui-shell (transitive) | [Component-level dependency inventory](prototypes/ui-shell/DEPENDENCIES.md) | Versioned sources and archive evidence per component | See the inventory, [NOTICE](NOTICE), and [ADR 0003](docs/adr/0003-native-ui-toolkit.md) | Proposed root policy. Active-graph and complete copyright, licence-text and notice review remain pending. |

Record third-party components and any permitted vendored or ported code with applicable notices, source revisions and licence texts. Resolve missing or conflicting licence evidence before release. A passing dependency checker alone is not sufficient.

## Initial status

Populate this register from actual reviewed additions. Research citations belong directly in the relevant specification, module, roadmap or parity document; governance origins belong in PROVENANCE.md.
