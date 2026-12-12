#!/bin/sh
# Builds the static page of moldability web into <out> (default: target/moldability-web).
# Needs the Rust target wasm32-unknown-unknown (rustup target add wasm32-unknown-unknown).
# The 3D view, the finding cards, the theme, the style, the drop and the link code are the machinability
# page's files (crates/machinability-web/web), copied here at each build: there is one source of each.
# Usage: crates/moldability-web/build.sh [out-dir]   (run from anywhere)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
shared=$root/crates/machinability-web/web
out=${1:-$root/target/moldability-web}
cd "$root"
cargo build -p moldability-web --release --target wasm32-unknown-unknown --locked
rm -rf "$out"
mkdir -p "$out"
cp target/wasm32-unknown-unknown/release/moldability_web.wasm "$out/moldability_web.wasm"
cp "$here"/web/index.html "$here"/web/app.js "$here"/web/mold-files.js "$here"/web/mold-settings.js "$here"/web/mold.css "$out/"
for f in boxes camera clean dropzone edges file-name files findings fullscreen gestures glue link list palette theme view viewbar; do
  cp "$shared/$f.js" "$out/$f.js"
done
cp "$shared/style.css" "$out/style.css"
# The example parts of the two buttons: test parts of the checks (data/mold/expected.json).
cp data/mold/parts/undercut.step data/mold/parts/boss.step "$out/"
echo "built $out"
