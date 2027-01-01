#!/bin/sh
# Builds the static page of moldability web into <out> (default: target/moldability-web).
# Needs the Rust target wasm32-unknown-unknown (rustup target add wasm32-unknown-unknown).
# The 3D view, the finding cards, the theme, the style, the drop and the link code are the machinability
# page's files (crates/machinability-web/web), copied here at each build: there is one source of each.
# SolidCraft designs (CamCraftLabs#430) need the one design reader of the site, which the page takes from
# ../machinability/design-reader/ beside its own folder. The site has it there; to try designs with
# this page alone, build it into such a folder too:
#   sh crates/machinability-sc/build.sh target/labs/machinability/design-reader
#   sh crates/moldability-web/build.sh target/labs/moldability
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
cp "$here"/web/index.html "$here"/web/app.js "$here"/web/catalogs.js "$here"/web/design-file.js "$here"/web/mold-files.js "$here"/web/mold-settings.js "$here"/web/pour.js "$here"/web/presses.js "$here"/web/mold.css "$out/"
# The table of the injection presses, from data/mold (CamCraftLabs#1672).
python3 -I "$here/presses.py" page "$out/index.html"
for f in bidi boxes camera clean design-step dropzone edges file-name files findings fullscreen gestures glue i18n language link list page-text palette sketch-text theme view viewbar; do
  cp "$shared/$f.js" "$out/$f.js"
done
cp "$shared/style.css" "$out/style.css"
# The words of the page in each language (CamCraftLabs#1676): page-<language>.json.
python3 -I scripts/page-text/page_texts.py build moldability-web "$out"
# The example parts of the two buttons: test parts of the checks (data/mold/expected.json).
cp data/mold/parts/undercut.step data/mold/parts/boss.step "$out/"
echo "built $out"
