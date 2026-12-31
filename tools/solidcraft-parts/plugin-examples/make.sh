#!/bin/sh
# Makes the examples of the Machinability repository (CamCraftLabs#1643) from the command scripts in
# this folder: release/solidcraft-machinability/repo/examples/<name>.{sc,step}. Our own script.
# Needs SolidCraft headless (solidcraft-cli on PATH; SOLIDCRAFT=<command> overrides it).
# After a run, take the parts it made off AWAITING_OUTPUT in
# crates/machinability-web/tests/plugin_examples.rs. When all files and pictures of page.md are there,
# copy page.md to examples/README.md.
# Usage: make.sh [name ...]; with no names it makes every part in this folder.
set -eu
cd "$(dirname "$0")"
SC=${SOLIDCRAFT:-solidcraft-cli}
OUT=../../../release/solidcraft-machinability/repo/examples
mkdir -p "$OUT"
if [ "$#" -eq 0 ]; then
    set -- *.json
fi
for f in "$@"; do
    name=${f%.json}
    "$SC" run "$name.json" --out "$OUT/$name.step" --quiet
    "$SC" run "$name.json" --save "$OUT/$name.sc" --quiet
    echo "$name done"
done
