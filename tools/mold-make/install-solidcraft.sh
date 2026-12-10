#!/bin/sh
# Installs SolidCraft's command line 0.58.0 for Linux x86_64 into the given folder, checked
# against the SHA-256 that GitHub lists for the release asset, for the mold make lane
# (CamCraftLabs#234: the mold script runs under SolidCraft 0.58). Prints the program's path and,
# in GitHub Actions, adds its folder to PATH. Our own script, in the form of
# release/solidcraft-machinability/repo/ci/install-tools.sh.
#
# To move to a newer release: change VERSION, and SHA256 to the digest that
# `gh release view v<VERSION> -R bherbruck/solidcraft --json assets` lists for the asset below.
set -eu

VERSION=0.58.0
SHA256=90d7d23424366bd0d524ddda4886031ba3e89511828546b75bdf1ca6b3267e03

dest=${1:?usage: install-solidcraft.sh <folder>}
mkdir -p "$dest"
asset=solidcraft-cli-$VERSION-linux-x86_64.tar.gz
curl -fsSL --retry 3 -o "$dest/$asset" \
  "https://github.com/bherbruck/solidcraft/releases/download/v$VERSION/$asset"
echo "$SHA256  $dest/$asset" | sha256sum -c - >&2
tar -xzf "$dest/$asset" -C "$dest"
rm "$dest/$asset"
bin=$(find "$dest" -type f -name solidcraft-cli | head -n 1)
if [ -z "$bin" ]; then
  echo "no solidcraft-cli in $asset" >&2
  exit 1
fi
chmod +x "$bin"
if [ -n "${GITHUB_PATH:-}" ]; then
  dirname "$bin" >> "$GITHUB_PATH"
fi
echo "$bin"
