#!/bin/sh
# Builds the Make Parametric SolidCraft plugin's package folder (CamCraftLabs#742):
#   <out>/plugin.json            the manifest (made by the crate's make-parametric-plugin-manifest)
#   <out>/make-parametric.wasm   the WebAssembly component
#   <out>/icons/*.svg            the icon of the ribbon button and the menu rows
#   <out>/tests/*.json           the plugin's own test cases (left out of a release zip)
#   <out>/tests/*.sc             the designs the cases open, made from designs/*.json
# The folder is what `solidcraft-cli plugin check|test` take. Needs the Rust target
# wasm32-unknown-unknown and solidcraft-cli 0.67.0 or later on PATH (release/solidcraft-make-parametric/repo/ci/install-tools.sh);
# wasm-tools is used from PATH, or built at 1.243.0 when missing. The core module imports only
# SolidCraft's interfaces, so it needs no adapters (unlike the machinability plugin's).
# Usage: crates/make-parametric-plugin/package.sh <out folder>   (run from anywhere)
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
cargo build -p make-parametric-plugin --lib --release --target wasm32-unknown-unknown --locked
core="$root/target/wasm32-unknown-unknown/release/make_parametric_plugin.wasm"

rm -rf "$out"
mkdir -p "$out/tests" "$out/icons"
cp "$here"/icons/*.svg "$out/icons/"
wasm-tools component new "$core" -o "$out/make-parametric.wasm"
wasm-tools validate "$out/make-parametric.wasm"

cargo run -q -p make-parametric-plugin --bin make-parametric-plugin-manifest --locked > "$out/plugin.json"
cp "$here"/package-tests/*.json "$out/tests/"
# The designs the cases and the sequences open, made by SolidCraft headless from their scripts.
for script in "$here"/designs/*.json; do
  name=$(basename "$script" .json)
  solidcraft-cli run "$script" --save "$out/tests/$name.sc" --quiet
done
echo "built $out"
