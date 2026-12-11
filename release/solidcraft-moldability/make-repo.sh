#!/bin/sh
# Writes the contents of the public Moldability plugin repository
# (CamCraftLabs#371) into an empty folder: the files under repo/ (release
# workflow, tool install script, source.toml, README.md, CHANGELOG.md) and this
# repository's LICENSE (Apache-2.0). Nothing else: no plugin code, no test
# parts, no secrets. The same as release/solidcraft-machinability/make-repo.sh.
# Original script.
#
#   sh release/solidcraft-moldability/make-repo.sh <empty folder>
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
