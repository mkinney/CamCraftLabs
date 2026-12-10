#!/bin/sh
# Stands in for solidcraft-cli in the "Apply fix" tests (CamCraftLabs#264).
# MACHINABILITY_SOLIDCRAFT names it as "sh <this file> <stored STEP>", so the fix calls it as:
# <this file> <stored STEP> run <script> --in <base> [--save <design>] --out <output>.
# It pins that contract, copies the fix script to the file STUB_SCRIPT names (and the --out
# path to STUB_SCRIPT.out), copies the stored STEP to --out, and writes a stand-in design to
# --save.
set -eu
stored=$1
shift
if [ "$1" != "run" ] || [ "$3" != "--in" ]; then
    echo "stub: expected <stored> run <script> --in <base> ..., got: $*" >&2
    exit 2
fi
script=$2
base=$4
shift 4
save=""
out=""
while [ "$#" -gt 0 ]; do
    case "$1" in
        --save) save=$2; shift 2 ;;
        --out) out=$2; shift 2 ;;
        *) echo "stub: unknown argument $1" >&2; exit 2 ;;
    esac
done
if [ -z "$out" ] || [ ! -f "$base" ]; then
    echo "stub: no --out, or the base $base is missing" >&2
    exit 2
fi
cp -- "$script" "${STUB_SCRIPT:?STUB_SCRIPT not set}"
# The output path, for the test to check its name and that its folder is gone afterwards.
printf '%s\n' "$out" > "$STUB_SCRIPT.out"
cp -- "$stored" "$out"
if [ -n "$save" ]; then
    printf 'stand-in design\n' > "$save"
fi
