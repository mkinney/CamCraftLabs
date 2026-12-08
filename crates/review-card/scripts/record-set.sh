#!/usr/bin/env bash
# Record the evidence cards of real CamCraft PRs that wait for the maintainer's
# word (CamCraftLabs#31). One command, from the PR numbers to the card set:
#
#   record-set.sh <scratch-camcraft-clone> <remote> <main-ref> <out-dir> <pr> [<pr>...]
#
# For every PR it fetches the head from <remote>, builds camcraft-cli at the
# head and at its merge-base with <main-ref> (the point the PR branched from),
# posts the catalog and goldens at both with collect.sh, runs the
# camcraft-oracle harness at the head for the formula findings
# (FORMULA_FINDINGS_JSON), reads the PR data with `gh pr view`, and builds the
# card with `review-card build` into <out-dir>/cards. The card's base is the
# merge-base, so a card shows the PR's own change to the machine output, not
# the changes that landed on main after the PR branched. The PR data and the
# head sha are checked against each other; a PR that moved since the fetch is
# an error, not a stale card.
#
# The harness also runs once on <main-ref> before the heads: its report is the
# baseline the cards mark findings against (`also on main` / `new at this
# head`, --formula-findings-main), so a finding CamCraft main already carries
# does not fail the card. Without that baseline the cards cannot tell the
# heads' findings from main's, so a harness failure on main is an error here.
# Every harness run logs to <out-dir>/work/harness-*.log.
#
# Needs: git, cargo, gh (logged in), bash. <scratch-camcraft-clone> must be a
# scratch clone: the script fetches <remote> into it, so it writes objects and
# FETCH_HEAD there, and it archives refs out of it; never point it at a
# checkout with uncommitted work. CamCraft itself stays read-only: no build
# ever runs in it, and its testdata/ and models/ are never used. The harness
# gets its own checkout under this repository's gitignored scratch/.
#
# WARNING: this builds and runs code from every recorded PR head (cargo build
# of camcraft-cli, and the harness, which runs the head's own build.rs). Run
# it only in a sandbox, never outside one on a PR from an unknown author.
# Intermediates go to <out-dir>/work; only <out-dir>/cards is the record.
# Set RECORD_TARGET_DIR to share a cargo target cache between runs.
set -eu
if [ $# -lt 4 ]; then
  echo "usage: record-set.sh <scratch-camcraft-clone> <remote> <main-ref> <out-dir> <pr> [<pr>...]" >&2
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

# The camcraft-cli of one ref: archived out of the scratch clone, built in its
# own dir, and kept beside it, so a later ref cannot overwrite what this one
# posts with.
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

# The camcraft-oracle harness runs from this repository's scratch clone of
# CamCraft (its Cargo.toml names that path); one detached checkout per head.
harness=$repo_root/scratch/camcraft
if [ ! -d "$harness/.git" ]; then
  git clone --quiet --no-hardlinks "$clone" "$harness"
fi
# The harness clone does not know the <remote> name of the source clone; fetch
# from its URL instead.
harness_remote=$(git -C "$clone" remote get-url "$remote" 2>/dev/null || echo "$remote")

# The formula baseline of CamCraft main itself: run the harness on <main-ref>
# once, before the heads. Its report is what the cards mark findings against.
findings_main=$work/findings-main.json
rm -f "$findings_main"
main_branch=${main_ref##*/}
if ! git -C "$harness" fetch --quiet "$harness_remote" "$main_branch" \
  && ! git -C "$harness" fetch --quiet "$harness_remote" "$main_sha"; then
  echo "record: cannot fetch $main_ref into the harness clone" >&2
  exit 1
fi
if git -C "$harness" checkout --quiet --detach FETCH_HEAD \
  && FORMULA_FINDINGS_JSON="$findings_main" cargo test -q --manifest-path "$repo_root/harness/camcraft-oracle/Cargo.toml" >"$work/harness-main.log" 2>&1 \
  && [ -f "$findings_main" ]; then
  echo "record: main formula findings written at $(git -C "$harness" rev-parse HEAD) (log: $work/harness-main.log)"
else
  echo "record: the camcraft-oracle harness did not run on $main_ref; without its baseline the cards cannot tell the heads' findings from main's (log: $work/harness-main.log)" >&2
  exit 1
fi

for pr in "$@"; do
  case $pr in ''|*[!0-9]*) echo "record: $pr is not a PR number" >&2; exit 2;; esac
  git -C "$clone" fetch --quiet "$remote" "pull/$pr/head"
  head=$(git -C "$clone" rev-parse FETCH_HEAD)
  gh pr view "$pr" --repo "$repo" --json title,author,createdAt,labels,headRefOid,reviews,comments,statusCheckRollup >"$work/pr-$pr.json"
  fetched=$(gh pr view "$pr" --repo "$repo" --json headRefOid --jq .headRefOid)
  if [ -z "$fetched" ]; then
    echo "record: PR $pr: gh gave no headRefOid; cannot check the head" >&2
    exit 1
  fi
  if [ "$fetched" != "$head" ]; then
    echo "record: PR $pr moved: fetched $head, GitHub says $fetched" >&2
    exit 1
  fi
  # The card's base is the merge-base of main and the head: the point the PR
  # branched from, so the card shows the PR's own output change and not the
  # changes main took after the branch point.
  base=$(git -C "$clone" merge-base "$main_ref" "$head") || {
    echo "record: PR $pr: main and head have no common ancestor" >&2
    exit 1
  }
  echo "record: PR $pr head $head, base (merge-base with $main_ref) $base"
  cli=$(cli_of "$head" "pr-$pr")
  hdir=$work/head-$pr
  if [ ! -f "$hdir/.recorded" ] || [ "$(cat "$hdir/.recorded")" != "$head" ]; then
    bash "$here/collect.sh" "$clone" "$head" "$cli" "$hdir"
    echo "$head" >"$hdir/.recorded"
  fi
  bdir=$work/base-$pr
  if [ ! -f "$bdir/.recorded" ] || [ "$(cat "$bdir/.recorded")" != "$base" ]; then
    bcli=$(cli_of "$base" "pr-$pr-base")
    bash "$here/collect.sh" "$clone" "$base" "$bcli" "$bdir"
    echo "$base" >"$bdir/.recorded"
  fi
  # The formula findings of this head; when the harness cannot run, the card
  # keeps the check not-run with its reason (never a silent pass). The harness
  # output stays in its log: a head whose code does not compile says so there.
  findings=$work/findings-$pr.json
  rm -f "$findings"
  if git -C "$harness" fetch --quiet "$harness_remote" "pull/$pr/head" \
    && git -C "$harness" checkout --quiet --detach FETCH_HEAD \
    && FORMULA_FINDINGS_JSON="$findings" cargo test -q --manifest-path "$repo_root/harness/camcraft-oracle/Cargo.toml" >"$work/harness-$pr.log" 2>&1 \
    && [ -f "$findings" ]; then
    echo "record: PR $pr formula findings written (log: $work/harness-$pr.log)"
  else
    echo "record: PR $pr: the camcraft-oracle harness did not run; the card keeps formula-checks not-run (log: $work/harness-$pr.log)" >&2
  fi
  args=(build --pr "$pr" --head "$head" --base "$base"
        --base-dir "$bdir" --head-dir "$hdir"
        --pr-json "$work/pr-$pr.json"
        --families "$repo_root/lane/families.toml" --rules "$repo_root/rules"
        --out "$out/cards")
  [ -f "$findings" ] && args+=(--formula-findings "$findings")
  [ -f "$findings_main" ] && args+=(--formula-findings-main "$findings_main")
  (cd "$repo_root" && cargo run -q --release -p review-card -- "${args[@]}")
done
echo "record: done, cards under $out/cards"
