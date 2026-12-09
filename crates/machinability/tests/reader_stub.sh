#!/bin/sh
# Stands in for the STEP reader container in the machinability crate tests: prints the
# B-rep JSON that READER_BREP names. The reader program gets "- <deflection>" as arguments
# and the STEP text on stdin; both are ignored.
if [ -z "${READER_BREP:-}" ]; then
    echo "reader stub: READER_BREP not set" >&2
    exit 2
fi
cat -- "$READER_BREP"
