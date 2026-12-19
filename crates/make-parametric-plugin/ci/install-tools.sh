#!/bin/sh
# Installs the two programs the Make Parametric plugin's CI needs, for Linux x86_64, into
# <folder>, each checked against the SHA-256 that GitHub lists for its release asset
# (CamCraftLabs#742; the machinability plugin's ci/install-tools.sh, at a newer SolidCraft):
#   wasm-tools 1.243.0     (Bytecode Alliance; wraps the core module as a component)
#   solidcraft-cli 0.67.0  (SolidCraft headless: the first release with the commands the plugin
#                           calls as it calls them; checks, tests and installs the plugin)
# In GitHub Actions, the folders are added to PATH. To move to newer releases: change the
# version and the digest that `gh release view <tag> -R <repo> --json assets` lists.
# Original script.
set -eu

dest=${1:?usage: install-tools.sh <folder>}
mkdir -p "$dest"

fetch() { # url sha256 file
  curl -fsSL --retry 3 -o "$dest/$3" "$1"
  echo "$2  $dest/$3" | sha256sum -c - >&2
  tar -xzf "$dest/$3" -C "$dest"
  rm "$dest/$3"
}

fetch "https://github.com/bytecodealliance/wasm-tools/releases/download/v1.243.0/wasm-tools-1.243.0-x86_64-linux.tar.gz" \
  f261622f8015d38ebe9c3345cc2f7bb5de055d3a66ab44efdf78f11068ed9d9f wasm-tools.tar.gz
fetch "https://github.com/bherbruck/solidcraft/releases/download/v0.67.0/solidcraft-cli-0.67.0-linux-x86_64.tar.gz" \
  076366be33fae472c6a4ab91b7b465c89a1896c7c0a6c92b2fffb9cc0ad1d022 solidcraft-cli.tar.gz

for prog in wasm-tools solidcraft-cli; do
  bin=$(find "$dest" -type f -name "$prog" | head -n 1)
  if [ -z "$bin" ]; then
    echo "no $prog in the download" >&2
    exit 1
  fi
  chmod +x "$bin"
  if [ -n "${GITHUB_PATH:-}" ]; then
    dirname "$bin" >> "$GITHUB_PATH"
  fi
  echo "$bin"
done
