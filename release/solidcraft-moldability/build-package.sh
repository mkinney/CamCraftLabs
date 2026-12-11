#!/bin/sh
# Builds the Moldability SolidCraft plugin's package folder (plugin.json, the
# Wasm component and its tests/ cases with their designs) into the given
# folder. The release workflow of the public plugin repository runs this at the
# CamCraftLabs commit named in its source.toml (CamCraftLabs#371).
# Original script.
#
# The contract with the plugin crate: crates/moldability-plugin/package.sh
# <out folder> builds the component and writes the package folder. plugin.json
# must have
#   "id": "moldability",
#   "updates": {"github": "mkinney/solidcraft-moldability"},
#   "min_host_version": "0.49.0" or later,
# and a tests/ case for every entry (the workflow runs
# `solidcraft-cli plugin test --require-cases` on the zip's files plus tests/).
# package.sh may use cargo with the target wasm32-unknown-unknown, python3, and
# the programs that the plugin repository's ci/install-tools.sh puts on PATH:
# solidcraft-cli and wasm-tools.
set -eu

root=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:?usage: build-package.sh <out folder>}
crate="$root/crates/moldability-plugin"

if [ ! -f "$crate/package.sh" ]; then
  echo "no plugin to package: crates/moldability-plugin/package.sh does not exist (CamCraftLabs#371)" >&2
  exit 1
fi
sh "$crate/package.sh" "$out"
test -f "$out/plugin.json" || { echo "package.sh wrote no plugin.json into $out" >&2; exit 1; }
