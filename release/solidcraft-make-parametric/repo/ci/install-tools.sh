#!/bin/sh
# Installs the two pinned programs the release needs, for Linux x86_64, into the
# given folder, each checked against the SHA-256 that GitHub lists for its
# release asset:
#   solidcraft-cli  SolidCraft's command line: plugin test, plugin check, and
#                   the test designs the plugin's package.sh makes
#   wasm-tools      Bytecode Alliance: the plugin's package.sh wraps its core
#                   module as a WebAssembly component
# Prints the path of each program and, in GitHub Actions, adds its folder to PATH.
# CamCraftLabs#742: the moldability plugin's script with a newer SolidCraft, the
# first with the commands this plugin calls. Original script.
#
# To move to a newer release: change its VERSION, and its SHA256 to the digest
# that `gh release view <tag> -R <repository> --json assets` lists for the
# Linux x86_64 asset named below.
set -eu

SOLIDCRAFT_VERSION=0.67.0
SOLIDCRAFT_SHA256=076366be33fae472c6a4ab91b7b465c89a1896c7c0a6c92b2fffb9cc0ad1d022
WASM_TOOLS_VERSION=1.243.0
WASM_TOOLS_SHA256=f261622f8015d38ebe9c3345cc2f7bb5de055d3a66ab44efdf78f11068ed9d9f

dest=${1:?usage: install-tools.sh <folder>}
mkdir -p "$dest"

# fetch <program> <url> <sha256>
fetch() {
  asset=$(basename "$2")
  mkdir -p "$dest/$1"
  curl -fsSL --retry 3 -o "$dest/$1/$asset" "$2"
  echo "$3  $dest/$1/$asset" | sha256sum -c - >&2
  tar -xzf "$dest/$1/$asset" -C "$dest/$1"
  rm "$dest/$1/$asset"
  bin=$(find "$dest/$1" -type f -name "$1" | head -n 1)
  if [ -z "$bin" ]; then
    echo "no $1 in $asset" >&2
    exit 1
  fi
  chmod +x "$bin"
  if [ -n "${GITHUB_PATH:-}" ]; then
    dirname "$bin" >> "$GITHUB_PATH"
  fi
  echo "$bin"
}

fetch solidcraft-cli \
  "https://github.com/bherbruck/solidcraft/releases/download/v$SOLIDCRAFT_VERSION/solidcraft-cli-$SOLIDCRAFT_VERSION-linux-x86_64.tar.gz" \
  "$SOLIDCRAFT_SHA256"
fetch wasm-tools \
  "https://github.com/bytecodealliance/wasm-tools/releases/download/v$WASM_TOOLS_VERSION/wasm-tools-$WASM_TOOLS_VERSION-x86_64-linux.tar.gz" \
  "$WASM_TOOLS_SHA256"
