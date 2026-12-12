#!/bin/sh
set -eu
export GIT_NO_REPLACE_OBJECTS=1

fail() {
    printf '%s\n' 'privacy: hook installation failed; verify the reviewed revision and local toolchain' >&2
    exit 2
}

revision=${1:-}
case "$revision" in
    ''|*[!0-9a-f]*) fail ;;
esac
case "${#revision}" in 40|64) ;; *) fail ;; esac
resolved=$(git rev-parse --verify "$revision^{commit}" 2>/dev/null) || fail
[ "$resolved" = "$revision" ] || fail

base=$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null) || fail
case "$base" in
    /*|[A-Za-z]:/*) ;;
    *) fail ;;
esac
existing=$(git config --get core.hooksPath 2>/dev/null) || {
    code=$?
    [ "$code" -eq 1 ] || fail
    existing=
}
case "$existing" in
    ''|.githooks|"$base"/nodecraft-privacy.*) ;;
    *) printf '%s\n' 'privacy: existing custom hooks require manual integration' >&2; exit 2 ;;
esac

directory=$(mktemp -d "$base/nodecraft-privacy.XXXXXXXX" 2>/dev/null) || fail
build=$(mktemp -d 2>/dev/null) || fail
# Build outside the checkout, including outside the search path of rustup's
# project-specific toolchain files. Only remove the empty temporary directory.
trap 'rmdir -- "$build" >/dev/null 2>&1 || :' EXIT
build_path=$(CDPATH='' cd -- "$build" && pwd -P) || fail
worktree=$(git rev-parse --show-toplevel 2>/dev/null) || fail
worktree_path=$(CDPATH='' cd -- "$worktree" && pwd -P) || fail
case "$build_path/" in "$worktree_path/"*) fail ;; esac
# Prepare in a fresh directory. Only switch the Git setting after the build and hash succeed.
# The trusted scanner has no third-party crates or build script. Compile the two pinned source files
# directly so neither worktree nor per-project Cargo configuration can influence the build.
if ! (
    git show "$revision:tools/privacy/src/main.rs" > "$directory/main.rs" &&
    git show "$revision:tools/privacy/src/rules.rs" > "$directory/rules.rs" &&
    cd "$build_path" &&
    rustc --edition=2021 --crate-name nodecraft_privacy --forbid unsafe_code -O \
        "$directory/main.rs" -o "$directory/nodecraft-privacy.exe"
) >/dev/null 2>&1; then
    fail
fi

for name in pre-commit pre-merge-commit commit-msg pre-push privacy-dispatch; do
    git show "$revision:.githooks/$name" > "$directory/$name" 2>/dev/null || fail
    chmod +x "$directory/$name" 2>/dev/null || fail
done
git hash-object --no-filters -- "$directory/nodecraft-privacy.exe" > "$directory/scanner-object" 2>/dev/null || fail
printf '%s\n' "$revision" > "$directory/scanner-revision" || fail
git config --local core.hooksPath "$directory" 2>/dev/null || fail
printf '%s\n' 'privacy: installed hooks from the approved revision'
