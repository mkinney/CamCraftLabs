#!/bin/sh
# Regenerates data/machinability/fixed/<name>.{step,brep.json}: the test parts after "Apply fix"
# (CamCraftLabs#264), made by `machinability fix` on the SolidCraft designs in designs/ with the
# default radius (1.3 x the 1 mm smallest tool radius). Our own script. The stored files let
# every CI check the fixed parts without SolidCraft (crates/machinability/tests/fix.rs).
# Needs SolidCraft headless and the STEP reader, as make.sh does.
# Usage: make_fixed.sh [name ...]; with no names it makes sharp_corner and slot_plate.
set -eu
cd "$(dirname "$0")"
OUT=../../data/machinability/fixed
mkdir -p "$OUT"
if [ "$#" -eq 0 ]; then
    set -- sharp_corner slot_plate
fi
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
for name in "$@"; do
    cargo run -q --manifest-path ../../Cargo.toml -p machinability -- fix "designs/$name.sc" \
        --rule MACH-SHARP-CORNER --out "$OUT/$name.step" --save "$tmp/$name.sc" > /dev/null
    if [ -n "${MACHINABILITY_READER:-}" ]; then
        # shellcheck disable=SC2086
        $MACHINABILITY_READER - 0.1 < "$OUT/$name.step" > "$OUT/$name.brep.json"
    else
        docker run --rm -i camcraftlabs-step-reader - 0.1 \
            < "$OUT/$name.step" > "$OUT/$name.brep.json"
    fi
    echo "$name done"
done
