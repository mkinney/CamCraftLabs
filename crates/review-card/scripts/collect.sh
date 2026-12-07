#!/usr/bin/env bash
# Machine outputs of one CamCraft revision (CamCraftLabs#31): posts every catalog
# case with that revision's own `camcraft-cli script` (the run line of the
# catalog's README: from the case directory), and copies its committed golden
# files. Reads CamCraft with `git archive` only: no checkout, no HEAD change.
#
#   collect.sh <camcraft-git-dir> <ref> <camcraft-cli-binary> <out-dir>
#
# <camcraft-cli-binary> must be built from the same <ref>: the post code is
# what changes between main and a PR head. Writes, under <out-dir>, the same
# paths that CamCraft has: examples/catalog/<family>/<case>/<case>.nc (or
# refusal.txt) and crates/app/tests/golden/**. Committed programs are removed
# before a run, so a case that no longer posts shows as missing, not as stale.
# A refusal case keeps the stderr lines that start with "camcraft-cli: ",
# without that prefix (the catalog's own refusal.txt format).
# Exit status is 0 even when cases do not post: they show as removed in the
# card. The count is printed on the last line. Exit status is 1 when the
# revision has no build.camscript at all (wrong ref or moved catalog): a run
# that posts nothing must not look like a run that changed nothing.
# Needs bash (read -d); run it as `bash collect.sh ...`.

set -u
if [ $# -ne 4 ]; then
  echo "usage: collect.sh <camcraft-git-dir> <ref> <camcraft-cli-binary> <out-dir>" >&2
  exit 2
fi
repo=$1 ref=$2 cli=$3 out=$4
case $cli in /*) ;; *) cli=$(pwd)/$cli ;; esac
mkdir -p "$out" || exit 2
out=$(cd "$out" && pwd)
work=$(mktemp -d) || exit 2
trap 'rm -rf "$work"' EXIT

git -C "$repo" archive "$ref" examples/catalog crates/app/tests/golden | tar -x -C "$work" || exit 2

mkdir -p "$out/crates/app/tests/golden"
cp -R "$work/crates/app/tests/golden/." "$out/crates/app/tests/golden/"

failed=0
(cd "$work" && find examples/catalog -name build.camscript -print0 | sort -z) >"$work/scripts.list"
if [ ! -s "$work/scripts.list" ]; then
  echo "collect: $ref has no examples/catalog/**/build.camscript" >&2
  exit 1
fi
while IFS= read -r -d '' script; do
  rel=$(dirname "$script")
  src="$work/$rel"
  run="$work/run/$rel"
  mkdir -p "$run" "$out/$rel"
  cp -R "$src/." "$run/"
  find "$run" -maxdepth 1 \( -name '*.nc' -o -name '*.ISO' -o -name '*.SBL' -o -name '*.SBR' -o -name refusal.txt \) -exec rm -f {} +
  if grep -q '^expect *= *["'"'"']refusal' "$src/case.toml" 2>/dev/null; then
    (cd "$run" && "$cli" script build.camscript >/dev/null 2>"$run/stderr.txt")
    sed -n 's/^camcraft-cli: //p' "$run/stderr.txt" >"$out/$rel/refusal.txt"
  else
    if ! (cd "$run" && "$cli" script build.camscript >/dev/null 2>"$run/stderr.txt"); then
      failed=$((failed + 1))
      echo "collect: $rel: build failed: $(tail -n 1 "$run/stderr.txt")" >&2
    fi
  fi
  for f in "$run"/*.nc "$run"/*.ISO "$run"/*.SBL "$run"/*.SBR; do
    [ -f "$f" ] && cp "$f" "$out/$rel/"
  done
done <"$work/scripts.list"
echo "collect: $ref done, $failed case(s) did not post" >&2
