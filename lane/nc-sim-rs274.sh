#!/bin/sh
# rs274 half of the nc-sim lane (CamCraftLabs#46): runs the LinuxCNC standalone
# interpreter `rs274` (GPL) as an external program in a throwaway Debian
# container, once for each program of a list, and writes its output next to the
# program name. Nothing is installed on the host; the container is removed at the
# end. Same method as lane/readback.sh (CamCraftLabs#7).
#
# usage: lane/nc-sim-rs274.sh <camcraft-checkout> <list-file> <fresh-out-dir> [<ssh-host>|-]
#
# <list-file> has one path (relative to the checkout) on each line. Writes
# <fresh-out-dir>/canon/<path>.canon and <fresh-out-dir>/canon/rs274-version.txt.
# Tool table: T1-T1000 with diameter 0 and length 0, so that tool numbers exist
# and the programmed path is the cutter path (as in lane/readback.sh).
set -eu

if [ $# -lt 3 ] || [ $# -gt 4 ]; then
  echo "usage: $0 <camcraft-checkout> <list-file> <fresh-out-dir> [<ssh-host>|-]" >&2
  exit 2
fi
mkdir -p "$3/canon"
# Sentinel preserves trailing line breaks in the selected program directory.
src=$(cd -P "$1" && printf '%s/' "$PWD")
src=${src%/}
list=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
out=$(cd "$3" && pwd)
host=${4:--}
here=$(cd "$(dirname "$0")" && pwd)
name=labs-ncsim-rs274-$$

on_host() {
  if [ "$host" = - ]; then sh -c "$1"; else ssh -o BatchMode=yes "$host" "$1"; fi
}
. "$here/interpreter-container.sh"
trap cleanup_interpreter EXIT

setup_interpreter rs274

# Programs and the list go in by tar on stdin; no file name is put into a shell
# command line.
(cd "$src" && tar cf - -T "$list") | on_host "docker exec -i $name tar xf - -C /w"
on_host "docker exec -i $name sh -c 'cat > /w/list.txt'" < "$list"
on_host "docker exec $name sh -c '\
  cd /w && seq 1 1000 | sed \"s/.*/T& P& D0 Z0/\" > /w/tools.tbl && \
  while IFS= read -r f; do \
    rs274 -t /w/tools.tbl -n 0 -g \"\$f\" > \"\$f.canon\" 2>&1 </dev/null || true; \
  done < list.txt && \
  sed \"s/\$/.canon/\" list.txt > canon-list.txt && \
  dpkg-query -W linuxcnc-uspace > rs274-version.txt'"
on_host "docker exec $name sh -c 'cd /w && tar cf - -T canon-list.txt rs274-version.txt'" \
  | python3 "$here/extract-interpreter.py" rs274 "$list" "$out/canon"
echo "rs274: $(wc -l < "$list" | tr -d ' ') programs" >&2
