#!/usr/bin/env bash
# Records the expected digest of the conformance cases (CamCraftLabs#180):
# writes the cases with make_cases.py, then runs the real `coor digest` of
# NeoTech/agent-swarm over them, with fake_gh.py in place of the GitHub CLI
# (coor's COOR_GH setting), and keeps its output as coor-digest.txt.
#
#   record.sh <coor-binary> <out-dir>
#
# <coor-binary> is built from NeoTech/agent-swarm at the commit that
# docs/decisions/180-review-queue-digest.md names (`cargo build --release -p
# coor`). Nothing goes to GitHub: every gh call goes to fake_gh.py, which
# fails each call that it does not know. The test
# crates/review-tui/tests/digest_conformance.rs reads <out-dir>.
set -eu
if [ $# -ne 2 ]; then
  echo "usage: record.sh <coor-binary> <out-dir>" >&2
  exit 2
fi
coor=$1 out=$2
here=$(cd "$(dirname "$0")" && pwd)
rm -f "$out"/pr-*.json "$out"/pr-*.diff
python3 -I "$here/make_cases.py" "$out"
chmod +x "$here/fake_gh.py"
gh_wrapper=$(mktemp)
trap 'rm -f "$gh_wrapper"' EXIT
printf '#!/bin/sh\nexec python3 -I "%s" "$@"\n' "$here/fake_gh.py" >"$gh_wrapper"
chmod +x "$gh_wrapper"
COOR_GH=$gh_wrapper FAKE_GH_DIR=$out "$coor" digest >"$out/coor-digest.txt"
echo "record: $(grep -c '^\(REVIEWED\|wait    \) #' "$out/coor-digest.txt") PRs listed; $out/coor-digest.txt"
