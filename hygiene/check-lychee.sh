#!/bin/sh
# Original work; calls lychee as an external program (CamCraftLabs#56).
# Broken links in docs, site and READMEs. Usage: check-lychee.sh <tree> <out>
# Polite by design (see config/lychee.toml): every URL is asked once (no
# retries, duplicates merged, a cache), two requests at a time, a pause per
# host and a short timeout. HY_OFFLINE=1 checks only local links and anchors.
# The cache lives in HY_CACHE (default ~/.cache/camcraftlabs-hygiene), not in
# the throwaway tree, so a second run within 7 days asks no cached URL again.
. "$(dirname "$0")/lib.sh"
hy_need lychee lychee
tree=$1
out=$2
cache=${HY_CACHE:-$HOME/.cache/camcraftlabs-hygiene}
mkdir -p "$cache"
cd "$tree" || exit 2
[ ! -f "$cache/lycheecache" ] || cp "$cache/lycheecache" .lycheecache
set -- --format json --no-progress
if [ "$HY_CONFIG" = proposed ]; then set -- "$@" --config "$HY_DIR/config/lychee.toml"; fi
# the bare run never goes to the network: only the polite config may
if [ "${HY_OFFLINE:-0}" = 1 ] || [ "$HY_CONFIG" != proposed ]; then set -- "$@" --offline; fi
hy_run lychee "$out" lychee "$@" '**/*.md' '**/*.html'
[ ! -f .lycheecache ] || cp .lycheecache "$cache/lycheecache"
