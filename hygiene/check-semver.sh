#!/bin/sh
# Original work; calls cargo-semver-checks as an external program (CamCraftLabs#56).
# Breaking API changes in the public crates against a baseline revision.
# Usage: check-semver.sh <tree> <out> <baseline-rev> [package...]
# The tree must come from export-tree.sh (it has the history of the baseline).
# Default packages: the lines of config/semver-packages.
# HY_SEMVER_RELEASE (default minor): the release type to check against. The
# version in Cargo.toml is not used: a 0.x minor bump counts as a major
# change, which turns every lint off (the baseline run showed 279 skipped).
. "$(dirname "$0")/lib.sh"
hy_need cargo-semver-checks cargo-semver-checks
tree=$1
out=$2
base=$3
shift 3
cd "$tree" || exit 2
export CARGO_TARGET_DIR="$out/target"
if [ $# -eq 0 ]; then
  set -- $(grep -v '^#' "$HY_DIR/config/semver-packages")
fi
args=""
for p in "$@"; do
  # a package that is new since the baseline has nothing to compare with
  if git grep -q "name = \"$p\"" "$base" -- 'crates/*/Cargo.toml'; then
    args="$args --package $p"
  else
    echo "check-semver: $p is not in $base, skipped" >&2
  fi
done
# shellcheck disable=SC2086
hy_run semver "$out" cargo semver-checks check-release --baseline-rev "$base" \
  --release-type "${HY_SEMVER_RELEASE:-minor}" $args
# cargo-semver-checks writes its report on stderr
cat "$out/semver.err" >>"$out/semver.raw"
: >"$out/semver.err"
