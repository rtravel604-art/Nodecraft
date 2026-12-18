# Provenance

This document records project origins and development evidence under [AGENTS.md](AGENTS.md). It is not a certification of legal compliance.

## Project origin

Nodecraft is a fresh independent Rust 2D animation project. Toon Boom Harmony is a behavioural reference only. Do not import legacy application code, tests, binaries or Git history. Only reviewed governance documents and eligible research or specifications may be transferred. Record their origins and limitations; preserve historical disclosures separately without publishing sensitive evidence. Legacy implementation and verification results do not apply to this project.

## Governance origins

| Document | Source or basis |
|---|---|
| AGENTS.md | Nodecraft-Legacy AGENTS.md (blob `02f2e73d3afcc21f6f434a161548d096161d0c61`); initial new Nodecraft version (blob `673b0d92cc3586ed5f6a5febc36e6aaa32968348`); [PhotoCraft AGENTS.md](https://github.com/storytold/photocraft/blob/main/AGENTS.md) (consulted blob `8d5aff5fe2c7a69a4365a8eb876c0da973259f1e`); [Craft standards](https://github.com/storytold/craft-contrib/tree/main/standards); 2026-12-15 engineering safeguards amendment, compared with [AniCraft AGENTS.md](https://github.com/storytold/anicraft/blob/main/AGENTS.md) (see below). |
| SECURITY.md | [PhotoCraft security policy](https://github.com/storytold/photocraft/blob/main/SECURITY.md) and [legacy security policy](https://github.com/rtravel604-art/Nodecraft-Legacy/blob/main/SECURITY.md); new Nodecraft blob `12a5a4487868f9b55136c9bb766f0c3cb2f99e6d`. |
| PROVENANCE.md | Newly authored project record informed by the Craft clean-room standard and legacy provenance methodology, without importing implementation entries. |
| ATTRIBUTION.md | Newly authored register following [PhotoCraft's attribution structure](https://github.com/storytold/photocraft/blob/main/ATTRIBUTION.md); no PhotoCraft asset entries imported. |

Record other governance origins, applicable licence and notice obligations, review decisions and adoption references as established. These references do not attest completed review or licence clearance. The naming and testing pins remain those in AGENTS.md.

### Engineering safeguards amendment — 2026-12-15

On 2026-12-15 the maintainer approved five independently worded additions to AGENTS.md: duplicate-work prevention, failed-check recovery and interface coverage tracking in section 6, and automation access boundaries and platform isolation in section 4. The maintainer selected these topics after comparing Nodecraft's rules with the publicly available [AniCraft AGENTS.md](https://github.com/storytold/anicraft/blob/main/AGENTS.md), reviewed blob `d054efc8b2ab41d952fe16a94fb97c765e74983d`. The blob identifier was supplied by the maintainer and was not independently re-fetched during drafting.

Rationale: prevent duplicate or competing work, bound unattended repair loops, protect user files from CLI and agent automation, keep headless coverage claims evidence-based and keep platform-specific code out of platform-independent layers.

The wording was written for Nodecraft rather than copied. AniCraft-specific architecture, dependencies, infrastructure and decision records were not adopted, and future AniCraft or other upstream governance changes are not adopted automatically. Existing clean-room, privacy, identity, licensing, testing, provenance and attribution requirements are unchanged. Under AGENTS.md section 6 this governance amendment does not require an ADR; it adds no licence identifier, dependency source, font, unsafe exception, measurement method or reference-source permission. The additions state requirements only. They do not imply that automation, headless or cross-platform functionality exists, and no parity or roadmap status changed.

## Research and independent implementation

The [prototype Paint record](docs/notes/prototype-paint.md) documents the written behavior requirements and independently authored geometry used for issue #18.
The maintainer explicitly approved the gap tolerance amendment recorded there. The local-closure and rejection-feedback regressions use original synthetic Rust geometry. The remediation introduces no external source, artwork or dependency.
The region-isolation regressions use independently reported synthetic contours and distant parallel strokes, with additional original cases for stored fill ownership and competing side contacts. The three adjacent Pencil corrections and their shell tests are scoped to a separate follow-up.
The architectural regression matrix extends those original fixtures with distant polylines and crossing grids from the independent Paint-only review, and adds sampled gestures and complete multi-fill transforms. The geometry is generated in Rust. The change adds no fixtures from external files or dependencies.

Use only sources permitted by AGENTS.md and the [Craft clean-room standard](https://github.com/storytold/craft-contrib/blob/main/standards/clean-room.md). Public-source-only research and implementation may share a session. An agent operating a proprietary reference app must only write behaviour specifications; a separate implementer must not operate that app or inspect its installation. Private captures remain subject to AGENTS.md section 2.9. Proprietary output measurements require the applicable merged ADR before work begins.

Cite relevant public sources directly in the documentation, specifications or architectural decision records where they are used. Describe reference application behaviour in independently written language. A separate centralized public research register is not required.

Formal specifications and review should be used where complexity or risk warrants them. For formal handoffs, record the specification revision and actual handoff evidence where practical in the relevant PR, specification or provenance record. A central per-feature register is not mandatory. Keep evidence of required role separation privately; separate PRs alone do not prove separate sessions. Do not invent evidence or treat missing evidence as verified.

## Assets, fixtures and verification

Record assets, fixtures and third-party components in [ATTRIBUTION.md](ATTRIBUTION.md) in the same change, with applicable licence texts and notices. Follow AGENTS.md for permitted sources, dependency checks and fixture eligibility. Record actual verification commands, revisions, platforms, results and limitations in PRs; never report unrun checks as passed.

## Deviations and privacy

Record known process deviations and unresolved findings accurately, with safe references and corrective decisions. Distinguish directly reviewed evidence from reported or unverified claims. A retrospective specification is not evidence that an earlier implementation followed it. Preserve historical disclosures without importing private records. Follow AGENTS.md section 8 and [SECURITY.md](SECURITY.md); never publish private session IDs, transcripts, observation captures, personal paths, credentials or raw local reports.

## Initial status

No application implementation or verification is attested by this initial record. The current privacy requirements in AGENTS.md apply to all changes.

## Repository privacy controls

The retired local scanner and Git hooks were independently authored for Nodecraft. The test harness generated synthetic examples and disposable repositories. ATTRIBUTION.md retains the fixture record. See [ADR 0002](docs/adr/0002-repository-privacy-v1.md) for the historical design and [the manual checklist](docs/privacy.md) for current practice.

## Experimental UI prototype (issue #9)

The reviewed implementation was introduced in `a494030593151e2f87cd7de00207c94fa4166109` before issue #9 was assigned. The current head adds a follow-up commit, `65b4d70ab6afaa3a888fa2f21b722ececacb7d71`, with keyboard navigation and panning changes. The artifact review covered the introduced design documents, toolkit sources and manifests, code-generated icon paths, theme tokens, demonstration scene, and synthetic Rust test inputs. The introduced paths contained source, manifests and documentation. No packaged reference screenshots, proprietary assets, binaries or legacy application source were identified in those paths.

The paths and formulas for the icon shapes and demo strokes are present in the implementation. Tests use constructed scenes, layouts and inputs, including synthetic selections and stroke coordinates. The authoring history of the design, original reference-access method, and any required role separation remain unverified. The available artifacts alone do not establish those facts. The prototype incorporates no findings from operating a reference application during this review.

Public framework research sources and their scope are recorded in [the evaluation](docs/ui-framework-evaluation.md). Dependency source records and licence texts are listed in [ATTRIBUTION.md](ATTRIBUTION.md), [NOTICE](NOTICE) and [the dependency inventory](prototypes/ui-shell/DEPENDENCIES.md). Review under the approved root dependency policy is pending the decision on ADR 0003.

The 2026-12-13 remediation (issue #9) used only these public sources:

- the published crates.io archives, checked against `Cargo.lock`;
- licence files at the upstream revisions recorded in those archives;
- the public OpenType specification, for the font structure check (cited in `fonts.rs`);
- the public pages cited in [docs/feature-names.md](docs/feature-names.md).

No reference application was operated, and no proprietary installation, binary or capture was inspected. The observer and implementer separation in AGENTS.md 2.2 therefore did not arise for this work. Third-party licence texts were copied without changing their wording. Thirteen had only whitespace normalised, as listed in [TEXTS.md](licenses/prototype/TEXTS.md). The defect fixes and regression tests were written for this remediation using synthetic inputs. The authoring history of the earlier commits remains unverified, as stated above.

## Prototype stroke selection, issue #16 — 2026-12-13

The implementation uses [Select tool canvas artwork selection, expanded behavior](https://github.com/rtravel604-art/Nodecraft/issues/16) (accessed 2026-12-13), the maintainer's interaction and F1–F8 review requirements, and the existing synthetic scene at a1cad97. The [prototype contract](prototypes/ui-shell/README.md#select-on-the-prototype-canvas) records the resulting interactive behavior, including frontmost eligible hit order, Shift addition, Ctrl toggling, inclusive centreline containment and stable stroke identity.

Original Rust code implements hit testing, transforms, feedback and tests. No proprietary reference application, installation or capture was used. Naming references are recorded in [feature names](docs/feature-names.md). No third-party code, dependency, font or external fixture was added.

The maintainer approved separate freehand Lasso, Polygonal Lasso and Rectangle modes on 2026-12-13. The three-mode revision retains the approved freehand gesture and the later point-by-point gesture in the same prototype. Public naming references were used to check descriptive usage.

### Idle cursor correction — 2026-12-15

The maintainer reported extra marks beside the idle pointer in Lasso, Rectangle and Polygonal Lasso. The correction for [issue #16](https://github.com/rtravel604-art/Nodecraft/issues/16) used Nodecraft's existing implementation and removed the three procedural badges in [PR #20](https://github.com/rtravel604-art/Nodecraft/pull/20). The merged diff deletes 15 lines from `select::paint` in [`select.rs`](prototypes/ui-shell/crates/nc_shell/src/select.rs). Native cursor switching, active selection previews and transform feedback remain available. The correction introduced no external material, assets, fixtures or dependencies.
