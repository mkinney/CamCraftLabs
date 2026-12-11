#!/usr/bin/env bash
# The real run of CamCraftLabs#184 in one command: for each PR, the cl-check
# containers come up at the PR's head, record-set.sh records its card with the
# render and the cl-check step on, and the containers go down again; then the
# cards are copied into tests/fixtures/real-run and held to the `accept` test
# of tests/real_run.rs. Our own script; it only calls the repository's
# pilot/clcheck/containers.sh, crates/review-card/scripts/record-set.sh, gh and
# cargo.
#
#   record-real-run.sh <docker-host|-> <scratch-camcraft-clone> <out-dir> <pr> [<pr>...]
#
# <docker-host> is the ssh host of the docker host, or `-` for the local docker
# (as in containers.sh). The PRs are NeoTech/Camcraft PRs, recorded against
# `origin/main` of the scratch clone.
#
# - Each PR must still be OPEN; the containers come up at its head (the cases
#   read their part meshes from the containers' own clone).
# - The container names are fixed (containers.sh, the [harness] table of
#   pilot/clcheck/cases.toml). When another run has containers by those names,
#   this stops before it starts anything, so it never takes another run's
#   containers down. With REAL_RUN_SUFFIX=<s> the names are
#   labs-clcheck-ocl<s> and labs-clcheck-cam<s> (volume labs-clcheck-w<s>),
#   and the cases file is a copy under <out-dir>/work that names them.
# - <out-dir>/cards/pr-N is removed before PR N is recorded, and a card
#   already in the fixture folder at the same head is replaced.
# - The containers it brought up go down when it ends, also on an error.
# - A PR whose cl-check did not write a report stops the run: its card would
#   keep cl-check `not-run`, which the test refuses.
# - A PR whose card is not at the head the containers came up at (pushed
#   during the run) stops the run.
# - Only this run's cards (pr-N/<head>) are copied, and the test then fails
#   on an empty set (REAL_RUN_REQUIRE_CARDS=1).
#
# What it leaves to a person: the look in kitty, WezTerm and iTerm2 (README of
# tests/fixtures/real-run), and the commit.
#
# WARNING: record-set.sh builds and runs code from every PR head. Run this
# only in a sandbox (see record-set.sh).
#
# For the tests: REAL_RUN_CONTAINERS, REAL_RUN_RECORD and REAL_RUN_FIXTURES
# replace the containers script, the record script and the fixture folder.
set -euo pipefail
if [ $# -lt 4 ]; then
  echo "usage: record-real-run.sh <docker-host|-> <scratch-camcraft-clone> <out-dir> <pr> [<pr>...]" >&2
  exit 2
fi
dhost=$1 clone=$2 out=$3
shift 3
for pr in "$@"; do
  case $pr in ''|*[!0-9]*) echo "real-run: $pr is not a PR number" >&2; exit 2;; esac
done
here=$(cd "$(dirname "$0")" && pwd)
repo_root=$(cd "$here/../../.." && pwd)
containers=${REAL_RUN_CONTAINERS:-$repo_root/pilot/clcheck/containers.sh}
record=${REAL_RUN_RECORD:-$repo_root/crates/review-card/scripts/record-set.sh}
fixtures=${REAL_RUN_FIXTURES:-$here/../tests/fixtures/real-run}
repo=NeoTech/Camcraft
# REAL_RUN_SUFFIX (a-z, 0-9, -) gives this run containers of its own
# (containers.sh CLCHECK_SUFFIX) and a cases file that names them, so it can
# run beside another run's set on the same docker host.
sfx=${REAL_RUN_SUFFIX:-}
case $sfx in
  # Listed letters: a range like a-z matches capitals in some locales.
  *[!abcdefghijklmnopqrstuvwxyz0123456789-]*) echo "real-run: REAL_RUN_SUFFIX may only have a-z, 0-9 and -" >&2; exit 2;;
esac
names="labs-clcheck-ocl$sfx labs-clcheck-cam$sfx"

if [ "$dhost" = "-" ]; then
  clhost=local
  r() { sh -c "$1"; }
else
  clhost=$dhost
  r() { ssh -o BatchMode=yes "$dhost" "$1"; }
fi

existing=$(r "docker ps -a --format '{{.Names}}'") || {
  echo "real-run: docker on $dhost did not answer" >&2
  exit 1
}
for n in $names; do
  if printf '%s\n' "$existing" | grep -qx "$n"; then
    echo "real-run: a container named $n is already on $dhost (another run?); wait for it, see the README" >&2
    exit 1
  fi
done

mkdir -p "$out/work"
if [ -n "$sfx" ]; then
  export CLCHECK_SUFFIX=$sfx
  cases_in=${RECORD_CLCHECK_CASES:-$repo_root/pilot/clcheck/cases.toml}
  cases=$out/work/cases$sfx.toml
  sed -e "s/^ocl_container = \"labs-clcheck-ocl\"\$/ocl_container = \"labs-clcheck-ocl$sfx\"/" \
      -e "s/^cam_container = \"labs-clcheck-cam\"\$/cam_container = \"labs-clcheck-cam$sfx\"/" \
      "$cases_in" >"$cases"
  if ! grep -qx "ocl_container = \"labs-clcheck-ocl$sfx\"" "$cases" \
    || ! grep -qx "cam_container = \"labs-clcheck-cam$sfx\"" "$cases"; then
    echo "real-run: $cases_in does not name the containers labs-clcheck-ocl and labs-clcheck-cam in [harness]; cannot point it at $names" >&2
    exit 1
  fi
  export RECORD_CLCHECK_CASES=$cases
fi

up=0
down() {
  if [ "$up" = 1 ]; then
    sh "$containers" down "$dhost" || true
    up=0
  fi
}
trap down EXIT

recorded=
for pr in "$@"; do
  gate=$(gh pr view "$pr" --repo "$repo" --json state,headRefOid --jq '"\(.state) \(.headRefOid)"')
  state=${gate%% *}
  head=${gate##* }
  if [ "$state" != "OPEN" ]; then
    echo "real-run: PR $pr is ${state:-unknown}, not OPEN: leave it out" >&2
    exit 1
  fi
  case $head in ''|*[!0-9a-f]*) echo "real-run: PR $pr: no head commit from gh" >&2; exit 1;; esac
  down
  up=1
  echo "real-run: PR $pr: containers up at $head"
  sh "$containers" up "$dhost" "$head"
  log=$out/work/real-run-$pr.log
  # An earlier run's card of this PR must not stand in for this run's.
  rm -rf "$out/cards/pr-$pr"
  RECORD_CLCHECK_HOST=$clhost bash "$record" "$clone" origin origin/main "$out" "$pr" 2>&1 | tee "$log"
  if ! grep -q "record: PR $pr cl-check report written" "$log"; then
    echo "real-run: PR $pr: cl-check wrote no report; its card would keep cl-check not-run (log: $log)" >&2
    exit 1
  fi
  # The card must be of the head the containers came up at: a PR pushed in
  # between would pair a new card with cl-check on the old head's meshes.
  if [ ! -f "$out/cards/pr-$pr/$head/card.json" ]; then
    echo "real-run: PR $pr: no card at $head, the head the containers used (pushed during the run?); record it again" >&2
    exit 1
  fi
  recorded="$recorded pr-$pr/$head"
done
down

# Only this run's cards go in: never a stale card from an earlier run into
# the same <out-dir>.
# A card copied before at the same head is replaced, not merged into: a file
# the earlier copy had and this run did not write must not be committed.
copied=0 done_list=" "
for c in $recorded; do
  # The same PR named twice is one card.
  case $done_list in *" $c "*) continue;; esac
  done_list="$done_list$c "
  rm -rf "${fixtures:?}/$c"
  mkdir -p "$fixtures/${c%/*}"
  cp -R "$out/cards/$c" "$fixtures/${c%/*}/"
  copied=$((copied + 1))
done
echo "real-run: $copied card(s) copied to $fixtures"
(cd "$repo_root" && REAL_RUN_REQUIRE_CARDS=1 cargo test -q -p review-tui --test real_run -- --nocapture every_committed_real_run_card_is_accepted)
echo "real-run: done. Look at the cards in $fixtures in kitty, WezTerm and iTerm2 (README there), then commit them."
