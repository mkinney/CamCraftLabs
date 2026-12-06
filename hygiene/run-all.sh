#!/bin/sh
# Runs the checks on one ref of a CamCraft clone (read-only) and writes the
# shared findings form (CamCraftLabs#34) to <out>/findings.json.
# Usage:
#   run-all.sh <camcraft-clone> <ref> <out> [--only lychee,typos,deny,audit,semver] [--baseline-rev REV]
# Env: HY_CONFIG=proposed|bare, HY_OFFLINE=1 (lychee without network).
set -eu
HY_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
clone=$1
ref=$2
out=$3
shift 3
only="lychee,typos,deny,audit,semver"
base=""
while [ $# -gt 0 ]; do
  case $1 in
    --only) only=$2; shift 2 ;;
    --baseline-rev) base=$2; shift 2 ;;
    *) echo "run-all: unknown option $1" >&2; exit 2 ;;
  esac
done
mkdir -p "$out"
# the checks cd into the tree, so <out> must be absolute
out=$(CDPATH= cd -- "$out" && pwd)
tree=$(mktemp -d "${TMPDIR:-/tmp}/hygiene-tree.XXXXXX")
rmdir "$tree"
sha=$("$HY_DIR/export-tree.sh" "$clone" "$ref" "$tree")
trap 'rm -rf "$tree"' EXIT
echo "$sha" >"$out/commit.txt"
for c in $(echo "$only" | tr ',' ' '); do
  echo "hygiene: $c" >&2
  case $c in
    semver)
      if [ -z "$base" ]; then echo "run-all: semver needs --baseline-rev" >&2; continue; fi
      "$HY_DIR/check-semver.sh" "$tree" "$out" "$base" ;;
    lychee|typos|deny|audit) "$HY_DIR/check-$c.sh" "$tree" "$out" ;;
    *) echo "run-all: unknown check $c" >&2; exit 2 ;;
  esac
done
python3 -I "$HY_DIR/to_findings.py" "$out"
