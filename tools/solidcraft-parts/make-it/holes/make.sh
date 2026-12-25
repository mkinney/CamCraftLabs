#!/bin/sh
# Makes data/machinability/make-it/holes/<name>.{step,brep.json} from the command scripts in this
# folder: test parts for the depth of a hole on the Make it page (CamCraftLabs#1295), no examples.
# Our own script; it needs what ../make.sh needs. Usage: make.sh [name ...]
set -eu
cd "$(dirname "$0")"
SC=${SOLIDCRAFT:-solidcraft-cli}
OUT=../../../../data/machinability/make-it/holes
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
