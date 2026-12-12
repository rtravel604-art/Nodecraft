# Provenance

This document records project origins and development evidence under [AGENTS.md](AGENTS.md). It is not a certification of legal compliance.

## Project origin

Nodecraft is a fresh independent Rust 2D animation project. Toon Boom Harmony is a behavioural reference only. Do not import legacy application code, tests, binaries or Git history. Only reviewed governance documents and eligible research or specifications may be transferred. Record their origins and limitations; preserve historical disclosures separately without publishing sensitive evidence. Legacy implementation and verification results do not apply to this project.

## Governance origins

| Document | Source or basis |
|---|---|
| AGENTS.md | Nodecraft-Legacy AGENTS.md (blob `02f2e73d3afcc21f6f434a161548d096161d0c61`); initial new Nodecraft version (blob `673b0d92cc3586ed5f6a5febc36e6aaa32968348`); [PhotoCraft AGENTS.md](https://github.com/storytold/photocraft/blob/main/AGENTS.md) (consulted blob `8d5aff5fe2c7a69a4365a8eb876c0da973259f1e`); [Craft standards](https://github.com/storytold/craft-contrib/tree/main/standards). |
| SECURITY.md | [PhotoCraft security policy](https://github.com/storytold/photocraft/blob/main/SECURITY.md) and [legacy security policy](https://github.com/rtravel604-art/Nodecraft-Legacy/blob/main/SECURITY.md); new Nodecraft blob `12a5a4487868f9b55136c9bb766f0c3cb2f99e6d`. |
| PROVENANCE.md | Newly authored project record informed by the Craft clean-room standard and legacy provenance methodology, without importing implementation entries. |
| ATTRIBUTION.md | Newly authored register following [PhotoCraft's attribution structure](https://github.com/storytold/photocraft/blob/main/ATTRIBUTION.md); no PhotoCraft asset entries imported. |

Record other governance origins, applicable licence and notice obligations, review decisions and adoption references as established. These references do not attest completed review or licence clearance. The naming and testing pins remain those in AGENTS.md.

## Research and independent implementation

Use only sources permitted by AGENTS.md and the [Craft clean-room standard](https://github.com/storytold/craft-contrib/blob/main/standards/clean-room.md). Public-source-only research and implementation may share a session. An agent operating a proprietary reference app must only write behaviour specifications; a separate implementer must not operate that app or inspect its installation. Private captures remain subject to AGENTS.md section 2.9. Proprietary output measurements require the applicable merged ADR before work begins.

Cite sources where used and index public research in `docs/sources.md` with title, exact public URL, edition/version if known, access date, section and supported fact. Distinguish vendor claims, observations, assumptions and verified results. Record transferred research and specifications with their original revision, eligibility review and limitations; do not represent old research as newly consulted.

Formal specifications and review should be used where complexity or risk warrants them. For formal handoffs, record the specification revision and actual handoff evidence where practical in the relevant PR, specification or provenance record. A central per-feature register is not mandatory. Keep evidence of required role separation privately; separate PRs alone do not prove separate sessions. Do not invent evidence or treat missing evidence as verified.

## Assets, fixtures and verification

Record assets, fixtures and third-party components in [ATTRIBUTION.md](ATTRIBUTION.md) in the same change, with applicable licence texts and notices. Follow AGENTS.md for permitted sources, dependency checks and fixture eligibility. Record actual verification commands, revisions, platforms, results and limitations in PRs; never report unrun checks as passed.

## Deviations and privacy

Record known process deviations and unresolved findings accurately, with safe references and corrective decisions. Distinguish directly reviewed evidence from reported or unverified claims. A retrospective specification is not evidence that an earlier implementation followed it. Preserve historical disclosures without importing private records. Follow AGENTS.md section 8 and [SECURITY.md](SECURITY.md); never publish private session IDs, transcripts, observation captures, personal paths, credentials or raw local reports.

## Initial status

No application implementation or verification is attested by this initial record. Governance adoption and operational privacy controls must be established before application implementation as required by AGENTS.md.

## Repository privacy controls

The scanner and Git integration were independently authored for this project under AGENTS.md section 8. The regression harness generates synthetic examples and disposable Git repositories. The fixture generator is recorded in ATTRIBUTION.md. GitHub administration references appear in docs/privacy.md.
