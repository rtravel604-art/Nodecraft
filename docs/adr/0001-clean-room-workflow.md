# ADR 0001: Align clean-room workflow with PhotoCraft

Status: Accepted
Date: 2026-12-12

## Context

The initial AGENTS.md requires separate specification and implementation sessions even for public-documentation-only research, with mandatory formal handoff records. PhotoCraft's AGENTS.md rules 23–24 and the shared Craft clean-room standard sections 1–2 permit public-source research and implementation without that blanket separation, while requiring separate roles when operating proprietary software.

## Decision

Allow public-source-only research and implementation in one session. Retain mandatory observer/implementer separation when operating proprietary reference software. Use formal specifications and review where complexity or risk warrants them; recommend recording formal handoff revisions and evidence where practical. Retain source citations and truthful evidence recording without a mandatory central feature-by-feature handoff register.

Revise AGENTS.md sections 2.2, 2.3 and 7 and simplify PROVENANCE.md. Establish ATTRIBUTION.md following PhotoCraft's structure. Keep privacy, security, licence, fixture, testing, accessibility and fresh-implementation requirements unchanged. README.md, SECURITY.md and .gitignore require no change for this decision.

## Consequences

Less administrative overhead for public-source development, with less uniform formal handoff traceability. Required role separation remains binding. Missing evidence is not proof of conformance. No legacy implementation, verification or sensitive evidence is imported. Privacy controls remain mandatory before application implementation.

## Sources

- https://github.com/storytold/photocraft/blob/main/AGENTS.md (consulted blob `8d5aff5fe2c7a69a4365a8eb876c0da973259f1e`)
- https://github.com/storytold/craft-contrib/blob/main/standards/clean-room.md
- https://github.com/storytold/photocraft/blob/main/ATTRIBUTION.md

## Adoption

Approved by the project maintainer on 2026-12-12.
The revised clean-room workflow is adopted through
AGENTS.md, PROVENANCE.md and ATTRIBUTION.md.
All existing privacy and security requirements remain binding.
