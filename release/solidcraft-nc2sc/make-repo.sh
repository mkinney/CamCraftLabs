#!/bin/sh
# Writes the contents of the public nc2sc plugin repository (CamCraftLabs#1166)
# into an empty folder: the files under repo/ (release workflow, issue forms,
# tool install script, source.toml, README.md and its pictures, CHANGELOG.md)
# and this repository's LICENSE (Apache-2.0). Nothing else: no plugin code, no
# test programs, no secrets. The same as release/solidcraft-make-parametric/make-repo.sh.
# Original script.
#
#   sh release/solidcraft-nc2sc/make-repo.sh <empty folder>
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out=${1:?usage: make-repo.sh <empty folder>}

if [ -e "$out" ] && [ -n "$(ls -A "$out")" ]; then
  echo "$out is not empty" >&2
  exit 1
fi
mkdir -p "$out"
cp -R "$here/repo/." "$out/"
cp "$root/LICENSE" "$out/LICENSE"
chmod +x "$out/ci/install-tools.sh"
(cd "$out" && find . -type f | LC_ALL=C sort)
