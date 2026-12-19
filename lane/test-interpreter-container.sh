#!/bin/sh
# Smoke test of isolated external interpreters using our own RS-274 straight move.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
name=labs-interpreter-smoke-$$
on_host() { sh -c "$1"; }
. "$here/interpreter-container.sh"
cleanup() { cleanup_interpreter; rm -rf "$work"; }
trap cleanup EXIT
mkdir "$work/src"
printf 'G21 G17 G90\nG0 X0 Y0 Z0\nG1 X1 F100\nM2\n' > "$work/src/part.nc"
printf 'part.nc\n' > "$work/list"
sh "$here/nc-sim-rs274.sh" "$work/src" "$work/list" "$work/rs274" -
test -s "$work/rs274/canon/part.nc.canon"
# rs274 reports interpreter errors in its output, not necessarily its exit code.
grep -q 'STRAIGHT_FEED' "$work/rs274/canon/part.nc.canon"
setup_interpreter grbl
[ "$(on_host "docker exec $name id -u")" = 65534 ]
[ "$(on_host "docker inspect -f '{{.HostConfig.NetworkMode}}' $name")" = none ]
(cd "$work/src" && tar cf - part.nc) | on_host "docker exec -i $name tar xf - -C /w"
on_host "docker exec -i $name sh -c 'cat > /w/list.txt'" < "$work/list"
on_host "docker exec -i $name sh" < "$here/grbl-validate-run.sh"
mkdir "$work/grbl"
on_host "docker exec $name sh -c 'cd /w && tar cf - part.nc.resp part.nc.blocks part.nc.pos'" \
  | python3 "$here/extract-interpreter.py" grbl "$work/list" "$work/grbl"
test -s "$work/grbl/part.nc.blocks"
