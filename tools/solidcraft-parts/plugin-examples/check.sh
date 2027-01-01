#!/bin/sh
# Checks that each design (.sc) of release/solidcraft-machinability/repo/examples/ and its command
# script here are the same part as the STEP file beside the design (CamCraftLabs#1643): SolidCraft
# headless exports both, and crates/machinability-web/tests/plugin_example_designs.rs compares volume,
# box, faces and rating. Our own script. Needs cargo, and SolidCraft as make.sh does: solidcraft-cli on
# PATH, or SOLIDCRAFT="<command> [arguments]"; it runs with an empty HOME of its own.
# Usage: check.sh
set -eu
cd "$(dirname "$0")"
SC=${SOLIDCRAFT:-solidcraft-cli}
made=../../../release/solidcraft-machinability/repo/examples
own=$(mktemp -d)
trap 'rm -rf "$own"' EXIT
unset XDG_CONFIG_HOME XDG_DATA_HOME XDG_CACHE_HOME
mkdir "$own/home" "$own/parts"
for design in "$made"/*.sc; do
    name=$(basename "$design" .sc)
    # A copy, so that SolidCraft leaves nothing beside the design.
    cp "$design" "$own/$name.sc"
    # $SC is split on purpose: it may hold a command with arguments.
    HOME="$own/home" $SC run "$own/$name.sc" --out "$own/parts/$name.design.step" --quiet
    HOME="$own/home" $SC run "$name.json" --out "$own/parts/$name.script.step" --quiet
done
EXAMPLE_EXPORTS="$own/parts" cargo test --locked -p machinability-web --test plugin_example_designs \
    -- --include-ignored --nocapture
