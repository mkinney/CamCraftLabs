#!/bin/sh
# Independent read-back: runs the LinuxCNC standalone interpreter `rs274` (GPL)
# as an external program inside a throwaway Debian container on a docker host
# reached by ssh. Nothing is installed on any host; the container is removed.
#
# usage: pilot/rs274-readback.sh <ssh-host> <camcraft-commit> [<targets.tsv>] > rs274-output.txt
#
# <targets.tsv> defaults to pilot/targets.tsv (pilot/controls/targets.tsv for
# the PathPilot and LinuxCNC rule sets).
# <ssh-host> `-` uses the local docker (for a run on the docker host itself).
# <camcraft-commit> is a hex commit id; nothing else is accepted, because it
# goes into a shell command on the docker host.
#
# The container clones NeoTech/Camcraft at <camcraft-commit> itself (sparse:
# examples/catalog, the NC goldens and the tester kits), runs rs274 on each
# file of the target list and prints, for each file, a line `=== <path>` and then the
# rs274 output (canonical moves and errors, in order), then `=== TIMING`
# (milliseconds per file) and `=== VERSION`. pilot/run-pilot.py reads this.
#
# Tool table: T1-T1000 with diameter 0 and length 0, so that tool numbers
# exist and cutter compensation uses the programmed path (the posts under test
# use wear/control compensation with small D values). 1000 is the highest
# PathPilot mill tool number; T1-T30 missed the Tormach probe (T99) and T255.
set -eu

if [ $# -ne 2 ] && [ $# -ne 3 ]; then
  echo "usage: $0 <ssh-host|-> <camcraft-commit> [<targets.tsv>]" >&2
  exit 2
fi
host=$1
commit=$2
case $commit in
  '' | *[!0-9a-f]*)
    echo "camcraft-commit must be a hex commit id: $commit" >&2
    exit 2
    ;;
esac
here=$(cd "$(dirname "$0")" && pwd)
targets=${3:-$here/targets.tsv}
name=labs-nclint-rs274-$$

# Runs a shell command on the docker host: by ssh, or here for host `-`.
on_host() {
  if [ "$host" = - ]; then sh -c "$1"; else ssh -o BatchMode=yes "$host" "$1"; fi
}
cleanup() { on_host "docker rm -f $name >/dev/null 2>&1" || true; }
trap cleanup EXIT

on_host "docker run -d --name $name debian:trixie sleep 3600 >/dev/null"
on_host "docker exec $name sh -c '\
  apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq \
  --no-install-recommends linuxcnc-uspace git ca-certificates >/dev/null 2>&1 && \
  git clone -q --filter=blob:none --sparse https://github.com/NeoTech/Camcraft.git /w && \
  cd /w && git checkout -q \"$commit\" && \
  git sparse-checkout set examples/catalog crates/app/tests/golden/nc \
    crates/post/tests/golden crates/post/tests/recorded/golden docs/tester-kits'" >&2

on_host "docker exec -i $name sh -c '\
  cat > /w/targets.tsv; cd /w; \
  seq 1 1000 | sed \"s/.*/T& P& D0 Z0/\" > tools.tbl; \
  for f in \$(grep -v ^# targets.tsv | cut -f1); do \
    s=\$(date +%s%N); rs274 -t tools.tbl -n 0 -g \$f > \$f.canon 2>&1 </dev/null; \
    e=\$(date +%s%N); echo \$f \$(( (e-s)/1000000 )) >> rs274-ms.txt; \
  done; \
  for f in \$(grep -v ^# targets.tsv | cut -f1); do echo \"=== \$f\"; cat \$f.canon; done; \
  echo \"=== TIMING\"; cat rs274-ms.txt; \
  echo \"=== VERSION\"; dpkg-query -W linuxcnc-uspace'" < "$targets"
