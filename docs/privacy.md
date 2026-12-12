# Manual repository privacy review

The maintainer authorized retirement of the V1 scanner and its dedicated hooks
under [issue #6](https://github.com/rtravel604-art/Nodecraft/issues/6). Maintaining
a separate reviewed build, identity configuration and hook installation added
work while publication still required manual review. Reviewers now perform
the checks directly. There is no automatic block if someone misses a step.
The disclosure restrictions in [AGENTS.md](../AGENTS.md) section 8 still apply.

## Before every commit

1. Check the effective author and committer privately against exact approved
   public name and email pairs. A noreply address alone is insufficient.
   Review the proposed message, trailers and branch name.
2. Inspect Git status, staged names and the staged diff with external diff
   drivers and text conversion disabled. Review complete staged blobs where
   context is missing. Include both sides of renames and check metadata.
3. Compare every recorded path, including tracked paths, with the last
   maintainer-approved root ignore rules. Evaluate proposed exceptions under
   the previous policy. Also exclude .gitmodules and files with PDF, DOC,
   DOCX, XLS, XLSX, PPT, PPTX, ODT, ODS, RTF or PSD extensions. Check directory
   names at every depth, including files named like excluded directories.
4. Check text and metadata for personal paths, accounts, private contact or
   device details, credentials, authenticated links, private sessions,
   observations, logs and reports. Block symlinks, submodules, LFS pointers,
   archives and opaque or binary data pending separate inspection and approval.

## Before every push or publication

1. Confirm the destination and every outgoing ref. Establish the remote base
   for each ref. For a new branch verify the shared base against the remote.
   Inspect all history being introduced, including merged branches. Stop if
   history is missing or the outgoing set cannot be determined.
2. List every outgoing commit and inspect each against each parent, including
   intermediate files later removed. Review newly introduced blobs, trees,
   messages, trailers, annotations, metadata and exact author, committer and
   tagger identities as above.
3. Inspect public text, diffs, attachments, proposed merge messages, browser
   uploads and remote edits before submission. Repeat review after changes.
   Record only sanitized scope, revisions, results and unresolved gaps.

Stop on any finding or incomplete review. Follow [SECURITY.md](../SECURITY.md)
privately. Never bypass installed hooks. Existing clones may still reference
external hooks or scanner builds. Have their owners review those settings
separately before use. This change does not alter local Git configuration.
