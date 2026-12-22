#!/bin/sh
# Makes the molds of the stored cases of `mold make` (CamCraftLabs#234, #235) and runs them under
# SolidCraft headless: for each case the mold script and the part script (mold make), the two
# halves and the drafted and scaled part as STEP (solidcraft-cli run ... --in the part's STEP),
# and their STEP reader output (.brep.json). Our own script. The cases are the CASES,
# EPOXY_CASES, PIN_CASES and SILICONE_CASES of crates/mold/tests/make_common/mod.rs.
#
# Usage: make.sh [OUT]   (default data/mold/make, the stored output that `cargo test` checks)
# Needs: target/release/mold (cargo build --release -p mold; MOLD=<path> overrides it),
# SolidCraft 0.58 (solidcraft-cli on PATH, SOLIDCRAFT=<command> overrides it;
# install-solidcraft.sh installs it on Linux) and the STEP reader, chosen like
# crates/machinability/src/reader.rs does: MACHINABILITY_READER="<python> <path>/step_to_json.py"
# for a host with OCP, or docker with tools/step-reader built (camcraftlabs-step-reader).
set -eu
cd "$(dirname "$0")/../.."
SC=${SOLIDCRAFT:-solidcraft-cli}
MOLD=${MOLD:-target/release/mold}
OUT=${1:-data/mold/make}
mkdir -p "$OUT"

version=$("$SC" --version)
case "$version" in
  *0.58.*) ;;
  *) echo "make.sh: SolidCraft 0.58 is needed, found: $version" >&2; exit 1 ;;
esac

read_step() {
  if [ -n "${MACHINABILITY_READER:-}" ]; then
    # shellcheck disable=SC2086
    $MACHINABILITY_READER - 0.1 < "$1" > "$2"
  else
    docker run --rm -i camcraftlabs-step-reader - 0.1 < "$1" > "$2"
  fi
}

# make_case NAME PART [mold make options]
make_case() {
  name=$1
  part=$2
  shift 2
  "$MOLD" make "data/mold/parts/$part.brep.json" --part-body "$part" \
    --out "$OUT/$name.mold.json" --part-out "$OUT/$name.part.json" "$@" > /dev/null
  for piece in mold part; do
    out=$OUT/$name.$piece.step
    [ "$piece" = mold ] && out=$OUT/$name.halves.step
    if ! "$SC" run "$OUT/$name.$piece.json" --in "data/mold/parts/$part.step" \
        --out "$out" --quiet; then
      echo "make.sh: SolidCraft failed on $name.$piece.json; the part's bodies:" >&2
      "$SC" eval "data/mold/parts/$part.step" >&2 || true
      exit 1
    fi
    read_step "$out" "${out%.step}.brep.json"
  done
  echo "$name done"
}

make_case clean-morgan clean --machine morgan-g100t --material pp
make_case draft-tormach draft --machine tormach --material abs --add-draft
make_case boss-pim boss --machine pim-150a --material ps
# Gravity casting molds (CamCraftLabs#235).
make_case thick-permanent thick --process gravity-permanent --material aluminium-a356
make_case thick-zamak thick --process zamak-gravity --material zamak-3
# CamCraftLabs#236: EPOXY_CASES and SILICONE_CASES of make_common.
make_case epoxy-clean clean --machine morgan-g100t --material pp --process epoxy-tooling \
  --mold-material sika-ec415
# CamCraftLabs#608: PIN_CASES of make_common, three-plate molds.
make_case pin-clean clean --machine morgan-g100t --material pp --gate pin
make_case pin-draft-2 draft --machine tormach --material abs --gate pin --cavities 2
make_case resin-boss boss --process resin-silicone --material smooth-cast-300 \
  --mold-material mold-star
# CamCraftLabs#966: the issue's cup, both ways up. The mouth-down cup in a split mold is refused
# (a loose core), so only the open mold is made for it here. make_void.rs counts the bodies.
make_case cup-up-silicone cup --process resin-silicone --material smooth-cast-300 \
  --mold-material mold-star
make_case cup-up-open cup --process resin-silicone --material smooth-cast-300 \
  --mold-material mold-star --open-mold
make_case cup-down-open cup-down --process resin-silicone --material smooth-cast-300 \
  --mold-material mold-star --open-mold
