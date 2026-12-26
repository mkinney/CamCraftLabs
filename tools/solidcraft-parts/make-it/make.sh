#!/bin/sh
# Makes data/machinability/make-it/<name>.{step,brep.json} from the command scripts in this folder
# (CamCraftLabs#1295). Our own script. Needs SolidCraft headless (solidcraft-cli on PATH;
# SOLIDCRAFT=<command> overrides it); the B-rep facts come from our own STEP reader, the one of the
# web page and the plugin (crates/machinability-web/examples/step_facts.rs), so no container runs.
# Usage: make.sh [name ...]; with no names it makes every part in this folder.
set -eu
cd "$(dirname "$0")"
SC=${SOLIDCRAFT:-solidcraft-cli}
OUT=../../../data/machinability/make-it
mkdir -p "$OUT"
if [ "$#" -eq 0 ]; then
    set -- *.json
fi
for f in "$@"; do
    name=${f%.json}
    "$SC" run "$name.json" --out "$OUT/$name.step" --quiet
    cargo run --quiet -p machinability-web --example step_facts < "$OUT/$name.step" \
        > "$OUT/$name.brep.json"
    echo "$name done"
done
