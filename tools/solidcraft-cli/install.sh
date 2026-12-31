#!/bin/sh
# Installs the pinned programs of the plugins' tests and releases into <folder>, for Linux and macOS,
# each checked against its SHA-256 before it is unpacked:
#   solidcraft-cli  SolidCraft's command line, the version and the sums of pin.env beside this script
#   wasm-tools      Bytecode Alliance: wraps a plugin's core module as a WebAssembly component
# Without a program name it installs both. Both programs are pinned for the four systems of pin.env
# (Linux and macOS, x86_64 and arm64), so the default finishes on all of them and nowhere else. On
# Windows x64, in the shell of Git, solidcraft-cli alone can be installed (CamCraftLabs#1631).
# Prints the path of each program and, in GitHub Actions, adds its folder to PATH. The SHA-256 is
# checked with sha256sum when the system has it, and with shasum -a 256 (as macOS has) when it does
# not. Original script (CamCraftLabs#222, #1338).
#
# Usage: install.sh <folder> [solidcraft-cli] [wasm-tools]
set -eu

here=$(cd "$(dirname "$0")" && pwd)
. "$here/pin.env"
# The digests that `gh release view v<version> -R bytecodealliance/wasm-tools --json assets` lists.
WASM_TOOLS_VERSION=1.243.0
WASM_TOOLS_SHA256_LINUX_X86_64=f261622f8015d38ebe9c3345cc2f7bb5de055d3a66ab44efdf78f11068ed9d9f
WASM_TOOLS_SHA256_LINUX_AARCH64=ad06ba3c527992a1e6e9a7e807cc2bb914072f0a0ae6ce71680de91b1054d2e9
WASM_TOOLS_SHA256_MACOS_X86_64=3d03bc02fed63998e0ee8d88eb86d90bdb8e32e7cadc77d2f9e792b9dff8433a
WASM_TOOLS_SHA256_MACOS_AARCH64=6690a33a06ef705a63dbc066210bc0f09b1c08a82952d3cde9fbebd0d484b46f

dest=${1:?usage: install.sh <folder> [solidcraft-cli] [wasm-tools]}
shift
[ $# -gt 0 ] || set -- solidcraft-cli wasm-tools
mkdir -p "$dest"

system=$(uname -s)-$(uname -m)
exe=
case "$system" in MINGW64_NT-*-x86_64) system=Windows-x64 exe=.exe ;; esac

# check <sha256> <file>: the sum GitHub lists for the download, against the file as it arrived.
# sha256sum when the system has it; shasum -a 256 otherwise (macOS has no sha256sum of its own).
check() {
  if command -v sha256sum >/dev/null 2>&1; then
    echo "$1  $2" | sha256sum -c - >&2
  else
    echo "$1  $2" | shasum -a 256 -c - >&2
  fi
}

# fetch <program> <url> <sha256>
fetch() {
  asset=$(basename "$2")
  mkdir -p "$dest/$1"
  curl -fsSL --retry 3 -o "$dest/$1/$asset" "$2"
  check "$3" "$dest/$1/$asset"
  case "$asset" in
    # The shell of Git on the runners has no unzip; the tar of Windows itself reads a zip.
    *windows*.zip) "$SYSTEMROOT/System32/tar.exe" -xf "$dest/$1/$asset" -C "$dest/$1" ;;
    *.zip) unzip -q "$dest/$1/$asset" -d "$dest/$1" ;;
    *) tar -xzf "$dest/$1/$asset" -C "$dest/$1" ;;
  esac
  rm "$dest/$1/$asset"
  bin=$(find "$dest/$1" -type f -name "$1$exe" | head -n 1)
  if [ -z "$bin" ]; then
    echo "no $1 in $asset" >&2
    exit 1
  fi
  chmod +x "$bin"
  if [ -n "${GITHUB_PATH:-}" ]; then
    folder=$(dirname "$bin")
    # The next steps are no shell of Git: they need the path as Windows writes it.
    [ -z "$exe" ] || folder=$(cygpath -w "$folder")
    echo "$folder" >> "$GITHUB_PATH"
  fi
  echo "$bin"
}

for program in "$@"; do
  case "$program $system" in
    "solidcraft-cli Linux-x86_64") asset=linux-x86_64.tar.gz sum=$SOLIDCRAFT_SHA256_LINUX_X86_64 ;;
    "solidcraft-cli Linux-aarch64") asset=linux-aarch64.tar.gz sum=$SOLIDCRAFT_SHA256_LINUX_AARCH64 ;;
    "solidcraft-cli Darwin-x86_64") asset=macos-x86_64.zip sum=$SOLIDCRAFT_SHA256_MACOS_X86_64 ;;
    "solidcraft-cli Darwin-arm64") asset=macos-aarch64.zip sum=$SOLIDCRAFT_SHA256_MACOS_AARCH64 ;;
    "solidcraft-cli Windows-x64") asset=windows-x64.zip sum=$SOLIDCRAFT_SHA256_WINDOWS_X64 ;;
    "wasm-tools Linux-x86_64") asset=x86_64-linux.tar.gz sum=$WASM_TOOLS_SHA256_LINUX_X86_64 ;;
    "wasm-tools Linux-aarch64") asset=aarch64-linux.tar.gz sum=$WASM_TOOLS_SHA256_LINUX_AARCH64 ;;
    "wasm-tools Darwin-x86_64") asset=x86_64-macos.tar.gz sum=$WASM_TOOLS_SHA256_MACOS_X86_64 ;;
    "wasm-tools Darwin-arm64") asset=aarch64-macos.tar.gz sum=$WASM_TOOLS_SHA256_MACOS_AARCH64 ;;
    *) echo "install.sh: no pinned $program for $system" >&2; exit 1 ;;
  esac
  case "$program" in
    solidcraft-cli)
      fetch solidcraft-cli "https://github.com/tangency-labs/solidcraft/releases/download/v$SOLIDCRAFT_VERSION/solidcraft-cli-$SOLIDCRAFT_VERSION-$asset" "$sum" ;;
    wasm-tools)
      fetch wasm-tools "https://github.com/bytecodealliance/wasm-tools/releases/download/v$WASM_TOOLS_VERSION/wasm-tools-$WASM_TOOLS_VERSION-$asset" "$sum" ;;
  esac
done
