#!/bin/bash
# Replay of the mutation check on merged CamCraft PRs (CamCraftLabs#55).
#   mutation/replay.sh SCRATCH_CLONE OUT_DIR replay-prs.txt
# replay-prs.txt: one "PR MERGE_SHA" per line. SCRATCH_CLONE is a clean scratch
# clone of CamCraft (never the maintainer's checkout). One PR at a time, at low
# priority; the results of each PR go to OUT_DIR/<PR>/.
set -u
clone=$1; out=$2; list=$3
here=$(cd "$(dirname "$0")" && pwd)
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$out/target}
while read -r pr sha; do
  [ -z "$pr" ] && continue
  start=$(date +%s)
  python3 -I "$here/mutation_check.py" --scratch-clone "$clone" --head "$sha" --out "$out/$pr" \
    > "$out/$pr.console.txt" 2>&1
  echo "$pr rc=$? wall=$(( $(date +%s) - start ))s" >> "$out/log.txt"
done < "$list"
echo ALLDONE >> "$out/log.txt"
