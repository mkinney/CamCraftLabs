#!/usr/bin/env bash
# Record the evidence cards of real CamCraft PRs that wait for the maintainer's
# word (CamCraftLabs#31). One command, from the PR numbers to the card set:
#
#   record-set.sh <scratch-camcraft-clone> <remote> <main-ref> <out-dir> <pr> [<pr>...]
#
# For every PR it fetches the head from <remote>, then checks in one `gh pr
# view` call that the PR is still OPEN and that the head sha GitHub names is
# the one it fetched, builds camcraft-cli at the head and at its merge-base
# with <main-ref> (the point the PR branched from), posts the catalog and
# goldens at both with collect.sh, runs the camcraft-oracle harness at the
# head and at the merge-base for the formula findings
# (FORMULA_FINDINGS_JSON), reads the PR data with `gh pr view` (with the diff,
# the collaborators and the linked issues' labels for the review queue of
# CamCraftLabs#180), and builds
# the card with `review-card build` into <out-dir>/cards. The card's base is
# the merge-base, so a card shows the PR's own change to the machine output,
# not the changes that landed on main after the PR branched. A PR that moved
# since the fetch is an error, not a stale card, and a PR that is no longer
# OPEN is an error too: a recorded PR must still be waiting for the
# maintainer's word.
#
# The formula baseline of each card is the camcraft-oracle harness run at that
# card's own base commit — the same merge-base the card's outputs are taken
# against, not the remote tip of <main-ref>, which can be a different commit
# (review S1): its report (--formula-findings-base) is what the card marks
# findings against (`also at the base` / `new at this head` / `worse at this
# head`), so a finding the branch point already carries does not fail the
# card. Without that baseline the cards cannot tell the heads' findings from
# the base's, so a harness failure at a base is an error here. Every harness
# run logs to <out-dir>/work/harness-*.log.
#
# Optional cl-check step (CamCraftLabs#181): with RECORD_CLCHECK_HOST set
# (`local` or the ssh host of the docker host with the cl-check containers,
# pilot/clcheck/containers.sh), clcheck.sh runs `cl-check run --json` on the
# cases of RECORD_CLCHECK_CASES (default pilot/clcheck/cases.toml) whose
# posted program changed at the head, and the card reads the report with
# --clcheck-report. The containers read the part meshes from their own
# CamCraft clone: bring them up at the head's commit, or at one with the same
# meshes. CLCHECK_SIM=1 adds the CAMotics stock check. Without the variable,
# with no changed program of a case, or when cl-check writes no report, the
# card keeps cl-check not-run (never a pass); the log is
# <out-dir>/work/clcheck-*.log.
#
# CamCraft's own render (CamCraftLabs#183): collect.sh runs with
# COLLECT_RENDER=1, so each side gets the PNG of the simulated stock after each
# operation of every case that posted (`render_stock` of the same
# camcraft-cli), and the card gets a before/after PNG pair for each changed
# operation of each changed program (`pictures.status` = image).
# RECORD_RENDER=0 leaves the render out (the card keeps the text plots).
#
# Needs: git, cargo, gh (logged in), bash, base64. <scratch-camcraft-clone> must be a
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
render=${RECORD_RENDER:-1}
case $render in 0|1) ;; *) echo "record-set: RECORD_RENDER is 0 or 1" >&2; exit 2;; esac
export COLLECT_RENDER=$render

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

# The accounts with push access, once for the set (CamCraftLabs#180): the
# review queue counts a review and calls a PR "outside" by them. Reading them
# needs push access to <repo>; without them each card stays unread in the queue.
gh api --paginate "repos/$repo/collaborators" >"$work/collaborators.json" || {
  echo "record: the collaborators of $repo could not be read; the cards stay unread in the review queue" >&2
  rm -f "$work/collaborators.json"
}

main_sha=$(git -C "$clone" rev-parse "$main_ref")
echo "record: CamCraft main $main_sha"

# The camcraft-oracle harness runs from this repository's scratch clone of
# CamCraft (its Cargo.toml names that path); one detached checkout per ref.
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
  # State and head sha are read in one call after the fetch: read in two
  # calls, a PR that merges between them is recorded (review N2 of the delta
  # review). A recorded PR must still be waiting for the maintainer's word: a
  # PR that merged or closed left the set (#5824 and #6055 both merged on
  # 2026-12-08).
  gate=$(gh pr view "$pr" --repo "$repo" --json state,headRefOid --jq '"\(.state) \(.headRefOid)"')
  if [ -z "$gate" ]; then
    echo "record: PR $pr: gh pr view gave nothing; cannot check the PR" >&2
    exit 1
  fi
  state=${gate%% *}
  fetched=${gate##* }
  if [ "$state" != "OPEN" ]; then
    echo "record: PR $pr is $state, not OPEN: leave it and re-record the set without it" >&2
    exit 1
  fi
  # The PR data of the card and of the review queue (CamCraftLabs#180): the
  # fields that `coor digest` reads (review_card::stored::GH_FIELDS), the diff
  # for its safety word test and the labels of each linked issue (for P1 and
  # the priority). An input that cannot be read is left out: review-tui then
  # reads the PR in doubt as `coor digest` does (diff: a safety PR; issue: P1).
  # It needs a gh that knows `closingIssuesReferences` (coor digest needs the
  # same); an older gh stops here with "Unknown JSON field".
  gh pr view "$pr" --repo "$repo" --json number,title,author,createdAt,labels,headRefOid,isDraft,mergeable,body,files,statusCheckRollup,closingIssuesReferences,reviews,comments >"$work/pr-$pr.json"
  gh pr diff "$pr" --repo "$repo" >"$work/pr-$pr.diff" || rm -f "$work/pr-$pr.diff"
  : >"$work/issues-$pr.json"
  linked=$(gh pr view "$pr" --repo "$repo" --json body,closingIssuesReferences --jq '[(.closingIssuesReferences[]? | select((.repository.owner.login + "/" + .repository.name) | ascii_downcase == "neotech/camcraft") | .number), (.body | scan("(?i)(?:fix|fixes|fixed|close|closes|closed|resolve|resolves|resolved|refs):?\\s+(?:NeoTech/Camcraft)?#([0-9]+)") | .[0] | tonumber)] | unique | .[]')
  for n in $linked; do
    gh issue view "$n" --repo "$repo" --json number,labels --jq '[.]' >>"$work/issues-$pr.json" \
      || echo "record: PR $pr: issue #$n could not be read; review-tui counts it as P1" >&2
  done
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
  # The marker names the render mode too: a side collected without the
  # render is collected again when the render is asked for.
  if [ ! -f "$hdir/.recorded" ] || [ "$(cat "$hdir/.recorded")" != "$head render=$render" ]; then
    rm -rf "$hdir/renders"
    bash "$here/collect.sh" "$clone" "$head" "$cli" "$hdir"
    echo "$head render=$render" >"$hdir/.recorded"
  fi
  bdir=$work/base-$pr
  if [ ! -f "$bdir/.recorded" ] || [ "$(cat "$bdir/.recorded")" != "$base render=$render" ]; then
    rm -rf "$bdir/renders"
    bcli=$(cli_of "$base" "pr-$pr-base")
    bash "$here/collect.sh" "$clone" "$base" "$bcli" "$bdir"
    echo "$base render=$render" >"$bdir/.recorded"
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
  # The formula baseline of this card: the harness at the card's own base
  # commit — the merge-base above, the same commit the outputs are taken
  # against (review S1: not the remote tip of <main-ref>, which can be a
  # different commit). Unlike the head run this one is fatal: without it the
  # card cannot mark the head's findings, and an unmarked finding reads as
  # the PR's own.
  findings_base=$work/findings-base-$pr.json
  rm -f "$findings_base"
  if git -C "$harness" fetch --quiet "$harness_remote" "$base" \
    && git -C "$harness" checkout --quiet --detach FETCH_HEAD \
    && [ "$(git -C "$harness" rev-parse HEAD)" = "$base" ] \
    && FORMULA_FINDINGS_JSON="$findings_base" cargo test -q --manifest-path "$repo_root/harness/camcraft-oracle/Cargo.toml" >"$work/harness-base-$pr.log" 2>&1 \
    && [ -f "$findings_base" ]; then
    echo "record: PR $pr formula baseline written at $base (log: $work/harness-base-$pr.log)"
  else
    echo "record: PR $pr: the camcraft-oracle harness did not run at the base $base; without its baseline the cards cannot tell the heads' findings from the base's (log: $work/harness-base-$pr.log)" >&2
    exit 1
  fi
  # The cl-check report of this head (optional, see the top of this file).
  clc=$work/clcheck-$pr.json
  rm -f "$clc"
  if [ -n "${RECORD_CLCHECK_HOST:-}" ]; then
    clc_st=0
    bash "$here/clcheck.sh" "${RECORD_CLCHECK_CASES:-$repo_root/pilot/clcheck/cases.toml}" \
      "$work/cli-pr-$pr/src" "$bdir" "$hdir" "$RECORD_CLCHECK_HOST" "$clc" \
      >"$work/clcheck-$pr.log" 2>&1 || clc_st=$?
    case $clc_st in
      0) echo "record: PR $pr cl-check report written (log: $work/clcheck-$pr.log)" ;;
      3) echo "record: PR $pr: no changed program of a cl-check case; the card keeps cl-check not-run" ;;
      *) echo "record: PR $pr: cl-check did not run; the card keeps cl-check not-run (log: $work/clcheck-$pr.log)" >&2
         rm -f "$clc" ;;
    esac
  fi
  args=(build --pr "$pr" --head "$head" --base "$base"
        --base-dir "$bdir" --head-dir "$hdir"
        --pr-json "$work/pr-$pr.json" --issues "$work/issues-$pr.json"
        --families "$repo_root/lane/families.toml" --rules "$repo_root/rules/generated"
        --out "$out/cards")
  [ -f "$work/pr-$pr.diff" ] && args+=(--pr-diff "$work/pr-$pr.diff")
  [ -f "$work/collaborators.json" ] && args+=(--collaborators "$work/collaborators.json")
  [ -f "$findings" ] && args+=(--formula-findings "$findings")
  [ -f "$findings_base" ] && args+=(--formula-findings-base "$findings_base")
  [ -f "$clc" ] && args+=(--clcheck-report "$clc")
  (cd "$repo_root" && cargo run -q --release -p review-card -- "${args[@]}")
done
echo "record: done, cards under $out/cards"
