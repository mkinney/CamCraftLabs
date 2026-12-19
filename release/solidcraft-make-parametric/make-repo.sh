#!/bin/sh
# Writes the contents of the public Make Parametric plugin repository
# (CamCraftLabs#742) into an empty folder: the files under repo/ (release
# workflow, tool install script, source.toml, README.md, CHANGELOG.md) and this
# repository's LICENSE (Apache-2.0). Nothing else: no plugin code, no test
# designs, no secrets. The same as release/solidcraft-moldability/make-repo.sh.
# The repository is mkinney/solidcraft-make-parametric. This script publishes nothing.
# Original script.
#
#   sh release/solidcraft-make-parametric/make-repo.sh <empty folder>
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
