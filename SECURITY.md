# Security policy

Nodecraft is an independent 2D animation project in initial development. Treat document files, images, metadata, paths, command arguments and automation requests as untrusted input. This policy adapts the reporting practices of [PhotoCraft](https://github.com/storytold/photocraft/blob/main/SECURITY.md) and [Nodecraft-Legacy](https://github.com/rtravel604-art/Nodecraft-Legacy/blob/main/SECURITY.md). The clean-room and privacy requirements in [AGENTS.md](AGENTS.md) apply throughout.

## Reporting a vulnerability

Report suspected vulnerabilities privately through [GitHub vulnerability reporting](https://github.com/rtravel604-art/Nodecraft/security/advisories/new), if available and enabled. Otherwise contact the maintainer through an established private channel. If none is available, open an issue titled `Request private security contact` containing only a request for a private reporting channel. Do not identify the affected component, vulnerability type, reproduction steps or evidence in that issue. Withhold sensitive material until a suitable private channel is established.

Allow maintainers a reasonable opportunity to investigate, fix and coordinate disclosure. Never publish exploitable details, credentials, personal information, sensitive logs or malicious attachments in public issues or pull requests.

## What to include

In the private report, provide where applicable:

- Affected revision, version or release artifact.
- Operating system, architecture, build profile and relevant feature flags.
- Affected component, impact and required access.
- Minimal reproduction steps and expected versus observed behaviour.
- Whether the issue reproduces from a clean checkout.
- Sanitised diagnostic information and any known workaround.

Remove personal paths, usernames, credentials, authenticated URLs, private documents and unrelated system information. Do not send proprietary observation captures or private AI session records. Use original synthetic inputs where possible.

## Malicious test files

Do not attach potentially harmful or non-redistributable samples to public issues or pull requests. In private, initially describe the format, size, SHA-256 hash, provenance category, observed effect and reproduction method. Agree on a safe private transfer method before sending a sample.

Repository fixtures must be minimised, legally redistributable, free of personal and prohibited proprietary material, and documented under the fixture and attribution rules in AGENTS.md. Parser and crash fixes should receive meaningful regression coverage and applicable hostile-input sweep coverage in accordance with the adopted testing standard.

## Scope

As components are implemented, review:

- Project, animation, image, audio and other supported format decoding and encoding.
- Oversized dimensions, integer overflow, decompression, memory and storage exhaustion, recursion and hangs.
- Excessive frame counts, timeline lengths, drawing complexity, node graph depth and cycles, rigging complexity, render workloads, GPU allocations and temporary storage usage.
- Import/export, virtual filesystem access, traversal, symlinks and unsafe overwrites.
- Command validation, serialization and automation boundaries.
- Authentication, authorization, request and resource limits for any future control interfaces.
- Rendering, GPU resource validation and driver-facing inputs where applicable.
- Dependency vulnerabilities and licence compliance, dependency lockfiles and pinned revisions, CI workflow integrity, packaging, signing where applicable, checksums, release artifact provenance and privacy verification.
- Accidental disclosure of personal information, credentials and private research material.

Ordinary defects without security or privacy impact belong in the normal issue process.

## Personal data and credential exposure

Follow AGENTS.md section 8. On suspected exposure, stop further publication and notify the maintainer privately. Do not reproduce sensitive values in issue titles, comments, logs, commit messages or public reports. Revoke or rotate affected credentials promptly through their issuer.

Assess affected commits, branches, tags, hosted diffs, CI logs, artifacts and known external copies. Keep detailed evidence privately and record only sanitised findings. History rewriting, deletion and other irreversible remediation require explicit owner approval. Removing a file from the current branch does not remove historical or external copies. Do not claim complete removal without supporting evidence.

Local privacy scanning, commit identity review, Git hooks and manual prepublication review must follow AGENTS.md and ADR 0002. Ignore rules alone are not sufficient.

## Current limitations

Nodecraft is in initial development. No functional application, verified platform support, production release or implemented security boundary is claimed. The scope above identifies requirements for future components, not existing capabilities. A local CLI must not be treated as a sandbox; do not execute untrusted scripts. Remote automation must not be represented as secure until its controls and limitations are documented and verified.

Before implementation, establish the privacy controls required by AGENTS.md. Before release, verify applicable security and platform gates and document actual results and remaining limitations. No production security guarantee is made.
