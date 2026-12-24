#!/bin/sh
# Builds the static page of nc-lint web into <out> (default: target/nclint-web). Needs the Rust
# target wasm32-unknown-unknown (rustup target add wasm32-unknown-unknown); nothing else.
# Usage: crates/nclint-web/build.sh [out-dir]   (run from anywhere)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out=${1:-$root/target/nclint-web}
cd "$root"
# The rule links on the page name this commit (or the tag, when NCLINT_WEB_REF is set).
NCLINT_WEB_REF=${NCLINT_WEB_REF:-$(git rev-parse HEAD 2>/dev/null || true)}
export NCLINT_WEB_REF
cargo build -p nclint-web --release --target wasm32-unknown-unknown --locked
rm -rf "$out"
mkdir -p "$out"
cp target/wasm32-unknown-unknown/release/nclint_web.wasm "$out/nclint_web.wasm"
cp "$here"/web/index.html "$here"/web/app.js "$here"/web/glue.js "$here"/web/files.js "$here"/web/taper.js "$here"/web/style.css "$here"/web/example.nc "$out/"
echo "built $out"
