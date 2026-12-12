#!/bin/sh
# Regenerates every nc-lint rule set from its spec and the ncfacts data, then the
# JSON copies of the fold-in crate, then tests them (CamCraftLabs#363). Our own script.
#
#   sh scripts/nclint-regen.sh
#
# It stops with the generator's message when a claim that a spec names is gone,
# changed or no longer verified: fix the spec (or the data) and run it again.
set -eu
cd "$(dirname "$0")/.."
for spec in rules/generated/spec/*.toml; do
  control=$(basename "$spec" .toml)
  cargo run -q -p nc-lint -- gen "$spec" --out "rules/generated/$control.toml"
done
UPDATE_FOLDIN_RULES=1 cargo test -q -p nc-lint --test foldin_parity
cargo test -q -p nc-lint --test generated --test generated_batch9 --test generated_lane \
  --test generated_samples --test generated_wave8 --test generated_wave9 --test generated_wave11 \
  --test wave2 --test wave4 --test wave5 --test wave6
git status --short rules/generated crates/camcraft-nclint/rules
