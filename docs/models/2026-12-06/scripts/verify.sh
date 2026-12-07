#!/bin/bash
# Provenance: fail-on-parent / pass-on-merge check of a worker task, 2026-12-06 model-by-role bench (CamCraftLabs#61); our own script.
# verify.sh <task-id> : on two copies of $BENCH_DIR/wt/base-<task-id>:
#   fail copy: overlay only the merged PR's test files and run testcmd -> must FAIL (the tests discriminate)
#   pass copy: overlay every file of `git diff parent merge` (clean-room paths left out) -> must PASS
# Writes $BENCH_DIR/verify/<task-id>.{baseline-fail,merge-pass}.txt and removes both copies.
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
BENCH=${BENCH_DIR:-bench-out}; T=$1; OUTD=$BENCH/verify; mkdir -p "$OUTD"
get() { python3 -I -c 'import json,sys; v=json.load(open(sys.argv[1]))[sys.argv[2]][sys.argv[3]]; print(" ".join(v) if isinstance(v,list) else v)' "$HERE/tasks.json" "$T" "$1"; }
case "$(get repo)" in Camcraft) REPO=$CAMCRAFT_REPO ;; agent-swarm) REPO=$SWARM_REPO ;; esac
PARENT=$(get parent); MERGE=$(get merge); TESTS=$(get tests); TESTCMD=$(get testcmd)
BASE=$BENCH/wt/base-$T; F=$BENCH/wt/vfail-$T; P=$BENCH/wt/vpass-$T
rm -rf "$F" "$P"; cp -R "$BASE" "$F"; cp -R "$BASE" "$P"
for f in $TESTS; do mkdir -p "$F/$(dirname "$f")"; git -C "$REPO" show "$MERGE:$f" > "$F/$f"; done
git -C "$REPO" diff --name-status --no-renames "$PARENT" "$MERGE" -- . ':(exclude,glob)**/*.cps' ':(exclude)assets/posts' \
  ':(exclude)crates/post/tests/recorded' ':(exclude)crates/app/tests/golden/nc' ':(exclude).claude' |
while IFS=$'\t' read -r st f; do
  if [ "$st" = D ]; then rm -f "$P/$f"; else mkdir -p "$P/$(dirname "$f")"; git -C "$REPO" show "$MERGE:$f" > "$P/$f"; fi
done
run() { ( cd "$1" && CARGO_NET_OFFLINE=true bash -c "$TESTCMD" ) > "$2" 2>&1; echo "$(basename "$2"): rc=$?"; }
run "$F" "$OUTD/$T.baseline-fail.txt"
run "$P" "$OUTD/$T.merge-pass.txt"
rm -rf "$F" "$P"
