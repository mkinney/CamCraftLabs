#!/bin/sh
# The never-crash harness runner (CamCraftLabs#25).
#   run.sh clone [ref]   read-only clone of NeoTech/Camcraft into scratch/camcraft (shallow)
#   run.sh short         the pre-merge lane: corpus replay + 48 cases for each property (minutes)
#   run.sh long [n]      the nightly property run: n cases (default 20000) for each property
#   run.sh fuzz [secs]   the nightly fuzz run: each target for secs seconds (default 120); needs nightly + cargo-fuzz;
#                        new inputs are written to corpus/<target>/ (review them with git status)
#   run.sh keep <target> <hex> [name]   store a failing input (hex) in corpus/<target>/
# CamCraft is only read: nothing is pushed or filed there.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
cmd=${1:-short}
case "$cmd" in
clone)
  ref=${2:-main}
  if [ -d "$root/scratch/camcraft/.git" ]; then
    git -C "$root/scratch/camcraft" fetch --depth 1 origin "$ref"
    git -C "$root/scratch/camcraft" checkout --detach FETCH_HEAD
  else
    mkdir -p "$root/scratch"
    git clone --depth 1 --branch "$ref" https://github.com/NeoTech/Camcraft.git "$root/scratch/camcraft"
  fi
  git -C "$root/scratch/camcraft" log -1 --format='CamCraft %H'
  ;;
short)
  cd "$here"
  cargo test --test corpus --test props --test oracle
  ;;
long)
  cd "$here"
  PROPTEST_CASES=${2:-20000} NEVER_CRASH_LIMIT_MS=${NEVER_CRASH_LIMIT_MS:-30000} cargo test --release --test props
  ;;
one)
  # run.sh one <property test name> [cases]: a single property, release build, 5 s limit
  cd "$here"
  PROPTEST_MAX_SHRINK_ITERS=${PROPTEST_MAX_SHRINK_ITERS:-30} PROPTEST_CASES=${3:-500} NEVER_CRASH_LIMIT_MS=${NEVER_CRASH_LIMIT_MS:-5000} timeout 240 cargo test --release --test props "$2" -- --exact 2>&1 | grep -E "^test |Test failed|input hex|result:" | head -8
  ;;
fuzz)
  cd "$here/fuzz"
  secs=${2:-120}
  bad=0
  # A local run adds new inputs to corpus/<target>/ (each becomes a
  # regression test); review them with git status, or run in a scratch copy.
  for t in $(sed -n 's/^name = "\(.*\)"$/\1/p' Cargo.toml | grep -v '^never-crash-fuzz$'); do
    mkdir -p "../corpus/$t"
    # The fuzz build is several times slower than a release build: an Adaptive
    # pocket of 16 to 26 s took 95 s here (docs/never-crash.md, triage).
    # A round offset of 1e9 mm took 23 s here in region_ops.
    case "$t" in
    pocket_gen) limit=300 ;;
    region_ops) limit=120 ;;
    *) limit=30 ;;
    esac
    cargo +nightly fuzz run --sanitizer none "$t" "../corpus/$t" -- -max_total_time="$secs" -timeout="$limit" || bad=1
  done
  # every target is fuzzed even when one has a finding; fail at the end
  [ "$bad" = 0 ]
  ;;
keep)
  target=$2
  name=${4:-$(printf '%s' "$3" | cksum | cut -d' ' -f1)}
  mkdir -p "$here/corpus/$target"
  printf '%s' "$3" | xxd -r -p > "$here/corpus/$target/$name"
  echo "stored corpus/$target/$name"
  ;;
*)
  echo "usage: run.sh clone|short|long|fuzz|keep" >&2
  exit 2
  ;;
esac
