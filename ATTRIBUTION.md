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
| tools/privacy/tests/it/main.rs | Synthetic Git privacy fixtures | Nodecraft contributors | Created at test time by the integration harness from invented text, paths and Git metadata | MIT OR Apache-2.0 |
| tools/privacy/tests/ci/reporting.sh | Synthetic trusted privacy reporter fixtures | Nodecraft contributors (AI-assisted) | Locally generated GitHub event and REST fixtures, introduced in `d1f268ac01194d18f5a19da3834bc835c7730431` at blob `7e23ea5e7929d495de433f3438264344b686dfdc`. No external fixture data. | MIT OR Apache-2.0 (Nodecraft project terms) |

Record generator and original inputs, or original source/version and acquisition, or eligible contributor maker. External fixture manifests must include pinned URL, SHA-256 and licence as required by AGENTS.md. No arbitrary personal files or proprietary samples. Agents must not operate proprietary applications to generate fixtures.

## Documentation and demo assets

| Path | Title | Author | Source | Licence |
|---|---|---|---|---|

Record original screenshots, demo artwork and documentation assets. Only approved original Nodecraft screenshots with permitted content may be published. Maintain `docs/images/SOURCES.md` when documentation images are introduced.

## Third-party components and permitted vendored code

| Path or component | Title/version | Author | Source/revision | Licence |
|---|---|---|---|---|

Record third-party components and any permitted vendored or ported code with applicable notices, source revisions and licence texts. Resolve missing or conflicting licence evidence before release. A passing dependency checker alone is not sufficient.

## Initial status

Populate this register from actual reviewed additions. Research citations belong in the relevant specification or module and `docs/sources.md`; governance origins belong in PROVENANCE.md. These records do not replace legally required notices.
