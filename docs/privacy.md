# Local repository privacy checks

Run the privacy checks before committing or pushing. The scanner reads staged
Git blobs and outgoing history, including files deleted in intermediate commits.
Review the exact material manually before publication.

## Set up reviewed local hooks

Use Git and Rust on a machine with a working POSIX shell or Git Bash. Build from
a maintainer-reviewed checkout. Keep that checkout separate from branches you
have not reviewed. Run the following from that reviewed checkout:

```sh
cargo build --offline --locked --manifest-path tools/privacy/Cargo.toml
```

In each working repository, set these absolute paths to the reviewed build and
the reviewed checkout's hook directory. Use the executable suffix on Windows.
Review any existing hook configuration before changing it, and integrate any
existing hooks manually.

```sh
git config --local privacy.scanner /absolute/reviewed/path/to/scanner
git config --local core.hooksPath /absolute/reviewed/path/to/.githooks
```

Keep the reviewed sources and executable current together. No hook rebuild is
performed. No hook uses a scanner executable from the current branch. A missing
scanner or failed check blocks the Git operation. Git settings and the
filesystem remain under local operator control.

## Approve the ignore policy and Git identities

Use the root ignore file from an explicitly approved commit. Resolve its blob
with `git rev-parse APPROVED_COMMIT:.gitignore`, verify the commit and blob, then
set `privacy.ignoreBlob` to that full blob ID in local Git configuration. Review
a proposed policy change with the previously approved blob before adopting a
replacement. The current branch's ignore file, nested ignore files and personal
exclusions are not inputs to the scanner's filename policy.

The approved root patterns apply to recorded paths, even when files are
tracked or force-added. Directory patterns also block a file with the same
name. In particular, the root policy applies personal directory names and the
Rust output directory at nested levels too. The supplemental document suffixes
and submodule configuration filename remain prohibited. The scanner checks
opaque content, Git links, symlinks, and content in otherwise allowed files
independently of these patterns.

Configure each approved public author, committer and tagger pair as a local
`privacy.approvedIdentity` entry in Git's standard name-and-email bracket form.
Use exact approved pairs. A noreply domain or bot suffix alone does not grant
approval. Keep identity configuration local and use an approved public commit
identity.

## Checks and prepublication review

The pre-commit and pre-merge-commit hooks scan the index. The commit-msg hook
checks Git's message file. Git can include a discarded diff in verbose messages.
Use a non-verbose commit when reviewing such a case and keep hooks enabled.
Pre-push inspects all supplied references and the introduced history. New refs
receive a conservative full ancestry scan. Exact identities, messages, paths
and refs are checked where applicable.

Use the reviewed executable for a manual `staged`, `range BASE HEAD`, or
`audit` check. Use full object IDs for a range. The results are 0 for clean, 1
for findings, and 2 for incomplete inspection. Stop on either failure. Missing
or shallow history, missing policy, malformed inputs, unsupported objects, and
resource limits fail closed. Diagnostics show categories and object identifiers.
Inspect matches privately under [SECURITY.md](../SECURITY.md).

The scanner detects personal paths, unapproved emails, credential formats and
assignments, authenticated URLs, private AI links and explicit sensitive fields.
The npm-prefixed token rule checks for an initial run of 16 ASCII letters or
digits. This cutoff is a local detection heuristic. It does not validate a token,
checksum or provider length. Labelled phone fields and explicit local or device
machine names are in scope. Unlabelled phone numbers, generic MAC-shaped values,
ambiguous hostnames, transformed secrets and unsupported formats can pass.
Opaque content, recognised LFS pointers, symlinks and submodules are blocked
pending separate review. Archives and embedded metadata are not inspected.

Before committing or pushing, review the staged and outgoing changes, messages,
identities and references. Review hosted PR text, attachments and prospective
merge messages before sending them. Browser uploads, remote edits and operations
outside local hook coverage need manual privacy review before publication. Keep
the existing prohibition on bypassing local hooks.

See [ADR 0002](adr/0002-repository-privacy-v1.md) for the finite local acceptance
checklist. AGENTS.md Section 8.4 remains incomplete until the retained mandatory
controls are verified in use.
