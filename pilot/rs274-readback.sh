#!/bin/sh
# Independent read-back: runs the LinuxCNC standalone interpreter `rs274` (GPL)
# as an external program inside a throwaway Debian container on a docker host
# reached by ssh. Nothing is installed on any host; the container is removed.
#
# usage: pilot/rs274-readback.sh <ssh-host> <camcraft-commit> > rs274-output.txt
#
# The container clones NeoTech/Camcraft at <camcraft-commit> itself (sparse:
# examples/catalog and the NC goldens), runs rs274 on each file of
# pilot/targets.tsv and prints, for each file, a line `=== <path>` and then the
# rs274 output (canonical moves and errors, in order), then `=== TIMING`
# (milliseconds per file) and `=== VERSION`. pilot/run-pilot.py reads this.
#
# Tool table: T1-T30 with diameter 0 and length 0, so that tool numbers exist
# and cutter compensation uses the programmed path (the posts under test use
# wear/control compensation with small D values).
set -eu

host=$1
commit=$2
here=$(cd "$(dirname "$0")" && pwd)
name=labs-nclint-rs274-$$

cleanup() { ssh -o BatchMode=yes "$host" "docker rm -f $name >/dev/null 2>&1" || true; }
trap cleanup EXIT

ssh -o BatchMode=yes "$host" "docker run -d --name $name debian:trixie sleep 3600 >/dev/null"
ssh -o BatchMode=yes "$host" "docker exec $name sh -c '\
  apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq \
  --no-install-recommends linuxcnc-uspace git ca-certificates >/dev/null 2>&1 && \
  git clone -q --filter=blob:none --sparse https://github.com/NeoTech/Camcraft.git /w && \
  cd /w && git checkout -q $commit && \
  git sparse-checkout set examples/catalog crates/app/tests/golden/nc'" >&2

ssh -o BatchMode=yes "$host" "docker exec -i $name sh -c '\
  cat > /w/targets.tsv; cd /w; \
  seq 1 30 | sed \"s/.*/T& P& D0 Z0/\" > tools.tbl; \
  for f in \$(grep -v ^# targets.tsv | cut -f1); do \
    s=\$(date +%s%N); rs274 -t tools.tbl -n 0 -g \$f > \$f.canon 2>&1 </dev/null; \
    e=\$(date +%s%N); echo \$f \$(( (e-s)/1000000 )) >> rs274-ms.txt; \
  done; \
  for f in \$(grep -v ^# targets.tsv | cut -f1); do echo \"=== \$f\"; cat \$f.canon; done; \
  echo \"=== TIMING\"; cat rs274-ms.txt; \
  echo \"=== VERSION\"; dpkg-query -W linuxcnc-uspace'" < "$here/targets.tsv"
