#!/bin/sh
# Builds the Labs evaluation site (CamCraftLabs#88) into one local folder. Nothing is deployed.
# Usage: scripts/site/build.sh [out-dir]       (default: target/site; run from anywhere)
# Needs: Rust with the target wasm32-unknown-unknown, python3 (3.11 or newer), and either the
# GitHub CLI `gh` logged in (it reads this repository's issues and merged pull requests) or
# SITE_GH_JSON=<file> (the JSON that scripts/site/fetch_gh.py writes).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out=${1:-$root/target/site}
cd "$root"

# The binaries that the report pages run, from this checkout.
cargo build --release --locked -p nc-lint -p nc-sim -p offset-check -p ncfacts

# The live page: nc-lint as WebAssembly.
sh crates/nclint-web/build.sh "$root/target/nclint-web"

gh_json=${SITE_GH_JSON:-}
if [ -z "$gh_json" ]; then
  gh_json=$root/target/site-gh.json
  mkdir -p "$root/target"
  python3 -I "$here/fetch_gh.py" "$gh_json"
fi

python3 -I "$here/build_site.py" --out "$out" --gh "$gh_json" --live "$root/target/nclint-web"
python3 -I "$here/check_site.py" "$out"
