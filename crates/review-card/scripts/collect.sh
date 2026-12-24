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
#
# With COLLECT_RENDER=1 (CamCraftLabs#183) every case that posted clean is
# also rendered by the same camcraft-cli: render.camscript (beside this file)
# loads the <case>.camproj the build saved, generates it, and asks CamCraft's
# own headless render (the MCP tool `render_stock`, through `cam.call`) for the
# simulated stock after each operation, by deleting the operations after it,
# last first. Under <out-dir>/renders/<case path>/ it writes, per operation
# index <i> in program order: <i>.op (the operation's key), <i>.params (its
# get_job entry), and <i>.png or <i>.refused (the render's refusal). A run
# that stops before its last line writes error.txt beside what it rendered.
# Needs `base64 -d`.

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
here=$(cd "$(dirname "$0")" && pwd)
render=${COLLECT_RENDER:-0}
# Renders of an earlier run into the same <out-dir> never pair with this one.
rm -rf "$out/renders"

# The render of one case that posted clean (see the top of this file). The
# build script saves <case>.camproj before it posts, so a clean build has
# written it at this revision.
render_case() {
  rel=$1 run=$2
  name=$(basename "$rel")
  rdir=$out/renders/$rel
  rm -rf "$rdir"
  mkdir -p "$rdir"
  case $name in
    *[!A-Za-z0-9._-]*) echo "the case name is not a plain file name" >"$rdir/error.txt"; return ;;
  esac
  if [ ! -f "$run/$name.camproj" ]; then
    echo "the build saved no $name.camproj" >"$rdir/error.txt"
    return
  fi
  sed "s/@PROJECT@/$name.camproj/" "$here/render.camscript" >"$run/review-card-render.camscript"
  # A refusal that render.camscript catches still exits 1: the run is whole
  # when its last line says so.
  (cd "$run" && "$cli" script review-card-render.camscript </dev/null >"$run/render.out" 2>"$run/render.err")
  if ! grep -qx 'review-card-render done' "$run/render.out"; then
    echo "render stopped: $(tail -n 1 "$run/render.err")" >"$rdir/error.txt"
  fi
  tag=review-card-render
  for i in $(sed -n "s/^$tag \([0-9][0-9]*\) op .*/\1/p" "$run/render.out"); do
    sed -n "s/^$tag $i op //p" "$run/render.out" >"$rdir/$i.op"
    sed -n "s/^$tag $i params //p" "$run/render.out" >"$rdir/$i.params"
    if grep -q "^$tag $i png " "$run/render.out"; then
      sed -n "s/^$tag $i png //p" "$run/render.out" | base64 -d >"$rdir/$i.png" 2>/dev/null || {
        rm -f "$rdir/$i.png"
        echo "the PNG did not decode" >"$rdir/$i.refused"
      }
    else
      sed -n "s/^$tag $i refused //p" "$run/render.out" >"$rdir/$i.refused"
      [ -s "$rdir/$i.refused" ] || echo "no picture and no refusal" >"$rdir/$i.refused"
    fi
  done
}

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
  # The lint of the card picks the rule set by the machine of the case (CamCraftLabs#1167).
  [ ! -f "$src/case.toml" ] || cp "$src/case.toml" "$out/$rel/"
  find "$run" -maxdepth 1 \( -name '*.nc' -o -name '*.ISO' -o -name '*.SBL' -o -name '*.SBR' -o -name refusal.txt \) -exec rm -f {} +
  if grep -q '^expect *= *["'"'"']refusal' "$src/case.toml" 2>/dev/null; then
    (cd "$run" && "$cli" script build.camscript >/dev/null 2>"$run/stderr.txt")
    sed -n 's/^camcraft-cli: //p' "$run/stderr.txt" >"$out/$rel/refusal.txt"
  else
    if ! (cd "$run" && "$cli" script build.camscript >/dev/null 2>"$run/stderr.txt"); then
      failed=$((failed + 1))
      echo "collect: $rel: build failed: $(tail -n 1 "$run/stderr.txt")" >&2
    elif [ "$render" = 1 ]; then
      render_case "$rel" "$run"
    fi
  fi
  for f in "$run"/*.nc "$run"/*.ISO "$run"/*.SBL "$run"/*.SBR; do
    [ -f "$f" ] && cp "$f" "$out/$rel/"
  done
done <"$work/scripts.list"
echo "collect: $ref done, $failed case(s) did not post" >&2
