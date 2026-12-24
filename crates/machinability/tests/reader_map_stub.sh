#!/bin/sh
# Stands in for the STEP reader in the "Apply fix" tests (CamCraftLabs#264): the fix reads two
# parts (before and after), so this prints the B-rep JSON of whichever STEP comes in on stdin.
# READER_MAP holds "<step>=<brep.json>" pairs, one on each line; an unknown STEP is an error.
set -eu
IFS='
'
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
cat > "$tmp"
for pair in ${READER_MAP:?READER_MAP not set}; do
    step=${pair%%=*}
    brep=${pair#*=}
    if cmp -s "$tmp" "$step"; then
        cat -- "$brep"
        exit 0
    fi
done
echo "reader stub: no B-rep for this STEP" >&2
exit 2
