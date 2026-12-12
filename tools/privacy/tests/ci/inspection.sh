#!/usr/bin/env bash
set -euo pipefail

work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
mkdir "$work/bin" "$work/repository"
extract() {
    awk -v heading="$1" '
      index($0, "- name: " heading) && $0 ~ heading "$" { step = 1 }
      step && /^        run: \|$/ { body = 1; next }
      body && /^          / { sub(/^          /, ""); print; next }
      body && !/^$/ { exit }
    ' .github/workflows/privacy-trusted.yml > "$2"
    test -s "$2"
}
extract 'Fetch and validate Git objects' "$work/inspect"
extract 'Verify introduced history' "$work/scan"
export REAL_GIT
REAL_GIT=$(command -v git)
export FIXTURE_REPO="$work/repository"
git -C "$FIXTURE_REPO" init -q -b main
git -C "$FIXTURE_REPO" config user.name 'Invented Reviewer'
git -C "$FIXTURE_REPO" config user.email "$(printf '%s@%s' review example.invalid)"
mkdir -p "$FIXTURE_REPO/.github/workflows" "$FIXTURE_REPO/tools/privacy"
cp .github/workflows/privacy-trusted.yml "$FIXTURE_REPO/.github/workflows/"
printf '%s\n' 'trusted source fixture' > "$FIXTURE_REPO/tools/privacy/reference"
git -C "$FIXTURE_REPO" add .
git -C "$FIXTURE_REPO" commit -qm baseline
base=$(git -C "$FIXTURE_REPO" rev-parse HEAD)
blob=$(git -C "$FIXTURE_REPO" rev-parse HEAD:.github/workflows/privacy-trusted.yml)
git -C "$FIXTURE_REPO" switch -qc proposed
printf '%s\n' 'proposed source fixture' > "$FIXTURE_REPO/tools/privacy/reference"
git -C "$FIXTURE_REPO" commit -qam proposed
head=$(git -C "$FIXTURE_REPO" rev-parse HEAD)
git -C "$FIXTURE_REPO" update-ref refs/pull/3/head "$head"

cat > "$work/bin/git" <<'MOCK'
#!/usr/bin/env bash
set -eu
args=()
for arg do
    if [[ "$arg" == https://github.com/rtravel604-art/Nodecraft.git ]]; then
        args+=("$FIXTURE_REPO")
    else
        args+=("$arg")
    fi
done
exec "$REAL_GIT" "${args[@]}"
MOCK
chmod +x "$work/bin/git"

export PATH="$work/bin:$PATH"
export GITHUB_EVENT_PATH="$work/event" GITHUB_OUTPUT="$work/output"
export GITHUB_EVENT_NAME=pull_request_target GITHUB_SHA="$head"
export TRUSTED_REVISION="$base" WORKFLOW_REVISION="$base" TRUSTED_WORKFLOW_BLOB="$blob"
export FETCH_TOKEN=
export RUNNER_TEMP
seq=0
pr() {
    jq -n --arg base "$1" --arg head "$2" \
      '{repository:{id:1493501879,full_name:"rtravel604-art/Nodecraft"},action:"synchronize",number:3,
        pull_request:{number:3,base:{repo:{id:1493501879,full_name:"rtravel604-art/Nodecraft"},ref:"main",sha:$base},
        head:{repo:{id:225},sha:$head,ref:"proposed"}}}' > "$GITHUB_EVENT_PATH"
}
inspect() {
    local result=$1 label=$2 exit_code=0
    seq=$((seq + 1))
    RUNNER_TEMP="$work/run-$seq"
    mkdir "$RUNNER_TEMP"
    : > "$GITHUB_OUTPUT"
    bash -eo pipefail "$work/inspect" >/dev/null 2>&1 || exit_code=$?
    if [[ "$result" == accepted ]]; then
        [[ "$exit_code" == 0 ]]
        grep -Fx "head=$head" "$GITHUB_OUTPUT" >/dev/null
        grep -Fx 'trusted source fixture' "$RUNNER_TEMP/nodecraft-privacy-source/tools/privacy/reference" >/dev/null
        test ! -e "$RUNNER_TEMP/nodecraft-privacy-history.git/tools/privacy/reference"
    else
        [[ "$exit_code" != 0 && ! -s "$GITHUB_OUTPUT" ]]
    fi
    printf 'Passed: %s\n' "$label"
}

pr "$base" "$head"
inspect accepted 'fork objects are separate from trusted build inputs'
TRUSTED_REVISION=
inspect blocked 'missing scanner pin'
TRUSTED_REVISION="$head"
inspect blocked 'scanner pin from unmerged proposed branch'
TRUSTED_REVISION="$base"
TRUSTED_WORKFLOW_BLOB="$head"
inspect blocked 'workflow blob drift'
TRUSTED_WORKFLOW_BLOB="$blob"
pr "$head" "$base"
inspect blocked 'PR head no longer matches its event'
pr "$(printf 'd%.0s' {1..40})" "$head"
inspect blocked 'comparison history unavailable'
# Exercise the ancestor case with an existing but unrelated commit, not a missing object.
tree=$(git -C "$FIXTURE_REPO" rev-parse "$base^{tree}")
unrelated=$(git -C "$FIXTURE_REPO" commit-tree "$tree" -m 'Unrelated root')
git -C "$FIXTURE_REPO" update-ref refs/heads/unrelated "$unrelated"
pr "$unrelated" "$head"
inspect blocked 'base is not an ancestor of the PR head'

GITHUB_EVENT_NAME=push
jq -n --arg base "$base" --arg head "$head" \
  '{repository:{id:1493501879,full_name:"rtravel604-art/Nodecraft"},ref:"refs/heads/main",
    deleted:false,forced:true,before:$base,after:$head}' > "$GITHUB_EVENT_PATH"
inspect blocked 'forced main push'
GITHUB_EVENT_NAME=pull_request_target
pr "$base" "$head"
inspect accepted 'scan inputs available'
mkdir -p "$RUNNER_TEMP/nodecraft-privacy-source/tools/privacy/target/debug"
scanner="$RUNNER_TEMP/nodecraft-privacy-source/tools/privacy/target/debug/nodecraft-privacy"
printf '%s\n' '#!/usr/bin/env bash' 'exit "${SCAN_FIXTURE_STATUS:-0}"' > "$scanner"
chmod +x "$scanner"
export SCAN_HEAD="$head" SCAN_BASE="$base" SCAN_REF=refs/heads/proposed SCAN_FIXTURE_STATUS=0
export NODECRAFT_PRIVACY_IDENTITIES=
: > "$GITHUB_OUTPUT"
if bash -eo pipefail "$work/scan" >/dev/null 2>&1; then exit 1; fi
test ! -s "$GITHUB_OUTPUT"
printf '%s\n' 'Passed: empty identity policy cannot attest'
NODECRAFT_PRIVACY_IDENTITIES='synthetic test value'
SCAN_FIXTURE_STATUS=1
if bash -eo pipefail "$work/scan" >/dev/null 2>&1; then exit 1; fi
test ! -s "$GITHUB_OUTPUT"
printf '%s\n' 'Passed: failed scanner cannot attest'
SCAN_FIXTURE_STATUS=0
bash -eo pipefail "$work/scan" >/dev/null 2>&1
grep -Fx "head=$head" "$GITHUB_OUTPUT" >/dev/null
grep -Fx "base=$base" "$GITHUB_OUTPUT" >/dev/null
printf '%s\n' 'Passed: completed scanner attests exact range'
