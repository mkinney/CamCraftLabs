#!/bin/sh
# Builds the static page of the post checker into <out> (default: target/postcheck-web). Needs the
# Rust target wasm32-unknown-unknown (rustup target add wasm32-unknown-unknown); nothing else.
# Usage: crates/postcheck-web/build.sh [out-dir]   (run from anywhere)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out=${1:-$root/target/postcheck-web}
cd "$root"
# The rule links on the page name this commit (or the tag, when POSTCHECK_WEB_REF is set).
POSTCHECK_WEB_REF=${POSTCHECK_WEB_REF:-$(git rev-parse HEAD 2>/dev/null || true)}
export POSTCHECK_WEB_REF
cargo build -p postcheck-web --release --target wasm32-unknown-unknown --locked
rm -rf "$out"
mkdir -p "$out"
cp target/wasm32-unknown-unknown/release/postcheck_web.wasm "$out/postcheck_web.wasm"
cp "$here"/web/index.html "$here"/web/app.js "$here"/web/glue.js "$here"/web/files.js \
  "$here"/web/limits.js "$here"/web/style.css "$here"/web/example.nc "$out/"
echo "built $out"
