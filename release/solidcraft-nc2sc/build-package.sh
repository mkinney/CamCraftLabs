#!/bin/sh
# Builds the nc2sc SolidCraft plugin's package folder (plugin.json, the Wasm
# component, its icon and its tests/ cases with their programs) into the given
# folder, from a checkout of mkinney/nc2sc. The release workflow of the public
# plugin repository runs this script at the CamCraftLabs commit, on the nc2sc
# commit, both named in its source.toml (CamCraftLabs#1166).
# Original script.
#
# The contract with nc2sc: plugin/package.sh <out folder> builds the component
# and writes the package folder. plugin.json must have
#   "id": "nc2sc",
#   "updates": {"github": "mkinney/solidcraft-nc2sc"},
#   "min_host_version": "0.67.0" or later,
# no permissions, and a tests/ case for every entry (the workflow runs
# `solidcraft-cli plugin test --require-cases` on the zip's files plus tests/).
# package.sh may use cargo with the target wasm32-unknown-unknown and the
# programs that the plugin repository's ci/install-tools.sh puts on PATH:
# solidcraft-cli and wasm-tools.
set -eu

out=${1:?usage: build-package.sh <out folder> <nc2sc checkout>}
source=${2:?usage: build-package.sh <out folder> <nc2sc checkout>}

if [ ! -f "$source/plugin/package.sh" ]; then
  echo "no plugin to package: $source has no plugin/package.sh (mkinney/nc2sc#22)" >&2
  exit 1
fi
sh "$source/plugin/package.sh" "$out"
test -f "$out/plugin.json" || { echo "package.sh wrote no plugin.json into $out" >&2; exit 1; }
