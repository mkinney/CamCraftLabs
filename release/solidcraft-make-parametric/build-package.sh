#!/bin/sh
# Builds the Make Parametric SolidCraft plugin's package folder (plugin.json,
# the Wasm component and its tests/ cases with their designs) into the given
# folder. The release workflow of the public plugin repository runs this at the
# CamCraftLabs commit named in its source.toml (CamCraftLabs#742).
# Original script.
#
# The contract with the plugin crate: crates/make-parametric-plugin/package.sh
# <out folder> builds the component and writes the package folder. plugin.json
# must have
#   "id": "make-parametric",
#   "updates": {"github": "<the release repository>"},
#   "min_host_version": "0.67.0" or later,
# and a tests/ case for every entry (the workflow runs
# `solidcraft-cli plugin test --require-cases` on the zip's files plus tests/).
# The release repository is not chosen yet (the owner decides), so plugin.json
# has no `updates` yet: manifest.rs must name the repository before the first
# release.
# package.sh may use cargo with the target wasm32-unknown-unknown and the
# programs that the plugin repository's ci/install-tools.sh puts on PATH:
# solidcraft-cli and wasm-tools.
set -eu

root=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:?usage: build-package.sh <out folder>}
crate="$root/crates/make-parametric-plugin"

if [ ! -f "$crate/package.sh" ]; then
  echo "no plugin to package: crates/make-parametric-plugin/package.sh does not exist (CamCraftLabs#742)" >&2
  exit 1
fi
sh "$crate/package.sh" "$out"
test -f "$out/plugin.json" || { echo "package.sh wrote no plugin.json into $out" >&2; exit 1; }
