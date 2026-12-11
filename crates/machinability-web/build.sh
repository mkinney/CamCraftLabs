#!/bin/sh
# Builds the static page of machinability web into <out> (default: target/machinability-web).
# Needs the Rust target wasm32-unknown-unknown (rustup target add wasm32-unknown-unknown) and, for the
# SolidCraft design reader (CamCraftLabs#255), the wasm-bindgen program of the version that
# crates/machinability-sc/Cargo.toml pins:
#   cargo install wasm-bindgen-cli --version <that version> --locked
# WASM_BINDGEN names another wasm-bindgen program.
# Usage: crates/machinability-web/build.sh [out-dir]   (run from anywhere)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out=${1:-$root/target/machinability-web}
cd "$root"
cargo build -p machinability-web --release --target wasm32-unknown-unknown --locked
# The design reader: SolidCraft's engine, its own workspace (crates/machinability-sc/Cargo.toml).
sc_manifest=crates/machinability-sc/Cargo.toml
sc_target=$root/target/machinability-sc
cargo build --manifest-path "$sc_manifest" --release --target wasm32-unknown-unknown --locked --target-dir "$sc_target"
bindgen=${WASM_BINDGEN:-wasm-bindgen}
want=$(sed -n 's/^wasm-bindgen = "=\([0-9.]*\)"$/\1/p' "$sc_manifest")
have=$("$bindgen" --version 2>/dev/null | sed -n 's/^wasm-bindgen \([0-9.]*\).*/\1/p') || have=""
if [ -z "$want" ] || [ "$have" != "$want" ]; then
    echo "build.sh: the design reader needs wasm-bindgen ${want:-?} (found: ${have:-none});" >&2
    echo "  cargo install wasm-bindgen-cli --version $want --locked" >&2
    exit 1
fi
rm -rf "$out"
mkdir -p "$out"
cp target/wasm32-unknown-unknown/release/machinability_web.wasm "$out/machinability_web.wasm"
"$bindgen" --target web --no-typescript --out-dir "$out" --out-name machinability_sc \
    "$sc_target/wasm32-unknown-unknown/release/machinability_sc.wasm"
cp "$here"/web/index.html "$here"/web/app.js "$here"/web/directions.js "$here"/web/view.js "$here"/web/viewbar.js "$here"/web/camera.js "$here"/web/edges.js "$here"/web/findings.js "$here"/web/list.js "$here"/web/boxes.js "$here"/web/machines.js "$here"/web/envelope.js "$here"/web/glue.js "$here"/web/design.js "$here"/web/style.css "$here"/web/theme.js "$out/"
# The example part: a test part of the analysis (tools/step-reader/make_parts.py).
cp data/machinability/parts/undercut.step "$out/example.step"
# The demo part of CamCraftLabs#267: every kind of finding in one SolidCraft design, the page's
# second example button (the page makes it into STEP with the design reader, as a drop does).
cp tools/solidcraft-parts/designs/machinability_demo.sc "$out/machinability_demo.sc"
echo "built $out"
