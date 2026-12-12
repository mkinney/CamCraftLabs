#!/bin/sh
# Builds the shared SolidCraft design reader of the web pages (CamCraftLabs#255, CamCraftLabs#430) into
# <out> (default: target/design-reader/pkg): the scripts of web/, wasm-bindgen's glue and SolidCraft's
# engine as gzip parts. The engine takes many minutes to build, so it is kept in
# target/design-reader/engine and built again only when its sources change (pack.mjs stamp); CI keeps
# that folder in a cache (.github/actions/design-reader).
# Needs Node 20 or later. To build the engine: the Rust target wasm32-unknown-unknown and the
# wasm-bindgen program of the version that Cargo.toml pins:
#   cargo install wasm-bindgen-cli --version <that version> --locked
# WASM_BINDGEN names another wasm-bindgen program.
# Usage: crates/machinability-sc/build.sh [out-dir]   (run from anywhere)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
keep=$root/target/design-reader
out=${1:-$keep/pkg}

stamp=$(node "$here/pack.mjs" stamp)
if [ "$(cat "$keep/stamp" 2>/dev/null || true)" != "$stamp" ]; then
  # The version first: the engine's build is long.
  bindgen=${WASM_BINDGEN:-wasm-bindgen}
  want=$(sed -n 's/^wasm-bindgen = "=\([0-9.]*\)"$/\1/p' "$here/Cargo.toml")
  have=$("$bindgen" --version 2>/dev/null | sed -n 's/^wasm-bindgen \([0-9.]*\).*/\1/p') || have=""
  if [ -z "$want" ] || [ "$have" != "$want" ]; then
    echo "build.sh: the design reader needs wasm-bindgen ${want:-?} (found: ${have:-none});" >&2
    echo "  cargo install wasm-bindgen-cli --version $want --locked" >&2
    exit 1
  fi
  rm -rf "$keep/engine" "$keep/stamp"
  # The module is published: no path of the build machine in it (pack.mjs checks).
  cargo_home=${CARGO_HOME:-$HOME/.cargo}
  rustup_home=${RUSTUP_HOME:-$HOME/.rustup}
  RUSTFLAGS="--remap-path-prefix=$root=. --remap-path-prefix=$cargo_home=/cargo --remap-path-prefix=$rustup_home=/rustup" \
    cargo rustc --manifest-path "$here/Cargo.toml" --lib --release --target wasm32-unknown-unknown --locked \
    --target-dir "$root/target/machinability-sc" -- -D warnings
  bound=$root/target/machinability-sc/bindgen
  rm -rf "$bound"
  "$bindgen" --target web --no-typescript --omit-default-module-path --out-dir "$bound" --out-name machinability_sc \
    "$root/target/machinability-sc/wasm32-unknown-unknown/release/machinability_sc.wasm"
  node "$here/pack.mjs" pack "$bound/machinability_sc_bg.wasm" "$keep/engine" "$root" "$HOME"
  cp "$bound/machinability_sc.js" "$keep/engine/"
  echo "$stamp" > "$keep/stamp"
fi

rm -rf "$out"
mkdir -p "$out"
cp "$keep"/engine/* "$here"/web/design.js "$here"/web/design-worker.js "$here"/web/engine.js "$here"/web/join.js "$out/"
echo "built $out"
