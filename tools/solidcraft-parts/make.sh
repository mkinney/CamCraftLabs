#!/bin/sh
# Regenerates data/machinability/solidcraft/<name>.{step,brep.json} and designs/<name>.sc
# from the command scripts in this folder (CamCraftLabs#33). Our own script. The design zip
# stores SolidCraft's model cache, whose measured times and build ids change from run to run,
# so its bytes are not reproducible; the STEP is the gate.
# Needs SolidCraft headless (solidcraft-cli on PATH; SOLIDCRAFT=<command> overrides it)
# and the STEP reader, chosen like crates/machinability/src/reader.rs does:
# MACHINABILITY_READER="<python> <path>/step_to_json.py" for a host with OCP installed,
# or docker with tools/step-reader built (docker run --rm -i camcraftlabs-step-reader).
# Usage: make.sh [name ...]; with no names it makes every part in this folder.
set -eu
cd "$(dirname "$0")"
SC=${SOLIDCRAFT:-solidcraft-cli}
OUT=../../data/machinability/solidcraft
DESIGNS=designs
mkdir -p "$OUT" "$DESIGNS"
if [ "$#" -eq 0 ]; then
    set -- *.json
fi
for f in "$@"; do
    name=${f%.json}
    f=$name.json
    "$SC" run "$f" --out "$OUT/$name.step" --quiet
    "$SC" run "$f" --save "$DESIGNS/$name.sc" --quiet
    if [ -n "${MACHINABILITY_READER:-}" ]; then
        # shellcheck disable=SC2086
        $MACHINABILITY_READER - 0.1 < "$OUT/$name.step" > "$OUT/$name.brep.json"
    else
        docker run --rm -i camcraftlabs-step-reader - 0.1 \
            < "$OUT/$name.step" > "$OUT/$name.brep.json"
    fi
    echo "$name done"
done
