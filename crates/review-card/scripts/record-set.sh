#!/usr/bin/env bash
# Record the evidence cards of real CamCraft PRs that wait for the maintainer's
# word (CamCraftLabs#31). One command, from the PR numbers to the card set:
#
#   record-set.sh <camcraft-git-dir> <remote> <main-ref> <out-dir> <pr> [<pr>...]
#
# For the main ref it builds camcraft-cli and posts the catalog and goldens
# (collect.sh). For every PR it fetches the head from <remote>, builds
# camcraft-cli at that head, posts the outputs, runs the camcraft-oracle
# harness at the head for the formula findings (FORMULA_FINDINGS_JSON), reads
# the PR data with `gh pr view`, and builds the card with `review-card build`
# into <out-dir>/cards. The PR data and the head sha are checked against each
# other; a PR that moved since the fetch is an error, not a stale card.
#
# Needs: git, cargo, gh (logged in), bash. CamCraft stays read-only: the clone
# is only archived and fetched; the harness gets its own checkout under this
# repository's gitignored scratch/. CamCraft's testdata/ and models/ are never
# used. Intermediates go to <out-dir>/work; only <out-dir>/cards is the record.
# Set RECORD_TARGET_DIR to share a cargo target cache between runs.
set -eu
if [ $# -lt 4 ]; then
  echo "usage: record-set.sh <camcraft-git-dir> <remote> <main-ref> <out-dir> <pr> [<pr>...]" >&2
  exit 2
fi
clone=$1 remote=$2 main_ref=$3 out=$4
shift 4
[ $# -ge 1 ] || { echo "record-set: name at least one PR" >&2; exit 2; }
repo_root=$(cd "$(dirname "$0")/../../.." && pwd)
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out/work"
out=$(cd "$out" && pwd)
work=$out/work
target=${RECORD_TARGET_DIR:-$work/target}
export CARGO_TARGET_DIR=$target
repo=NeoTech/Camcraft

# The camcraft-cli of one ref: archived out of the clone, built in its own dir,
# and kept beside it, so a later ref cannot overwrite what this one posts with.
cli_of() {
  ref=$1 tag=$2
  bindir=$work/cli-$tag
  sha=$(git -C "$clone" rev-parse "$ref")
  if [ -x "$bindir/camcraft-cli" ] && [ "$(cat "$bindir/.built" 2>/dev/null)" = "$sha" ]; then
    echo "$bindir/camcraft-cli"
    return
  fi
  mkdir -p "$bindir/src"
  git -C "$clone" archive "$ref" | tar -x -C "$bindir/src"
  (cd "$bindir/src" && cargo build -q -p camcraft-app --bin camcraft-cli)
  cp "$target/debug/camcraft-cli" "$bindir/camcraft-cli"
  # camcraft-cli reads assets/machines beside its own executable.
  ln -sfn src/assets "$bindir/assets"
  echo "$sha" >"$bindir/.built"
  echo "$bindir/camcraft-cli"
}

main_sha=$(git -C "$clone" rev-parse "$main_ref")
echo "record: CamCraft main $main_sha"
cli=$(cli_of "$main_ref" main)
if [ ! -f "$out/base/.recorded" ] || [ "$(cat "$out/base/.recorded")" != "$main_sha" ]; then
  bash "$here/collect.sh" "$clone" "$main_ref" "$cli" "$out/base"
  echo "$main_sha" >"$out/base/.recorded"
fi

# The camcraft-oracle harness runs from this repository's scratch clone of
# CamCraft (its Cargo.toml names that path); one detached checkout per head.
harness=$repo_root/scratch/camcraft
if [ ! -d "$harness/.git" ]; then
  git clone --quiet --no-hardlinks "$clone" "$harness"
fi
# The harness clone does not know the <remote> name of the source clone; fetch
# from its URL instead.
harness_remote=$(git -C "$clone" remote get-url "$remote" 2>/dev/null || echo "$remote")

for pr in "$@"; do
  case $pr in ''|*[!0-9]*) echo "record: $pr is not a PR number" >&2; exit 2;; esac
  git -C "$clone" fetch --quiet "$remote" "pull/$pr/head"
  head=$(git -C "$clone" rev-parse FETCH_HEAD)
  gh pr view "$pr" --repo "$repo" --json title,author,createdAt,labels,headRefOid,reviews,comments,statusCheckRollup >"$work/pr-$pr.json"
  fetched=$(sed -n 's/.*"headRefOid":"\([0-9a-f]*\)".*/\1/p' "$work/pr-$pr.json" | head -1)
  if [ -n "$fetched" ] && [ "$fetched" != "$head" ]; then
    echo "record: PR $pr moved: fetched $head, GitHub says $fetched" >&2
    exit 1
  fi
  echo "record: PR $pr head $head"
  cli=$(cli_of "$head" "pr-$pr")
  hdir=$work/head-$pr
  if [ ! -f "$hdir/.recorded" ] || [ "$(cat "$hdir/.recorded")" != "$head" ]; then
    bash "$here/collect.sh" "$clone" "$head" "$cli" "$hdir"
    echo "$head" >"$hdir/.recorded"
  fi
  # The formula findings of this head; when the harness cannot run, the card
  # keeps the check not-run with its reason (never a silent pass).
  findings=$work/findings-$pr.json
  rm -f "$findings"
  if git -C "$harness" fetch --quiet "$harness_remote" "pull/$pr/head" \
    && git -C "$harness" checkout --quiet --detach FETCH_HEAD \
    && FORMULA_FINDINGS_JSON="$findings" cargo test -q --manifest-path "$repo_root/harness/camcraft-oracle/Cargo.toml" >/dev/null 2>&1 \
    && [ -f "$findings" ]; then
    echo "record: PR $pr formula findings written"
  else
    echo "record: PR $pr: the camcraft-oracle harness did not run; the card keeps formula-checks not-run" >&2
  fi
  args=(build --pr "$pr" --head "$head" --base "$main_sha"
        --base-dir "$out/base" --head-dir "$hdir"
        --pr-json "$work/pr-$pr.json"
        --families "$repo_root/lane/families.toml" --rules "$repo_root/rules"
        --out "$out/cards")
  [ -f "$findings" ] && args+=(--formula-findings "$findings")
  (cd "$repo_root" && cargo run -q --release -p review-card -- "${args[@]}")
done
echo "record: done, cards under $out/cards"
