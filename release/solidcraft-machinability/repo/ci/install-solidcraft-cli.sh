#!/bin/sh
# Installs the pinned SolidCraft command line (solidcraft-cli) for Linux x86_64
# into the given folder, after checking the download against the SHA-256 that
# GitHub lists for the asset of that SolidCraft release. Prints the path of the
# program and, in GitHub Actions, adds its folder to PATH.
# CamCraftLabs#222. Original script.
#
# To move to a newer SolidCraft: change VERSION, and SHA256 to the digest that
# `gh release view v<VERSION> -R bherbruck/solidcraft --json assets` lists for
# solidcraft-cli-<VERSION>-linux-x86_64.tar.gz.
set -eu

VERSION=0.60.2
SHA256=bd29ae9757c2266c3f3d6bddb87ee63736927cbc1c5c207f6be66dd3ca4ae88f

dest=${1:?usage: install-solidcraft-cli.sh <folder>}
mkdir -p "$dest"
asset="solidcraft-cli-$VERSION-linux-x86_64.tar.gz"
url="https://github.com/bherbruck/solidcraft/releases/download/v$VERSION/$asset"
curl -fsSL --retry 3 -o "$dest/$asset" "$url"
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
