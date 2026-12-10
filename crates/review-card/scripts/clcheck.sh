#!/usr/bin/env bash
# cl-check on the changed 3D outputs of one card (CamCraftLabs#181): the
# optional step of record-set.sh. Picks the cases of a cl-check cases file
# whose posted program differs between the base and the head outputs (or is
# new at the head), and runs `cl-check run --json` on them with the head's
# programs. The card reads the report with `review-card build
# --clcheck-report`.
#
#   clcheck.sh <cases.toml> <camcraft-src> <base-dir> <head-dir> <host> <report.json>
#
# <cases.toml>   a cl-check cases file (pilot/clcheck/cases.toml): its cases
#                are the scope; a changed program with no case is listed and
#                not checked.
# <camcraft-src> a CamCraft tree of the head (record-set.sh archives one); its
#                examples/catalog gives the .camproj files of the CL check.
# <base-dir> <head-dir>  the outputs of collect.sh at the base and the head.
# <host>         `local` or the ssh host of the docker host with the cl-check
#                containers (pilot/clcheck/containers.sh up <host> <commit>).
#                The containers read the part meshes from their own CamCraft
#                clone: bring them up at the head's commit, or at a commit
#                with the same meshes.
# <report.json>  where the report goes.
#
# CLCHECK_BIN names a cl-check binary; without it, cl-check is built from this
# repository. CLCHECK_SIM=1 runs the CAMotics stock check too (6 to 16 min a
# case, docs/clcheck-report.md); by default only the drop-cutter path checks
# of the NC and the CL run (--no-sim).
#
# Exit status: 0 the report is written (with or without findings); 3 no
# changed program of a case, so no report; 1 cl-check wrote no report; 2 usage.
set -eu
if [ $# -ne 6 ]; then
  echo "usage: clcheck.sh <cases.toml> <camcraft-src> <base-dir> <head-dir> <host> <report.json>" >&2
  exit 2
fi
cases=$1 src=$2 base=$3 head=$4 host=$5 report=$6
repo_root=$(cd "$(dirname "$0")/../../.." && pwd)
[ -f "$cases" ] || { echo "clcheck: no cases file $cases" >&2; exit 2; }
[ -d "$src/examples/catalog" ] || { echo "clcheck: $src has no examples/catalog" >&2; exit 2; }

# Name and program of each case: the `name` and `nc` keys of a [[case]]
# table, before its [[case.op]] tables.
pairs=$(awk '
  function val(s) { sub(/^[^=]*= *"/, "", s); sub(/".*$/, "", s); return s }
  function flush() { if (incase && name != "" && nc != "") print name "\t" nc; incase = 0 }
  /^\[\[case\]\]/ { flush(); incase = 1; name = ""; nc = ""; next }
  /^\[/ { flush(); next }
  incase && /^name *=/ { name = val($0) }
  incase && /^nc *=/ { nc = val($0) }
  END { flush() }
' "$cases")

selected=()
while IFS=$'\t' read -r name nc; do
  [ -n "$name" ] || continue
  [ -f "$head/$nc" ] || continue
  if [ ! -f "$base/$nc" ] || ! cmp -s "$base/$nc" "$head/$nc"; then
    selected+=(--case "$name")
    echo "clcheck: $name: $nc changed at the head"
  fi
done <<<"$pairs"

# Changed 3D programs that no case covers: named, not checked.
if [ -d "$head/examples/catalog/3d" ]; then
  while IFS= read -r -d '' f; do
    rel=${f#"$head"/}
    if [ ! -f "$base/$rel" ] || ! cmp -s "$base/$rel" "$f"; then
      printf '%s\n' "$pairs" | cut -f2 | grep -qxF "$rel" \
        || echo "clcheck: $rel changed but no case of $cases covers it: not checked" >&2
    fi
  done < <(find "$head/examples/catalog/3d" -name '*.nc' -print0)
fi

if [ ${#selected[@]} -eq 0 ]; then
  echo "clcheck: no program of a case in $cases changed; no report" >&2
  exit 3
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# The head's tree for cl-check: the catalog of the head's source with the
# programs the head posted over it (collect.sh's outputs, not the committed
# ones, which can be stale).
mkdir -p "$work/cc/examples"
cp -R "$src/examples/catalog" "$work/cc/examples/catalog"
cp -R "$head/examples/catalog/." "$work/cc/examples/catalog/"

bin=${CLCHECK_BIN:-}
if [ -z "$bin" ]; then
  (cd "$repo_root" && cargo build -q --release -p cl-check)
  bin=${CARGO_TARGET_DIR:-$repo_root/target}/release/cl-check
fi
sim=(--no-sim)
[ "${CLCHECK_SIM:-0}" = 1 ] && sim=()
rm -f "$report"
# cl-check exits 1 when there is a finding or an error: that is a report.
st=0
"$bin" run --cases "$cases" --camcraft "$work/cc" --host "$host" \
  "${selected[@]}" ${sim[@]+"${sim[@]}"} --json "$report" || st=$?
if [ ! -f "$report" ]; then
  echo "clcheck: cl-check wrote no report (exit $st)" >&2
  exit 1
fi
echo "clcheck: report $report (cl-check exit $st)"
