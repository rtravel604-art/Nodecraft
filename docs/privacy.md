# Repository privacy

Run the privacy checks before committing or pushing. They check what Git will record, including staged versions of files and files added and deleted in intermediate commits. A file in `.gitignore` can still be tracked or force-added. Deleting a file from the tip leaves its past versions in Git history.

## Install and verify the hooks

Use Git 2.30 or newer and Rust/Cargo 1.85 or newer. The hooks use a POSIX shell supplied by Git for Windows or available on Linux and macOS. The scanner builds offline and has no Rust dependencies. See the verification record for platform results.

Run these commands inside a trusted checkout. Review any existing `core.hooksPath` first and coordinate with the maintainer if it points to hooks you already use.

```sh
git config --local core.hooksPath .githooks
git config --local --get core.hooksPath
git ls-files --stage -- .githooks/pre-commit .githooks/pre-push
```

Expect `.githooks` as the configured path and mode `100755` on both entries. Run the integration tests below to exercise successful and blocked operations using a disposable repository and local remote. Review changes to the scanner and hooks before using them in a contributor's checkout.

## Approve commit identities

Ask the maintainer to approve the exact public name and email pair that will appear in Git history. GitHub provides a noreply address under **Settings → Emails**. Enable **Keep my email addresses private** and **Block command line pushes that expose my email** when available. GitHub's account setting checks the most recent commit. This repository checks every introduced commit's author and committer and every introduced annotated tag's tagger.

Set your local Git identity and register the approved pair. Replace the placeholders with the exact approved public values.

```sh
git config --local user.name "APPROVED PUBLIC NAME"
git config --local user.email "APPROVED_PUBLIC_EMAIL"
git config --local --add privacy.approvedIdentity "APPROVED PUBLIC NAME <APPROVED_PUBLIC_EMAIL>"
```

Add other reviewed public pairs when a push includes work by multiple contributors or GitHub-generated commits. A noreply domain alone does not establish approval. The pre-commit hook checks the effective author and committer at hook time. Git can supply final metadata at commit creation, so the push and CI checks inspect the recorded objects too. Commit messages first get checked after a commit exists.

The trusted CI scanner reads `NODECRAFT_PRIVACY_IDENTITIES` as a protected environment secret. Use only the two exact pairs already approved for issue #1, one per line in the same format. Missing or whitespace-only CI configuration fails the trusted check. An explicitly supplied local shell environment value overrides the local list.

## Run checks manually

Execute these commands from the repository root. Replace `BASE` and `HEAD` with the full object IDs. An all-zero base of the repository's hash width means a new reference and scans the entire reachable ancestry. The outgoing scan walks commits and their trees, including intermediate snapshots, so it can also report findings inherited from earlier snapshots.

```sh
cargo run --offline --locked --manifest-path tools/privacy/Cargo.toml -- staged
cargo run --offline --locked --manifest-path tools/privacy/Cargo.toml -- range BASE HEAD
cargo run --offline --locked --manifest-path tools/privacy/Cargo.toml -- audit
cargo test --offline --locked --manifest-path tools/privacy/Cargo.toml
```

Git supplies the actual push range to `pre-push` on standard input. For multi-reference pushes use that hook so every reference is checked. The scanner returns 0 on a clean scan, 1 on a finding, and 2 if required inspection could not finish. A failed check blocks the operation. Diagnostic fields include rule, object ID and line where available. Inspect the referenced object privately. Do not paste raw output from `git show` or `git cat-file` into a ticket. For a staged-only finding, fix or unstage the affected content and rescan. For any suspected exposure or sensitive history finding, stop publication and follow [SECURITY.md](../SECURITY.md).

## Coverage and limitations

The scanner checks the actual index, historical file paths and blobs, ref names, commit and annotated tag metadata, and the push destination for embedded credentials. Rules flag personal paths, email addresses outside the approved list, common credential patterns, certain labelled session or device identifiers, and prohibited paths. Push verification checks each new reference's complete ancestry, including tags and non-fast-forward updates. Incoming shallow or missing required history blocks the scan.

The scanner rejects opaque content, recognised LFS pointers, submodules and symlinks. It does not extract archives, follow submodules, retrieve LFS objects, or parse EXIF or embedded document metadata. Review necessary binary files under the repository's privacy and provenance rules. This version has no binary exemption; any exemption requires a dedicated reviewed ADR and a narrowly scoped implementation, for example binding the approved path and exact reviewed object.

Automated checks can miss arbitrary names, contact information, device identifiers, transformed secrets and unrecognised formats. Punctuation, code and public email addresses may trigger findings. Review staged diffs manually and assess potential exceptions through the repository's ADR process. The scanner caps individual objects at 4 MiB, text lines at 16 KiB, each Git listing at 16 MiB, aggregate object reads at 128 MiB, unique commits at 10,000, path entries at 100,000 and references at 1,024. Reaching a limit blocks the check. A read-only audit covers local reachable refs and HEAD. Reflogs, unreachable objects, hosted PR diffs and caches, deleted remote refs, external copies and LFS storage are outside its coverage.

## GitHub merge checks

The unprivileged workflow builds and tests the proposed code with read-only repository access and no identity secret. The trusted workflow runs from `main` for pull requests targeting `main` and pushes to `main`. It builds the scanner from a separately approved full commit ID and places proposed Git objects in a separate bare repository. The scanner inspects the exact PR head and its introduced history without checking out PR files or using the proposal's build inputs. The base must be an ancestor of the head, so an out-of-date PR must be updated and checked again. The reporting job has no access to the identity secret and posts to the inspected commit SHA.

The reporter authenticates the event head against the current PR before posting. If the exact head is verified, an inspection failure or missing scan attestation produces a failure status. A success requires the scanner to have attested the same head and base after completing the scan, with the PR base still current on `main`. If the head moved or cannot be independently verified, the reporter fails without posting to any revision. Branch rules must still require an up-to-date head and a trusted status source because the head or base can move after any API read.

### Bootstrap before enabling secrets

1. Establish an independently maintained scanner revision from a reviewed baseline separate from PR #2. Review its Cargo inputs and source and run its regression suite. Pin the full commit ID in the protected environment's `NODECRAFT_TRUSTED_SCANNER_SHA` variable. The scanner commit must be fetchable from Nodecraft. A PR head cannot serve as its own trust anchor.
2. Review the trusted workflow independently and establish it on `main` through a separately authorized rollout. From the approved checkout, use `git rev-parse APPROVED_COMMIT:.github/workflows/privacy-trusted.yml` to obtain its exact blob ID. Set `NODECRAFT_TRUSTED_WORKFLOW_BLOB` in the protected environment only after confirming that checkout. The job compares the pinned blob with the workflow file at GitHub's immutable workflow revision before running the scanner. Require independent review for changes to the workflow, either pin, and the branch allowed to access the environment.
3. Verify that the repository plan supports the `nodecraft-privacy-trusted` environment with deployments restricted to `main` and independent approval where available. Verify the restriction before provisioning the two approved pairs as an environment secret under separate authorization. A repository-wide secret can be referenced by other same-repository workflows, including a workflow modified by a PR.
4. Exercise same-repository and fork PRs with synthetic identities first. Verify the exact head check, stale head handling, missing pin, missing secret, masked logs, and lack of secret access in unprivileged jobs. A fork's trusted check can pass only after the base workflow obtains the protected environment and scans the fork's objects as data. A moved ref, denied environment access, or unscanned revision cannot earn a pass.
5. Verify that GitHub associates **Privacy verification** with the exact head SHA and that the merge rule requires a current head against the current base. A status from the generic GitHub Actions app alone does not establish which workflow emitted it. Use an enforced, independently sourced workflow where available, or a dedicated approved reporting app whose identity the branch rule can require. Until then, independently verify the linked trusted run, its exact head and base, workflow and scanner revisions, and result before merging.

If the plan cannot restrict the environment or enforce the trusted check source, keep the identity secret out of Actions and use a maintainer-controlled scanner against the exact proposed revisions. Keep automated enforcement marked incomplete. Feature-branch pushes still use the local pre-push hook. Hosted test results alone do not establish that the hooks ran.

Browser uploads bypass local hooks. They require equivalent manual privacy review before upload. Actions runs after GitHub receives the data, so it cannot prevent an upload or guarantee that sensitive material never reached GitHub. Keep detailed privacy evidence private and follow [SECURITY.md](../SECURITY.md) for reporting and remediation.

## Initial audit and verification

The non-shallow checkout at `50cd1e4` contained 9 tracked files. The local audit traversed 4 refs across the bundle and working branch, 19 reachable commits, 19 distinct root trees, 15 unique file blobs and 100 path entries. There were no annotated tags or findings for private paths, prohibited files, credentials or opaque content in the scanned history. The initial audit blocked on 38 unapproved author and committer records. After the maintainer confirmed the two exact public identity pairs, the local audit passed using only those pairs. The audit used the refs supplied in the bundle. Independent enumeration of GitHub's remote refs was unavailable.

| Check | Initial result |
| --- | --- |
| Rust formatting, Clippy with warnings denied, and dependency licence policy | Passed on Windows. |
| Staged index scan and synthetic outgoing-history cases | Passed on Windows. The staged project scan passed using the approved contributor identity without changing the operator's default Git identity. |
| Windows integration suite | Nine scanner cases passed in one run. The maintainer then ran the end-to-end hook test in a regular Windows terminal, where it passed. |
| Hook installation | Local hooks path configured and both scripts staged with executable Git modes. The end-to-end test verified clean operations and blocked violations through both hooks using disposable repositories and a local remote. |
| GitHub Actions and required merge check | The initial GitHub workflow build and tests passed. Its history check blocked an empty CI allowlist. The trusted workflow still requires independent bootstrap and hosted verification. |
| Linux and macOS | Tests have not run on either platform. |

AGENTS.md Section 8.4 remains pending until the CI check is verified, with manual merge verification documented where GitHub cannot require the check.

- [GitHub commit email settings](https://docs.github.com/en/account-and-profile/concepts/email-addresses)
- [GitHub push email privacy](https://docs.github.com/en/account-and-profile/how-tos/email-preferences/blocking-command-line-pushes-that-expose-your-personal-email-address)
- [GitHub required status check naming](https://docs.github.com/en/repositories/configuring-branches-and-merges/in-your-repository/managing-rulesets/troubleshooting-rules#required-status-checks)
