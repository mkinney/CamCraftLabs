#!/usr/bin/env bash
# Fold-in check (CamCraftLabs#10, #23): would the crates drop into a CamCraft workspace?
#
# Usage: scripts/foldin-check.sh <work-dir> [<camcraft-ref>]
#
# Clones NeoTech/Camcraft (read-only, shallow, no credentials) into <work-dir>/camcraft, copies the
# fold-in crates into its crates/, adds them to the workspace members, and runs cargo check,
# cargo clippy --all-targets -- -D warnings and the crates' tests with CamCraft's own workspace
# settings (its Cargo.toml, .cargo/config.toml and lock file). A non-zero exit means the crates
# would not drop in. The Labs checkout is never changed; nothing is pushed to CamCraft.
#
# Environment: CAMCRAFT_URL (default https://github.com/NeoTech/Camcraft.git) names another
# clone source, for example a local path in a test.
set -euo pipefail

work=${1:?usage: foldin-check.sh <work-dir> [<camcraft-ref>]}
ref=${2:-main}
url=${CAMCRAFT_URL:-https://github.com/NeoTech/Camcraft.git}
# Not here: camcraft-nclint, which CamCraft took in as crates/nclint (NeoTech/Camcraft#6899).
crates=(camcraft-ncfacts camcraft-clcheck)
here=$(cd "$(dirname "$0")/.." && pwd)

mkdir -p "$work"
dest="$work/camcraft"
if [ -e "$dest" ]; then
  echo "foldin-check: $dest exists; use a new, empty work directory" >&2
  exit 2
fi

git clone --quiet --depth 1 --branch "$ref" "$url" "$dest"
echo "foldin-check: CamCraft $(git -C "$dest" rev-parse HEAD) ($ref)"

# A crate that CamCraft already has would give cargo two packages of one name.
theirs=$(cd "$dest" && cargo metadata --no-deps --format-version 1 |
  python3 -c 'import json, sys; print("\n".join(p["name"] for p in json.load(sys.stdin)["packages"]))')
for c in "${crates[@]}"; do
  if grep -qxF "$c" <<<"$theirs"; then
    echo "foldin-check: CamCraft already has a package $c; take it off the crates list in $0" >&2
    exit 2
  fi
done

for c in "${crates[@]}"; do
  mkdir "$dest/crates/$c"
  # The crate as it is in git: no target directory, no stray files.
  git -C "$here" archive HEAD "crates/$c" | tar -x -C "$dest"
done

# Add the crates to the workspace members (the line `members = [` of CamCraft's root manifest).
members=$(printf '"crates/%s", ' "${crates[@]}")
sed -i.bak "s#^members = \[#members = [${members}#" "$dest/Cargo.toml"
rm "$dest/Cargo.toml.bak"
grep -q "crates/${crates[0]}" "$dest/Cargo.toml" || { echo "foldin-check: members line not found" >&2; exit 2; }

cd "$dest"
pkgs=()
for c in "${crates[@]}"; do pkgs+=(-p "$c"); done

cargo check "${pkgs[@]}"
cargo clippy "${pkgs[@]}" --all-targets -- -D warnings
CAMCRAFT_REQUIRE_GOLDENS=1 cargo test "${pkgs[@]}"

# The crates may add only the packages of scripts/foldin-lock-allowlist.txt
# (the parry3d and toml stacks of camcraft-clcheck) to CamCraft's lock file.
added=$(git diff -U0 Cargo.lock | grep '^+name = ' | sort || true)
allow=${here}/scripts/foldin-lock-allowlist.txt
[ -f "$allow" ] || { echo "foldin-check: missing $allow" >&2; exit 2; }
want=$(
  {
    printf '+name = "%s"\n' "${crates[@]}"
    grep -v '^[[:space:]]*#' "$allow" | grep -v '^[[:space:]]*$' | sed 's/.*/+name = "&"/'
  } | sort
)
if [ "$added" != "$want" ]; then
  echo "foldin-check: the lock file gained other packages than the fold-in crates:" >&2
  git diff -U0 Cargo.lock >&2
  exit 1
fi
echo "foldin-check: ok (${crates[*]})"
