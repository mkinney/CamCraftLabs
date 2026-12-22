#!/bin/sh
# Refresh the support lists and the issue forms from one CamCraft checkout (CamCraftLabs#995).
# Run this after each CamCraft release: it rewrites data/support/posts.toml and
# data/support/machines.toml (with their commit and its date) and the two issue forms made
# from them. The generated files are never edited by hand.
# Usage: support/refresh.sh <camcraft-checkout> [ref]       (ref defaults to main)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
cd "$root"
checkout=${1:?usage: refresh.sh <camcraft-checkout> [ref]}
ref=${2:-main}
python3 -I support/gen_posts.py "$checkout" --ref "$ref"
python3 -I support/gen_machines.py "$checkout" --ref "$ref"
python3 -I support/gen_form.py
