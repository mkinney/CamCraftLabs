#!/bin/sh
# Makes the examples of the Machinability repository (CamCraftLabs#1643) from the command scripts in
# this folder: release/solidcraft-machinability/repo/examples/<name>.{sc,step}. Our own script.
# Needs SolidCraft headless: solidcraft-cli on PATH, or SOLIDCRAFT="<command> [arguments]".
# SolidCraft runs with an empty HOME of its own, so your settings and plugins are neither read nor
# changed.
# The page examples/README.md links every file there and nothing else (example_files.py). A new part
# comes with its lines and pictures on that page, and goes off AWAITING_OUTPUT in
# crates/machinability-web/tests/plugin_examples.rs.
# Usage: make.sh name ...
set -eu
cd "$(dirname "$0")"
SC=${SOLIDCRAFT:-solidcraft-cli}
OUT=../../../release/solidcraft-machinability/repo/examples
mkdir -p "$OUT"
own=$(mktemp -d)
trap 'rm -rf "$own"' EXIT
unset XDG_CONFIG_HOME XDG_DATA_HOME XDG_CACHE_HOME
if [ "$#" -eq 0 ]; then
    echo "usage: make.sh name ... (a script of this folder, without .json)" >&2
    exit 2
fi
for f in "$@"; do
    name=${f%.json}
    # $SC is split on purpose: it may hold a command with arguments.
    HOME="$own" $SC run "$name.json" --out "$own/$name.step" --quiet
    HOME="$own" $SC run "$name.json" --save "$own/$name.sc" --quiet
    # Moved at the end: SolidCraft leaves a .bak beside a design that it saves over.
    mv "$own/$name.step" "$own/$name.sc" "$OUT/"
    echo "$name done"
done
