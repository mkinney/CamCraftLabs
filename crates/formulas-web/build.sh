#!/bin/sh
# Builds the static page of formulas web into <out> (default: target/formulas-web). Needs the Rust
# target wasm32-unknown-unknown (rustup target add wasm32-unknown-unknown); nothing else.
# Usage: crates/formulas-web/build.sh [out-dir]   (run from anywhere)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out=${1:-$root/target/formulas-web}
cd "$root"
cargo build -p formulas-web --release --target wasm32-unknown-unknown --locked
rm -rf "$out"
mkdir -p "$out"
cp target/wasm32-unknown-unknown/release/formulas_web.wasm "$out/formulas_web.wasm"
cp "$here"/web/index.html "$here"/web/app.js "$here"/web/glue.js "$here"/web/style.css "$out/"
echo "built $out"
