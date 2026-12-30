#!/bin/sh
# Builds the machinability SolidCraft plugin's package folder (CamCraftLabs#220):
#   <out>/plugin.json        the manifest (made by the crate's machinability-plugin-manifest)
#   <out>/machinability.wasm the WebAssembly component
#   <out>/tests/*.json       the plugin's own test cases (left out of the release zip)
#   <out>/icons/*.svg         the icon of the ribbon buttons (CamCraftLabs#1505)
# The folder is what `solidcraft-cli plugin check|test` take; `ci/plugin_ci.py zip` makes the release zip.
# Needs the Rust target wasm32-unknown-unknown and python3; wasm-tools is used from PATH, or
# built at 1.243.0 when missing.
# Usage: crates/machinability-plugin/package.sh <out folder>   (run from anywhere)
# Original script.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out=${1:?usage: package.sh <out folder>}

cd "$root"
# The release workflow of CamCraftLabs#222 runs this with Rust only; without wasm-tools on PATH,
# the pinned version is built once into target/wasm-tools.
if ! command -v wasm-tools >/dev/null 2>&1; then
  cargo install --locked --quiet wasm-tools@1.243.0 --root "$root/target/wasm-tools"
  PATH="$root/target/wasm-tools/bin:$PATH"
fi
# The checks are collected by build.rs with their full path: keep the path of this machine out of
# the module (CamCraftLabs#695).
RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$root=." \
  cargo build -p machinability-plugin --lib --release --target wasm32-unknown-unknown --locked
core="$root/target/wasm32-unknown-unknown/release/machinability_plugin.wasm"

rm -rf "$out"
mkdir -p "$out/tests" "$out/icons"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The wasm-bindgen imports of the STEP reader's dependencies become adapters that only trap
# (stub_adapters.py says why); every other import must be SolidCraft's.
python3 -I "$here/stub_adapters.py" "$core" "$work" > "$work/adapters.txt"
set --
while IFS='=' read -r name wat; do
  wasm-tools parse "$wat" -o "$work/$name.wasm"
  set -- "$@" --adapt "$name=$work/$name.wasm"
done < "$work/adapters.txt"
wasm-tools component new "$core" "$@" -o "$out/machinability.wasm"
wasm-tools validate "$out/machinability.wasm"

cargo run -q -p machinability-plugin --bin machinability-plugin-manifest --locked > "$out/plugin.json"
cp "$here"/package-tests/*.json "$out/tests/"
cp "$here"/icons/*.svg "$out/icons/"
# The designs the cases open, saved by SolidCraft (tools/solidcraft-parts): the clean test part,
# the two parts with sharp inside corners for the Apply fix cases (CamCraftLabs#264), and the
# deep hole and the slot with sketched radii for the hole and radius fixes (CamCraftLabs#312), and
# the hole of no common drill size (CamCraftLabs#1446).
for part in clean sharp_corner slot_plate deep_hole deep_slot odd_hole; do
  cp "$root/tools/solidcraft-parts/designs/$part.sc" "$out/tests/$part.sc"
done
# The demo part of CamCraftLabs#267, which the fix-*-demo cases open, is made here from its
# script by SolidCraft headless, so that the release workflow (build-package.sh, then
# `plugin test --require-cases`) has it too; its contract puts solidcraft-cli on PATH.
demo=machinability_demo
if command -v solidcraft-cli >/dev/null 2>&1; then
  sh "$root/tools/solidcraft-cli/require.sh"
  solidcraft-cli run "$root/tools/solidcraft-parts/$demo.json" --save "$out/tests/part-$demo.sc" >/dev/null
  # The parts in a component that lies on its side and is moved, for the fix-moved-* cases
  # (CamCraftLabs#1446).
  for part in sharp_corner deep_hole deep_slot odd_hole; do
    solidcraft-cli run "$here/designs/on-its-side.json" \
      --in "$out/tests/$part.sc" --save "$out/tests/moved-$part.sc" --quiet
  done
else
  echo "solidcraft-cli not on PATH: tests/part-$demo.sc and tests/moved-*.sc not made, so the fix-*-demo and fix-moved-* cases cannot run" >&2
fi
echo "built $out"
