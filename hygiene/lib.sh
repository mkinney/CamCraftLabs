#!/bin/sh
# Shared helpers for the hygiene checks (CamCraftLabs#56). Original work; calls
# the public command line tools of lychee, typos, cargo-deny, cargo-audit and
# cargo-semver-checks as separate programs.
#
# Each check script: check-<name>.sh <tree> <out>
#   <tree>  a source tree to check (made by export-tree.sh; never a CamCraft HEAD)
#   <out>   directory for <name>.raw (tool output), <name>.status (exit code),
#           <name>.secs (wall seconds)
# A check never fails the script: findings are data, read by to_findings.py.
# HY_CONFIG=proposed (default) uses hygiene/config/; HY_CONFIG=bare uses the
# tool's defaults, to count what the config removes.

HY_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
HY_CONFIG=${HY_CONFIG:-proposed}

# hy_run <name> <out> <command...>: runs the command in the tree (cwd), stdout
# to <out>/<name>.raw, stderr to <out>/<name>.err, and records status and time.
hy_run() {
  name=$1
  out=$2
  shift 2
  mkdir -p "$out"
  start=$(date +%s)
  "$@" >"$out/$name.raw" 2>"$out/$name.err"
  code=$?
  end=$(date +%s)
  echo "$code" >"$out/$name.status"
  echo $((end - start)) >"$out/$name.secs"
  hy_strip "$out/$name.raw"
  hy_strip "$out/$name.err"
  return 0
}

# hy_esc <path>: escapes a path for use as a literal in a sed pattern.
hy_esc() {
  printf '%s' "$1" | sed 's|[][\.*^$|/]|\\&|g'
}

# hy_strip <file>: removes local paths from a tool output, so that reports hold
# repository paths only: the tree (logical and physical, they differ on macOS),
# the output directory (CARGO_TARGET_DIR) and the home directory (cargo
# registry paths, shown as ~).
hy_strip() {
  [ -f "$1" ] || return 0
  p1=$(hy_esc "$PWD")
  p2=$(hy_esc "$(pwd -P)")
  p3=$(hy_esc "$(CDPATH= cd -- "$(dirname -- "$1")" && pwd -P)")
  p4=$(hy_esc "${HOME:-/nonexistent}")
  sed -e "s|$p1/||g" -e "s|$p2/||g" -e "s|$p3/||g" -e "s|$p4|~|g" "$1" >"$1.tmp" && mv "$1.tmp" "$1"
}

# hy_need <command> <cargo-package>: stops with a clear message when a tool is missing.
hy_need() {
  command -v "$1" >/dev/null 2>&1 || {
    echo "hygiene: $1 is not installed (cargo install --locked $2)" >&2
    exit 2
  }
}
