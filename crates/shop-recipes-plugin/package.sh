#!/bin/sh
# Builds the Shop Recipes SolidCraft plugin's package folder (CamCraftLabs#1297):
#   <out>/plugin.json         the manifest (made by the crate's shop-recipes-plugin-manifest)
#   <out>/shop-recipes.wasm   the WebAssembly component
#   <out>/icons/*.svg         the icon of the ribbon buttons
#   <out>/tests/*.json        the plugin's own test cases (left out of a release zip)
#   <out>/tests/*.sc          the designs the cases open, made from designs/*.json
# The folder is what `solidcraft-cli plugin check|test` take. Needs the Rust target
# wasm32-unknown-unknown and solidcraft-cli 0.67.0 or later on PATH; wasm-tools is used from PATH,
# or built at 1.243.0 when missing. The core module imports only SolidCraft's interfaces, so it
# needs no adapters.
# Usage: crates/shop-recipes-plugin/package.sh <out folder>   (run from anywhere)
# Original script.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out=${1:?usage: package.sh <out folder>}

if ! command -v solidcraft-cli >/dev/null 2>&1; then
  echo "solidcraft-cli is not on PATH: it makes the test designs (designs/*.json)" >&2
  exit 1
fi
cd "$root"
if ! command -v wasm-tools >/dev/null 2>&1; then
  cargo install --locked --quiet wasm-tools@1.243.0 --root "$root/target/wasm-tools"
  PATH="$root/target/wasm-tools/bin:$PATH"
fi
cargo build -p shop-recipes-plugin --lib --release --target wasm32-unknown-unknown --locked
core="$root/target/wasm32-unknown-unknown/release/shop_recipes_plugin.wasm"

rm -rf "$out"
mkdir -p "$out/tests" "$out/icons"
cp "$here"/icons/*.svg "$out/icons/"
wasm-tools component new "$core" -o "$out/shop-recipes.wasm"
wasm-tools validate "$out/shop-recipes.wasm"

cargo run -q -p shop-recipes-plugin --bin shop-recipes-plugin-manifest --locked > "$out/plugin.json"
cp "$here"/package-tests/*.json "$out/tests/"
# The designs the cases and the sequences open, made by SolidCraft headless from their scripts.
for script in "$here"/designs/*.json; do
  name=$(basename "$script" .json)
  solidcraft-cli run "$script" --save "$out/tests/$name.sc" --quiet
done
echo "built $out"
