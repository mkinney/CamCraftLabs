#!/bin/sh
# Original work; calls typos as an external program (CamCraftLabs#56).
# Misspellings in docs and code comments. Usage: check-typos.sh <tree> <out>
. "$(dirname "$0")/lib.sh"
hy_need typos typos-cli
tree=$1
out=$2
cd "$tree" || exit 2
if [ "$HY_CONFIG" = proposed ]; then
  hy_run typos "$out" typos --format json --config "$HY_DIR/config/typos.toml"
else
  hy_run typos "$out" typos --format json --isolated
fi
