#!/bin/sh
# Builds the static page of machinability web into <out> (default: target/machinability-web).
# Needs the Rust target wasm32-unknown-unknown (rustup target add wasm32-unknown-unknown).
# The SolidCraft design reader (CamCraftLabs#430) goes into <out>/design-reader; crates/machinability-sc/
# build.sh says what its first build needs.
# Usage: crates/machinability-web/build.sh [out-dir]   (run from anywhere)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out=${1:-$root/target/machinability-web}
cd "$root"
cargo build -p machinability-web --release --target wasm32-unknown-unknown --locked
rm -rf "$out"
mkdir -p "$out"
cp target/wasm32-unknown-unknown/release/machinability_web.wasm "$out/machinability_web.wasm"
cp "$here"/web/index.html "$here"/web/app.js "$here"/web/bidi.js "$here"/web/directions.js "$here"/web/view.js "$here"/web/viewbar.js "$here"/web/gestures.js "$here"/web/fullscreen.js "$here"/web/camera.js "$here"/web/edges.js "$here"/web/palette.js "$here"/web/findings.js "$here"/web/fixcard.js "$here"/web/fixkept.js "$here"/web/fixtext.js "$here"/web/list.js "$here"/web/scoretable.js "$here"/web/boxes.js "$here"/web/clean.js "$here"/web/holdways.js "$here"/web/machines.js "$here"/web/materials.js "$here"/web/envelope.js "$here"/web/file-name.js "$here"/web/glue.js "$here"/web/i18n.js "$here"/web/language.js "$here"/web/catalogs.js "$here"/web/page-text.js "$here"/web/sketch-text.js "$here"/web/files.js "$here"/web/link.js "$here"/web/design-file.js "$here"/web/design-step.js "$here"/web/intent.js "$here"/web/options.js "$here"/web/otherways.js "$here"/web/rotate.js "$here"/web/rotate-worker.js "$here"/web/dropzone.js "$here"/web/style.css "$here"/web/theme.js "$out/"
# The words of the page in each language (CamCraftLabs#1676): page-<language>.json.
python3 -I scripts/page-text/page_texts.py build machinability-web "$out"
sh crates/machinability-sc/build.sh "$out/design-reader"
# The example part: a test part of the analysis (tools/step-reader/make_parts.py).
cp data/machinability/parts/undercut.step "$out/example.step"
# The demo part of CamCraftLabs#267: every kind of finding in one part, the page's second example
# button. Its STEP, so that the button does not fetch the design reader; the design is
# tools/solidcraft-parts/designs/machinability_demo.sc.
cp data/machinability/parts/machinability_demo.step "$out/machinability_demo.step"
echo "built $out"
