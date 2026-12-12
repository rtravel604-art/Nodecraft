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

The maintainer should set the Actions repository variable `NODECRAFT_PRIVACY_IDENTITIES` to the approved pairs, one per line in the same format. Include any GitHub-generated identity that the maintainer has verified and approved. This variable is for public identities only. An empty list approves no identities. If the same variable is set locally it overrides the local list.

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

Under **Settings → Rules → Rulesets** or **Settings → Branches**, protect `main` where the repository plan supports it. Require pull requests, independent review, and the **Privacy verification** check from GitHub Actions. Test the rule with a PR before relying on it. If these features are unavailable, verify the check on the exact revision to merge and record that verification before merging.

Require maintainer review of changes to the privacy workflow, scanner, hooks, dependency policy and any future exceptions. CI runs the proposed scanner and tests in an unprivileged pull request job with read-only repository access and no configured repository secrets. Because changes under review can modify their own check, status alone cannot establish the integrity of a change to these files. Use an independent trusted workflow or required review controls where available.

Browser uploads bypass local hooks. They require equivalent manual privacy review before upload. Actions runs after GitHub receives the data, so it cannot prevent an upload or guarantee that sensitive material never reached GitHub. Keep detailed privacy evidence private and follow [SECURITY.md](../SECURITY.md) for reporting and remediation.

## Initial audit and verification

The non-shallow checkout at `50cd1e4` contained 9 tracked files. The local audit traversed 4 refs across the bundle and working branch, 19 reachable commits, 19 distinct root trees, 15 unique file blobs and 100 path entries. There were no annotated tags or findings for private paths, prohibited files, credentials or opaque content in the scanned history. The initial audit blocked on 38 unapproved author and committer records. After the maintainer confirmed the two exact public identity pairs, the local audit passed using only those pairs. The audit used the refs supplied in the bundle. Independent enumeration of GitHub's remote refs was unavailable.

| Check | Initial result |
| --- | --- |
| Rust formatting, Clippy with warnings denied, and dependency licence policy | Passed on Windows. |
| Staged index scan and synthetic outgoing-history cases | Passed on Windows. The staged project scan passed using the approved contributor identity without changing the operator's default Git identity. |
| Windows integration suite | Nine scanner cases passed in one run. The maintainer then ran the end-to-end hook test in a regular Windows terminal, where it passed. |
| Hook installation | Local hooks path configured and both scripts staged with executable Git modes. The end-to-end test verified clean operations and blocked violations through both hooks using disposable repositories and a local remote. |
| GitHub Actions and required merge check | Workflow prepared locally. GitHub execution, merge protection availability, and required-check configuration remain unverified. |
| Linux and macOS | Tests have not run on either platform. |

AGENTS.md Section 8.4 remains pending until the CI check is verified, with manual merge verification documented where GitHub cannot require the check.

- [GitHub commit email settings](https://docs.github.com/en/account-and-profile/concepts/email-addresses)
- [GitHub push email privacy](https://docs.github.com/en/account-and-profile/how-tos/email-preferences/blocking-command-line-pushes-that-expose-your-personal-email-address)
- [GitHub required status check naming](https://docs.github.com/en/repositories/configuring-branches-and-merges/in-your-repository/managing-rulesets/troubleshooting-rules#required-status-checks)
