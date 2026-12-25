#!/bin/sh
# The nc-sim lane end to end (CamCraftLabs#46): simulates the Tormach 770MX programs of a
# NeoTech/Camcraft checkout, runs the same programs and the seeded-fault copies through
# LinuxCNC `rs274` (an external program, in a throwaway container), and compares.
#
# usage: lane/nc-sim.sh <camcraft-checkout> <fresh-out-dir> [<ssh-host>|-]
#
# Environment: NC_SIM (default target/release/nc-sim), LABEL (text for the report).
# Writes <fresh-out-dir>/report.md; exits 1 when the lane fails, and 3 when
# nothing failed but a program was not simulated to its end (see `nc-sim --help`).
set -eu

if [ $# -lt 2 ] || [ $# -gt 3 ]; then
  echo "usage: $0 <camcraft-checkout> <fresh-out-dir> [<ssh-host>|-]" >&2
  exit 2
fi
mkdir -p "$2"
src=$(cd "$1" && pwd)
out=$(cd "$2" && pwd)
host=${3:--}
here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
sim=${NC_SIM:-$root/target/release/nc-sim}
label=${LABEL:-NeoTech/Camcraft checkout}
common="--machine $root/machines/tormach-770mx.toml --facts $root/data/ncfacts --lane $here/nc-sim-lane.toml"

# 1. the programs of the lane, and the seeded-fault copies of them
"$sim" lane "$src" --list --lane "$here/nc-sim-lane.toml" > "$out/programs.txt"
# shellcheck disable=SC2086
"$sim" lane "$src" $common --faults "$here/nc-sim-faults.toml" --emit-faulty "$out/faulty" \
  --report "$out/pre-report.md" --label "$label" || true

# 2. the reader (rs274) on both
sh "$here/nc-sim-rs274.sh" "$src" "$out/programs.txt" "$out/rs274" "$host"
sh "$here/nc-sim-rs274.sh" "$out/faulty" "$out/faulty/list.txt" "$out/rs274-faulty" "$host"

# 3. the comparison (the exit code is the lane's)
rc=0
# shellcheck disable=SC2086
"$sim" lane "$src" $common --faults "$here/nc-sim-faults.toml" \
  --canon "$out/rs274/canon" --faulty-canon "$out/rs274-faulty/canon" \
  --report "$out/report.md" --label "$label" || rc=$?
# the summary, up to the table header
sed '/^| program/q' "$out/report.md"
exit "$rc"
