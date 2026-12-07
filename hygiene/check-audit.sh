#!/bin/sh
# Original work; calls cargo-audit as an external program (CamCraftLabs#56).
# Security advisories for the locked dependencies, by cargo-audit.
# Usage: check-audit.sh <tree> <out>
# HY_CONFIG=proposed (default) passes the ids in config/audit-ignore.
. "$(dirname "$0")/lib.sh"
hy_need cargo-audit cargo-audit
tree=$1
out=$2
cd "$tree" || exit 2
set -- audit --json
if [ "$HY_CONFIG" = proposed ]; then
  for id in $(grep -v '^#' "$HY_DIR/config/audit-ignore" | cut -d' ' -f1); do
    set -- "$@" --ignore "$id"
  done
fi
hy_run audit "$out" cargo-audit "$@"
