#!/bin/sh
# Builds the Moldability SolidCraft plugin's package folder (CamCraftLabs#371):
#   <out>/plugin.json        the manifest (made by the crate's moldability-plugin-manifest)
#   <out>/moldability.wasm   the WebAssembly component
#   <out>/tests/*.json       the plugin's own test cases (left out of the release zip)
#   <out>/icons/*.svg         the icon of the ribbon buttons (CamCraftLabs#1505)
#   <out>/tests/*.sc         the designs the cases open, made from the mold test-part scripts
# The folder is what `solidcraft-cli plugin check|test` take; `plugin-release package` makes the
# release zip. Needs the Rust target wasm32-unknown-unknown, python3 and the solidcraft-cli of
# tools/solidcraft-cli/pin.env (the
# release workflow's ci/install-tools.sh puts it on PATH); wasm-tools is used from PATH, or built
# at 1.243.0 when missing. The machinability plugin's package.sh does the same for its plugin.
# Usage: crates/moldability-plugin/package.sh <out folder>   (run from anywhere)
# Original script.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out=${1:?usage: package.sh <out folder>}

# The cases open designs that SolidCraft makes here from the mold test-part scripts, so a
# package without them would fail its own test.
sh "$root/tools/solidcraft-cli/require.sh"
cd "$root"
if ! command -v wasm-tools >/dev/null 2>&1; then
  cargo install --locked --quiet wasm-tools@1.243.0 --root "$root/target/wasm-tools"
  PATH="$root/target/wasm-tools/bin:$PATH"
fi
# The checks are collected by build.rs with their full path: keep the path of this machine out of
# the module (CamCraftLabs#695). SolidCraft takes a command's component up to 16 MiB: the names of
# the functions, 1.4 MiB that only a debugger reads, are left out.
RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$root=." \
  cargo build -p moldability-plugin --lib --release --target wasm32-unknown-unknown --locked \
  --config 'profile.release.strip="symbols"'
core="$root/target/wasm32-unknown-unknown/release/moldability_plugin.wasm"

rm -rf "$out"
mkdir -p "$out/tests" "$out/icons"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The STEP reader's wasm-bindgen imports become adapters that only trap; the machinability
# plugin's stub_adapters.py says why. Every other import must be SolidCraft's.
python3 -I "$root/crates/machinability-plugin/stub_adapters.py" "$core" "$work" > "$work/adapters.txt"
set --
while IFS='=' read -r name wat; do
  wasm-tools parse "$wat" -o "$work/$name.wasm"
  set -- "$@" --adapt "$name=$work/$name.wasm"
done < "$work/adapters.txt"
wasm-tools component new "$core" "$@" -o "$work/moldability.wasm"
# SolidCraft takes a component of at most 16 MiB. The function names are about 1.5 MB of it and serve
# only the trace of a crash (CamCraftLabs#1406).
wasm-tools strip --all "$work/moldability.wasm" -o "$out/moldability.wasm"
ls -l "$out/moldability.wasm"
wasm-tools validate "$out/moldability.wasm"
echo "moldability.wasm: $(wc -c < "$out/moldability.wasm") bytes, at most 16777216"

cargo run -q -p moldability-plugin --bin moldability-plugin-manifest --locked > "$out/plugin.json"
cp "$here"/package-tests/*.json "$out/tests/"
cp "$here"/icons/*.svg "$out/icons/"
# The designs the cases open: the mold test parts of data/mold/expected.json, made by SolidCraft
# headless from their command scripts (the same scripts as data/mold/solidcraft/).
for part in clean draft undercut boss; do
  solidcraft-cli run "$root/tools/mold-parts/$part.json" --save "$out/tests/$part.sc" --quiet
done
# For check-part (CamCraftLabs#1321): the fluted cup, whose mesh is coarse, and the bottle with
# freeform sides, in its place and in a component that is not moved, moved and turned; then half a
# pipe, with no freeform side, in a component that is not moved, turned over, and placed twice with
# the second or the first placement turned over.
solidcraft-cli run "$root/tools/mold-parts/cup966.json" --save "$out/tests/cup966.sc" --quiet
bottle="$root/data/mold/examples/bottle-shape.step"
solidcraft-cli run "$bottle" --save "$out/tests/bottle.sc" --quiet
for design in bottle-in-component bottle-moved bottle-turned; do
  solidcraft-cli run "$root/data/mold/check-part/scripts/$design.json" --in "$bottle" \
    --save "$out/tests/$design.sc" --quiet
done
for design in half-pipe-in-component half-pipe-turned half-pipe-copy-turned half-pipe-first-turned; do
  solidcraft-cli run "$root/data/mold/check-part/scripts/$design.json" --save "$out/tests/$design.sc" --quiet
done
# For check, the fixes and Make mold (CamCraftLabs#1382): two of the parts above in a component that
# is turned and moved, one in a component turned on its side, and one with a copy above it.
for part in draft boss; do
  solidcraft-cli run "$root/data/mold/check-part/scripts/in-moved-component.json" \
    --in "$out/tests/$part.sc" --save "$out/tests/$part-moved.sc" --quiet
done
solidcraft-cli run "$root/data/mold/check-part/scripts/on-its-side.json" \
  --in "$out/tests/draft.sc" --save "$out/tests/draft-on-its-side.sc" --quiet
solidcraft-cli run "$root/data/mold/check-part/scripts/copy-above.json" \
  --in "$out/tests/draft.sc" --save "$out/tests/draft-copy-above.sc" --quiet
# A hinge picked on a copy of the part, and on the part itself (CamCraftLabs#1446).
solidcraft-cli run "$root/data/mold/check-part/scripts/copy-beside.json" \
  --in "$out/tests/clean.sc" --save "$out/tests/clean-copy-beside.sc" --quiet
# For check-mold (CamCraftLabs#961): a made-up silicone mold, with its master, a tray as its shell and
# the part beside it.
solidcraft-cli run "$root/tools/mold-parts/silicone-mold.json" --save "$out/tests/silicone-mold.sc" --quiet
solidcraft-cli run "$root/tools/mold-parts/built-mold.json" --save "$out/tests/built-mold.sc" --quiet
solidcraft-cli run "$root/tools/mold-parts/built-mold-bad-insert.json" \
  --save "$out/tests/built-mold-bad-insert.sc" --quiet
echo "built $out"
