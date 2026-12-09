#!/bin/sh
# Stands in for solidcraft-cli in the machinability crate tests (CamCraftLabs#33).
# MACHINABILITY_SOLIDCRAFT names it as "sh <this file> <stored STEP>", so run_solidcraft
# calls it as: <this file> <stored STEP> run <input> --out <output>. It pins the argument
# contract, logs the call to the file STUB_LOG names, then:
#   STUB_EMPTY=1  exits 0 without writing (the "SolidCraft wrote no STEP file" lane)
#   STUB_FAIL=n   fails with status n (default 1), echoing the input path as SolidCraft does
#   otherwise     copies the stored STEP to the --out path
set -eu
if [ "$2" != "run" ] || [ "$4" != "--out" ]; then
    echo "stub: expected <stored> run <input> --out <path>, got: $*" >&2
    exit 2
fi
if [ -z "${STUB_LOG:-}" ]; then
    echo "stub: STUB_LOG not set" >&2
    exit 2
fi
printf 'run|%s|--out|%s\n' "$3" "$5" >> "$STUB_LOG"
if [ -n "${STUB_EMPTY:-}" ]; then
    exit 0
fi
if [ -n "${STUB_FAIL:-}" ]; then
    echo "error: cannot open $3 (os error 2)" >&2
    exit "$STUB_FAIL"
fi
cp -- "$1" "$5"
