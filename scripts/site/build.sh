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

# The browser pages: nc-lint, the post checker, the formulas, machinability and moldability as WebAssembly (and the
# example reports of the last two, below).
sh crates/nclint-web/build.sh "$root/target/nclint-web"
sh crates/postcheck-web/build.sh "$root/target/postcheck-web"
sh crates/formulas-web/build.sh "$root/target/formulas-web"
sh crates/machinability-web/build.sh "$root/target/machinability-web"
sh crates/moldability-web/build.sh "$root/target/moldability-web"

gh_json=${SITE_GH_JSON:-}
if [ -z "$gh_json" ]; then
  gh_json=$root/target/site-gh.json
  mkdir -p "$root/target"
  python3 -I "$here/fetch_gh.py" "$gh_json"
fi

# One build commit for every page ("unknown" fails the check).
commit=$(git rev-parse HEAD 2>/dev/null || echo unknown)
python3 -I "$here/build_site.py" --out "$out" --gh "$gh_json" --live "nclint-web=$root/target/nclint-web" \
  --live "postcheck-web=$root/target/postcheck-web" \
  --live "formulas-web=$root/target/formulas-web" --live "machinability=$root/target/machinability-web" \
  --live "moldability=$root/target/moldability-web" --commit "$commit"
# The page of the SolidCraft plugins (CamCraftLabs#1258): <out>/plugins/, with the facts of their latest releases.
python3 -I "$here/plugins_page.py" "$out" --commit "$commit" --gh "$gh_json"
# The support-tiers page (CamCraftLabs#39) in its evaluation-site form: <out>/support/.
python3 -I support/build_page.py --site "$out/support" --commit "$commit"
# The example reports of machinability (CamCraftLabs#256): one page per SolidCraft test part and an
# index, in <out>/machinability/examples/, made again with the CLI of this commit (so they follow the
# rules) and deployed with the machinability folder.
cargo build -p machinability --release --locked
python3 -I "$here/machinability_examples.py" --out "$out/machinability/examples" \
  --cli "$root/target/release/machinability" --commit "$commit"
# The same for the mold checks (CamCraftLabs#428): one page per case of data/mold/expected.json.
cargo build -p mold --release --locked
python3 -I "$here/moldability_examples.py" --out "$out/moldability/examples" \
  --cli "$root/target/release/mold" --commit "$commit"
# The translation previews of the CamCraft and SolidCraft docs (CamCraftLabs#768): <out>/docs/, from the
# committed pages of pilot/docs-i18n and pilot/scbook. It stops when a page has no work-in-progress banner or footer.
python3 -I "$here/docs_site.py" "$out" --commit "$commit" --gh "$gh_json"
# The full translated CamCraft guide (CamCraftLabs#1114): <out>/docs/guide/, from pilot/docs-full (nothing without it).
python3 -I "$here/docs_full.py" "$out" --commit "$commit" --gh "$gh_json"
# The shop-term glossary (CamCraftLabs#1225): <out>/docs/glossary/, from data/glossary, and the links to it from the docs pages.
python3 -I "$here/glossary_page.py" "$out" --commit "$commit"
# The shared top bar (CamCraftLabs#427) on every page, from scripts/site/topbar.*: after the last page
# is written, before the content hashes (it adds labs-bar.css and labs-bar.js at the site root).
python3 -I "$here/topbar.py" "$out"
# Every CSS, JS and WebAssembly link gets the file's content hash (CamCraftLabs#329), last, when no
# file changes any more; then the check that none was missed.
python3 -I "$here/versions.py" "$out"
python3 -I "$here/versions.py" --check "$out"
python3 -I "$here/topbar.py" --check "$out"
python3 -I "$here/check_site.py" "$out"
# CamCraftLabs#997: every live web tool, plugin and docs language is on the home page.
python3 -I "$here/home.py" --check "$out"
python3 -I "$here/plugins_page.py" --check "$out"
# The short addresses of external tools (/pdf2sc/) lead to the address of the registry, and nowhere else.
python3 -I "$here/short_address.py" --check "$out"
python3 -I "$here/docs_check.py" "$out"
python3 -I "$here/docs_full_check.py" "$out"
python3 -I "$here/glossary_page.py" --check "$out"
