#!/bin/sh
# Original work; calls cargo-deny as an external program (CamCraftLabs#56).
# Licences, bans and sources by cargo-deny. Usage: check-deny.sh <tree> <out>
# Advisories are left to check-audit.sh, so the advisory database is read once.
. "$(dirname "$0")/lib.sh"
hy_need cargo-deny cargo-deny
tree=$1
out=$2
cd "$tree" || exit 2
export CARGO_TARGET_DIR="$out/target"
if [ "$HY_CONFIG" = proposed ]; then
  cfg="$HY_DIR/config/deny.toml"
else
  cfg="$HY_DIR/config/deny-bare.toml"
fi
# cargo-deny writes its JSON diagnostics on stderr
hy_run deny "$out" cargo-deny --format json --manifest-path Cargo.toml --config "$cfg" check licenses bans sources
mv "$out/deny.err" "$out/deny.raw"
