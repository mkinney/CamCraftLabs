#!/bin/sh
# Stands in for the STEP reader container in tests: prints the B-rep JSON of one test part.
# The reader program gets "- <deflection>" as arguments and the STEP text on stdin; both are ignored.
cat "$(dirname "$0")/../../../data/machinability/parts/thin_wall.brep.json"
