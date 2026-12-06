#!/bin/sh
# Non-blocking read-back job of the nc-lint lane (CamCraftLabs#7): runs the
# LinuxCNC standalone interpreter `rs274` (GPL) as an external program in a
# throwaway Debian container and compares its moves with each program
# (`nc-lint readback`, noise list pilot/rs274-noise.toml). Nothing is installed
# on any host; the container is removed at the end.
#
# usage: lane/readback.sh <camcraft-checkout> <out-dir> [<ssh-host>|-]
#
# The programs are those that lane/families.toml marks `readback = true`
# (probing and 5-axis programs are left out). They are copied into the
# container with tar, so the docker host may be this machine (`-`, the
# default) or one reached by ssh. Writes <out-dir>/canon/<path>.canon (rs274
# output), <out-dir>/readback.txt (all issues) and <out-dir>/readback.md (a
# summary). Exits 1 when an issue is not explained by the noise list.
#
# Tool table: T1-T30 with diameter 0 and length 0, so that tool numbers exist
# and cutter compensation uses the programmed path (the pilot found this).
# Environment: NC_LINT (default target/release/nc-lint).
set -eu

if [ $# -lt 2 ] || [ $# -gt 3 ]; then
  echo "usage: $0 <camcraft-checkout> <out-dir> [<ssh-host>|-]" >&2
  exit 2
fi
mkdir -p "$2/canon"
src=$(cd "$1" && pwd)
out=$(cd "$2" && pwd)
host=${3:--}
here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
nclint=${NC_LINT:-$root/target/release/nc-lint}
noise=$root/pilot/rs274-noise.toml
name=labs-nclint-lane-rs274-$$

on_host() {
  if [ "$host" = - ]; then sh -c "$1"; else ssh -o BatchMode=yes "$host" "$1"; fi
}
cleanup() { on_host "docker rm -f $name >/dev/null 2>&1" || true; }
trap cleanup EXIT

list=$out/readback-files.txt
"$nclint" lane "$src" --families "$here/families.toml" --list-readback > "$list"
count=$(wc -l < "$list" | tr -d ' ')
echo "read-back: $count programs" >&2

on_host "docker run -d --name $name debian:trixie sleep 3600 >/dev/null"
on_host "docker exec $name sh -c 'apt-get update -qq && \
  DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
  linuxcnc-uspace >/dev/null 2>&1 && mkdir -p /w'" >&2

# Programs and the file list go in by tar on stdin; no file name is put into
# a shell command line.
(cd "$src" && tar cf - -T "$list") | on_host "docker exec -i $name tar xf - -C /w"
on_host "docker exec -i $name sh -c 'cat > /w/list.txt'" < "$list"
on_host "docker exec $name sh -c '\
  cd /w && seq 1 30 | sed \"s/.*/T& P& D0 Z0/\" > /tools.tbl && \
  while IFS= read -r f; do \
    rs274 -t /tools.tbl -n 0 -g \"\$f\" > \"\$f.canon\" 2>&1 </dev/null || true; \
  done < list.txt && \
  sed \"s/\$/.canon/\" list.txt > canon-list.txt && \
  dpkg-query -W linuxcnc-uspace > rs274-version.txt'"
on_host "docker exec $name sh -c 'cd /w && tar cf - -T canon-list.txt rs274-version.txt'" \
  | tar xf - -C "$out/canon"

report=$out/readback.txt
: > "$report"
# `nc-lint readback` exits 1 when an issue is not explained: such issues are
# counted from its output below. Any other failure (exit 2: a missing canon
# file, a bad noise list) is written as an unexplained issue too.
while IFS= read -r f; do
  rc=0
  (cd "$src" && "$nclint" readback --noise "$noise" "$f" "$out/canon/$f.canon") >> "$report" || rc=$?
  if [ "$rc" -gt 1 ]; then
    echo "$f:?: issue harness: nc-lint readback exited $rc" >> "$report"
  fi
done < "$list"
unexplained=$(grep -c ': issue ' "$report" || true)
noisy=$(grep -c ': noise\[' "$report" || true)
{
  echo "# rs274 read-back (non-blocking)"
  echo
  echo "- interpreter: $(cat "$out/canon/rs274-version.txt")"
  echo "- programs: $count (lane/families.toml, readback = true)"
  echo "- issues explained as dialect noise: $noisy"
  echo "- unexplained issues: $unexplained"
  echo
  echo "Unexplained issues:"
  echo
  grep ': issue ' "$report" | sed 's/^/- /' || echo "(none)"
} > "$out/readback.md"
cat "$out/readback.md"
[ "$unexplained" -eq 0 ]
