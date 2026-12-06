#!/bin/sh
# Cross-check CamCraft's formula functions against crates/formulas (CamCraftLabs#20).
# Makes a read-only, shallow clone of NeoTech/Camcraft main in the gitignored scratch/
# (or reuses one), then runs the harness. CamCraft is never changed.
# Usage: harness/run.sh            # reuse scratch/camcraft if present
#        harness/run.sh --fresh    # delete it and clone main again
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
clone="$root/scratch/camcraft"
if [ "${1:-}" = "--fresh" ] && [ -d "$clone" ]; then
    rm -rf "$clone"
fi
if [ ! -d "$clone/.git" ]; then
    mkdir -p "$root/scratch"
    git clone --quiet --depth 1 https://github.com/NeoTech/Camcraft "$clone"
fi
echo "CamCraft $(git -C "$clone" log -1 --format='%h %cs')"
cargo test --manifest-path "$root/harness/camcraft-oracle/Cargo.toml" -- --nocapture
