#!/bin/sh
# Builds the Shop Recipes SolidCraft plugin's package folder (plugin.json,
# the Wasm component, its icon and its tests/ cases with their designs) into the given
# folder. The release workflow of the public plugin repository runs this at the
# CamCraftLabs commit named in its source.toml (CamCraftLabs#1297).
# Original script.
#
# The contract with the plugin crate: crates/shop-recipes-plugin/package.sh
# <out folder> builds the component and writes the package folder. plugin.json
# must have
#   "id": "shop-recipes",
#   "updates": {"github": "mkinney/solidcraft-shop-recipes"},
#   "min_host_version": "0.67.0" or later,
# and a tests/ case for every entry (the workflow runs
# `solidcraft-cli plugin test --require-cases` on the zip's files plus tests/).
# package.sh may use cargo with the target wasm32-unknown-unknown and the
# programs that the plugin repository's ci/install-tools.sh puts on PATH:
# solidcraft-cli and wasm-tools.
set -eu

root=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:?usage: build-package.sh <out folder>}
crate="$root/crates/shop-recipes-plugin"

if [ ! -f "$crate/package.sh" ]; then
  echo "no plugin to package: crates/shop-recipes-plugin/package.sh does not exist (CamCraftLabs#1297)" >&2
  exit 1
fi
sh "$crate/package.sh" "$out"
test -f "$out/plugin.json" || { echo "package.sh wrote no plugin.json into $out" >&2; exit 1; }
