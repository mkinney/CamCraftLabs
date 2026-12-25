#!/bin/sh
# Writes the Make it page of each example part (CamCraftLabs#1295) as HTML into a folder, in the
# material that suits its use: the pages that CI prints on one side and that a review reads.
# Our own script. Usage: pages.sh <out folder>   (run from the repository root)
set -eu
out=${1:?usage: pages.sh <out folder>}
mkdir -p "$out"
page() {
    name=$1
    shift
    cargo run --quiet --locked -p machinability -- make "data/machinability/make-it/$name.brep.json" \
        --format html "$@" > "$out/$name.html"
}
page bracket
page spacer_block --load yes
page soft_jaw
page knob --slide yes
page cover --load yes --wet yes
