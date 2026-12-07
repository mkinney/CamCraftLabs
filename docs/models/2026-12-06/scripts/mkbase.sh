#!/bin/bash
# Provenance: clean-room task snapshot of the 2026-12-06 model-by-role bench (CamCraftLabs#61); our own script.
# mkbase.sh <task-id> : snapshot the PR's parent commit (tasks.json) into $BENCH_DIR/wt/base-<task-id> with
# `git archive` (the clone's HEAD is never moved), as a fresh one-commit repository with no remote (nothing can be pushed).
# Clean room: *.cps, assets/posts, crates/post/tests/recorded, crates/app/tests/golden/nc and .claude/ are left out.
# Then the build is warmed with the task's "warm" command, so every model starts from the same state.
# Repositories: $CAMCRAFT_REPO (clone of NeoTech/Camcraft) and $SWARM_REPO (clone of NeoTech/agent-swarm).
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
BENCH=${BENCH_DIR:-bench-out}; T=$1; D=$BENCH/wt/base-$T
get() { python3 -I -c 'import json,sys; v=json.load(open(sys.argv[1]))[sys.argv[2]][sys.argv[3]]; print(" ".join(v) if isinstance(v,list) else v)' "$HERE/tasks.json" "$T" "$1"; }
case "$(get repo)" in
  Camcraft) REPO=${CAMCRAFT_REPO:?set CAMCRAFT_REPO} ;;
  agent-swarm) REPO=${SWARM_REPO:?set SWARM_REPO} ;;
esac
PARENT=$(get parent); WARM=$(get warm)
rm -rf "$D"; mkdir -p "$D"
git -C "$REPO" archive --format=tar "$PARENT" -- . ':(exclude,glob)**/*.cps' ':(exclude)assets/posts' \
  ':(exclude)crates/post/tests/recorded' ':(exclude)crates/app/tests/golden/nc' ':(exclude).claude' | tar -x -C "$D"
cd "$D"
git init -q -b bench
git -c core.hooksPath=/dev/null add -A
git -c user.name=bench -c user.email=bench@localhost -c core.hooksPath=/dev/null commit -q -m "snapshot of $PARENT"
CARGO_NET_OFFLINE=true bash -c "$WARM" 2>&1 | tail -3
git status --porcelain | head -5
echo "base-$T ready"
