#!/usr/bin/env bash
set -euo pipefail

work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
mkdir "$work/bin"
awk '
  /- name: Publish the exact revision status$/ { step = 1 }
  step && /^        run: \|$/ { body = 1; next }
  body && /^          / { sub(/^          /, ""); print; next }
  body && !/^$/ { exit }
' .github/workflows/privacy-trusted.yml > "$work/reporter"
test -s "$work/reporter"

cat > "$work/bin/curl" <<'MOCK'
#!/usr/bin/env bash
set -euo pipefail
case "${!#}" in
  */pulls/3) cat "$FIXTURE/current" ;;
  */git/ref/heads/main) cat "$FIXTURE/main" ;;
  */statuses/*) printf '%s\n' "${!#}" > "$FIXTURE/destination"; cat > "$FIXTURE/status" ;;
  *) exit 1 ;;
esac
MOCK
chmod +x "$work/bin/curl"

export FIXTURE="$work" PATH="$work/bin:$PATH"
export GITHUB_EVENT_NAME=pull_request_target GITHUB_EVENT_PATH="$work/event" GITHUB_RUN_ID=42
unset STATUS_TOKEN
export SCAN_RESULT SCANNED_HEAD SCANNED_BASE
base=$(printf 'b%.0s' {1..40})
head=$(printf 'a%.0s' {1..40})
new=$(printf 'c%.0s' {1..40})

event() {
  jq -n --arg head "$1" --arg base "$base" \
    '{repository:{id:1493501879,full_name:"rtravel604-art/Nodecraft"},action:"synchronize",number:3,
      pull_request:{number:3,base:{repo:{id:1493501879},ref:"main",sha:$base},head:{sha:$head}}}' > "$work/event"
}

current() {
  jq -n --arg head "$1" \
    '{number:3,state:"open",base:{repo:{id:1493501879},ref:"main"},head:{sha:$head}}' > "$work/current"
}

main_ref() {
  jq -n --arg sha "$1" '{object:{type:"commit",sha:$sha}}' > "$work/main"
}

check() {
  local label=$1 expected=$2 exit_code=0
  rm -f -- "$work/status" "$work/destination"
  bash -eo pipefail "$work/reporter" >/dev/null 2>&1 || exit_code=$?
  if [[ "$expected" == blocked ]]; then
    [[ "$exit_code" != 0 && ! -e "$work/status" ]]
  else
    [[ "$exit_code" == 0 ]]
    jq -e --arg state "$expected" '.state == $state and .context == "Privacy verification"' "$work/status" >/dev/null
    [[ "$(cat "$work/destination")" == "https://api.github.com/repos/rtravel604-art/Nodecraft/statuses/$head" ]]
  fi
  printf 'Passed: %s\n' "$label"
}

event "$head"
current "$head"
main_ref "$base"
SCAN_RESULT=failure SCANNED_HEAD= SCANNED_BASE=
check 'scanner failure without scan attestation' failure
SCAN_RESULT=cancelled
check 'inspection cancelled' failure
SCAN_RESULT=skipped
check 'inspection skipped' failure
SCAN_RESULT=success
check 'success without scan attestation' failure
SCANNED_HEAD="$new" SCANNED_BASE="$base"
check 'wrong scanned head' failure
SCANNED_HEAD="$head" SCANNED_BASE="$new"
check 'wrong scanned base' failure
SCANNED_BASE="$base"
check 'verified scan of exact current head and base' success
rm -- "$work/main"
check 'current base unavailable' failure
main_ref "$base"
SCAN_RESULT=failure
check 'failure despite matching scan output' failure
SCAN_RESULT=success
main_ref "$new"
check 'base advanced before reporting' failure
main_ref "$base"
current "$new"
check 'PR head advanced before reporting' blocked
current "$head"
cp "$work/current" "$work/open"
jq '.state = "closed"' "$work/open" > "$work/current"
check 'closed pull request' blocked
jq '.base.ref = "another-branch"' "$work/open" > "$work/current"
check 'retargeted pull request' blocked
cp "$work/open" "$work/current"
event invalid
check 'invalid event revision' blocked
event "$head"
rm -- "$work/current"
check 'PR head unavailable from API' blocked

export GITHUB_EVENT_NAME=push GITHUB_SHA="$head"
jq -n --arg head "$head" --arg base "$base" '{repository:{id:1493501879,full_name:"rtravel604-art/Nodecraft"},ref:"refs/heads/main",deleted:false,forced:false,after:$head,before:$base}' > "$work/event"
main_ref "$head"
check 'verified main push' success
jq '.forced = true' "$work/event" > "$work/force"
mv "$work/force" "$work/event"
check 'verified forced push reports failure' failure
jq '.forced = false' "$work/event" > "$work/normal"
mv "$work/normal" "$work/event"
main_ref "$new"
check 'main advanced before reporting' blocked
