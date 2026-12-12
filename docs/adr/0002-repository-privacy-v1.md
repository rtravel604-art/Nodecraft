# ADR 0002 · Repository privacy scanner V1

**Status:** Superseded by [manual privacy review](../privacy.md) under [issue #6](https://github.com/rtravel604-art/Nodecraft/issues/6). The decision and checklist below are historical. Accepted on 2026-12-12 in [PR #5](https://github.com/rtravel604-art/Nodecraft/pull/5).

## Decision

Use one version-controlled Rust scanner, local pre-commit and pre-push hooks, and manual privacy review. Keep the existing commit-msg and pre-merge-commit entry points where needed for local message and merge checks. The scanner is designed to prevent accidental disclosure before information reaches GitHub. The repository privacy obligations in AGENTS.md §8 continue to apply.

- Preserve strict root ignore patterns. Apply Git-native matching against an independently approved copy of the repository policy to every staged path and every relevant outgoing tree. Include tracked and force-added files and files deleted from the tip. Candidate policy files, nested ignores and user excludes must not weaken the approved policy. Keep scanner-only document and .gitmodules exclusions, and keep symlink, gitlink, LFS and opaque input handling. Document and review any change in path scope. Approval of a matcher replacement alone does not authorize removing a filename restriction.
- Preserve personal paths across Windows, Linux and macOS, unapproved emails, credential and authenticated URL detection, the corrected npm token boundary rule, private AI conversation and session links, explicit sensitive fields, exact approved author/committer/tagger identities, messages, ref names, staged objects and outgoing history.
- Supersede the previous B3 decision. Remove generic phone-shaped numeric rules and arithmetic exceptions. Retain clearly labelled phone-number fields. Remove generic MAC matching and restrict hostname/computer-name detection to literal values in clearly sensitive local or device metadata. Unlabelled values and ambiguous hostnames may pass automated checks and remain in scope for manual review.
- Use maintainer-reviewed local hook and scanner sources and verify exact approved Git identities locally. Keep identity configuration local. V1 has no dedicated privacy workflow, required hosted privacy status, privacy-specific protected merge rule, dedicated privacy reporting service, workflow pins, trusted scanner bootstrap, installed hash machinery, or hosted privacy identity configuration. Preserve unrelated build, testing, formatting, Clippy and engineering CI.
- Manually review staged and outgoing material before publication. Browser uploads, remote edits and operations that bypass local hooks fall outside automatic scanner protection and require manual review before the information is published. Follow the existing prohibition on bypassing hooks. Report findings privately with redacted diagnostics.

Begin with the last maintainer-approved base policy and scan policy-change proposals under that policy. Adopt reviewed policy changes explicitly. Bound input and history inspection. Missing objects, invalid or unreadable input, and incomplete inspection fail closed. Keep diagnostics redacted. The scanner remains heuristic and does not certify absence of private data.

## Finite PR #3 acceptance checklist

1. Independently review one scoped implementation diff. Preserve previous candidate trees. Record the approved ignore policy source, filename scope differences and local approved-identity procedure.
2. Run a focused suite covering OS paths, unapproved emails, passwords/tokens/private keys, npm boundaries, authenticated URLs, private links, explicit sensitive identifiers and labelled phone fields. Check representative legitimate arithmetic, MAC-shaped text and ordinary hostname examples against the approved scope.
3. Check staged versus working-tree bytes, ignored tracked and force-added paths, independent policy input, retained scanner-only restrictions, prohibited intermediate history, exact approved and mismatched identities, sensitive messages and ref names, and missing or unreviewable objects failing closed.
4. Run formatting, Clippy with warnings denied and an offline locked build and test. Exercise pre-commit and pre-push in disposable repositories using a supported shell. Verify relevant message and merge hook behavior when retained. Check licences and sources if dependencies change.
5. Verify that the manual prepublication review procedure covers browser uploads, remote edits and operations outside local hook coverage. Confirm the scanner changes leave unrelated engineering CI intact. Keep §8.4 incomplete until the mandatory local controls are operational.

The historical mutation campaign is not a release gate for V1. Retain meaningful regression coverage for controls that remain. Document sanitized results and stop at the checklist plus the required independent review.
