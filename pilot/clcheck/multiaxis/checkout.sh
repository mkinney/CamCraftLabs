#!/usr/bin/env bash
# Makes the CamCraft files the multi-axis catalog tests need, read-only, from a
# CamCraft git directory, into a fresh directory (CamCraftLabs#23, #95).
#
# Usage: pilot/clcheck/multiaxis/checkout.sh <camcraft-git-dir> <dest-dir>
#
# The files are written with `git show <ref>:<path>` (the user's rule for the
# read-only CamCraft clone); nothing in the CamCraft checkout is changed. The
# default ref is upstream/main; set CAMCRAFT_REF to check another ref.
# The CI lanes get the same files from a sparse actions/checkout of
# NeoTech/Camcraft instead.
set -euo pipefail
src=${1:?usage: checkout.sh <camcraft-git-dir> <dest-dir>}
dest=${2:?usage: checkout.sh <camcraft-git-dir> <dest-dir>}
ref=${CAMCRAFT_REF:-upstream/main}
files=(
  assets/machines/tilthead.mch
  assets/machines/tormach-770mx-microarc4.mch
  examples/catalog/multiaxis/five-axis/five-axis.camproj
  examples/catalog/multiaxis/five-axis/five-axis.nc
  examples/catalog/multiaxis/five-axis/model/five-axis.obj
  examples/catalog/multiaxis/indexed/indexed.camproj
  examples/catalog/multiaxis/indexed/indexed.nc
  examples/catalog/multiaxis/indexed/model/indexed.obj
  examples/catalog/multiaxis/wrapped/wrapped.camproj
  examples/catalog/multiaxis/wrapped/wrapped.nc
  examples/catalog/multiaxis/wrapped/model/wrapped.obj
)
if [ -e "$dest" ]; then
  echo "checkout.sh: $dest exists; use a new, empty directory" >&2
  exit 2
fi
mkdir -p "$dest"
for f in "${files[@]}"; do
  mkdir -p "$dest/$(dirname "$f")"
  git -C "$src" show "$ref:$f" > "$dest/$f"
done
echo "checkout.sh: $(git -C "$src" rev-parse "$ref") -> $dest (${#files[@]} files)"
