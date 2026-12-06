#!/bin/sh
# Makes a private checkout of one ref of a CamCraft clone, for the checks.
# The clone is only read: the new tree is a shared-object clone in <dest>,
# so the clone's HEAD, index and working tree are never touched.
# Usage: export-tree.sh <camcraft-clone> <ref> <dest>   (dest must not exist)
# Prints the commit that was checked out.
set -eu
clone=$1
ref=$2
dest=$3
[ ! -e "$dest" ] || { echo "export-tree: $dest exists" >&2; exit 2; }
sha=$(git -C "$clone" rev-parse --verify "$ref^{commit}")
git clone --quiet --shared --no-checkout "$clone" "$dest"
# testdata (models) is never checked out: the checks do not need it.
git -C "$dest" sparse-checkout set --no-cone '/*' '!/testdata'
git -C "$dest" -c advice.detachedHead=false checkout --quiet "$sha"
echo "$sha"
