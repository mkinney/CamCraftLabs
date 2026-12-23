#!/bin/sh
# Regenerates data/mold/examples/<name>.step, the design tools/mold-examples/designs/<name>.sc
# and the reader output data/mold/examples/<name>.brep.json from the example part command scripts
# in this folder (CamCraftLabs#970). Our own script, the same as tools/mold-parts/make.sh. The
# design zip stores SolidCraft's model cache, whose measured times and build ids change from run
# to run, so its bytes are not reproducible; the STEP is the gate.
# Needs SolidCraft headless (solidcraft-cli on PATH; SOLIDCRAFT=<command> overrides it) and the
# STEP reader, chosen like crates/machinability/src/reader.rs does:
# MACHINABILITY_READER="<python> <path>/step_to_json.py" for a host with OCP installed,
# or docker with tools/step-reader built (docker run --rm -i camcraftlabs-step-reader).
# The reader output (.brep.json) is what the mold check and the pictures read; until it is made
# the parts carry their STEP and design only (see docs/mold-examples.md).
# Usage: make.sh [name ...]; with no names it makes every part in this folder.
set -eu
cd "$(dirname "$0")"
SC=${SOLIDCRAFT:-solidcraft-cli}
OUT=../../data/mold/examples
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
    elif command -v docker >/dev/null 2>&1 && docker info >/dev/null 2>&1; then
        docker run --rm -i camcraftlabs-step-reader - 0.1 \
            < "$OUT/$name.step" > "$OUT/$name.brep.json"
    else
        echo "$name: no STEP reader (set MACHINABILITY_READER or start docker); wrote STEP and design only" >&2
    fi
    echo "$name done"
done
