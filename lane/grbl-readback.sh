#!/bin/sh
# Non-blocking Grbl read-back job of the nc-lint lane (CamCraftLabs#26): runs
# the validator of the Grbl simulator project `grbl-sim` (GPL; it is Grbl's own
# parser) as an external program in a throwaway Debian container and compares
# the positions it reaches, and the errors it reports, with each program (`nc-lint readback --grbl-blocks`, noise list
# pilot/grbl-noise.toml). Nothing is installed on any host; the container is
# removed at the end.
#
# usage: lane/grbl-readback.sh <camcraft-checkout> <fresh-out-dir> [<ssh-host>|-]
#
# The programs are those that lane/families.toml marks `grbl_sim = true`. Host
# `-` (the default) is the local docker; DOCKER_CONTEXT picks a docker host,
# for example a colima VM. Writes <fresh-out-dir>/sim/<path>.resp and .blocks (the
# simulator output), <fresh-out-dir>/grbl-readback.txt (all issues) and
# <fresh-out-dir>/grbl-readback.md (a summary). Exits 1 when an issue is not
# explained by the noise list.
# Environment: NC_LINT (default target/release/nc-lint).
set -eu

if [ $# -lt 2 ] || [ $# -gt 3 ]; then
  echo "usage: $0 <camcraft-checkout> <fresh-out-dir> [<ssh-host>|-]" >&2
  exit 2
fi
mkdir -p "$2/sim"
src=$(cd "$1" && pwd)
out=$(cd "$2" && pwd)
host=${3:--}
here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
nclint=${NC_LINT:-$root/target/release/nc-lint}
noise=$root/pilot/grbl-noise.toml
name=labs-nclint-grbl-sim-$$

on_host() {
  if [ "$host" = - ]; then sh -c "$1"; else ssh -o BatchMode=yes "$host" "$1"; fi
}
. "$here/interpreter-container.sh"
trap cleanup_interpreter EXIT

list=$out/grbl-sim-files.txt
"$nclint" lane "$src" --families "$here/families.toml" --list-grbl-sim > "$list"
count=$(wc -l < "$list" | tr -d ' ')
echo "grbl-sim read-back: $count programs" >&2

setup_interpreter grbl

# Programs, the file list and the run script go in on stdin; no file name is
# put into a shell command line.
(cd "$src" && tar cf - -T "$list") | on_host "docker exec -i $name tar xf - -C /w"
on_host "docker exec -i $name sh -c 'cat > /w/list.txt'" < "$list"
on_host "docker exec -i $name sh -s" < "$here/grbl-validate-run.sh" >&2
on_host "docker exec $name sh -c 'cd /w && find . \\( -name \"*.resp\" -o -name \"*.blocks\" -o -name \"*.pos\" -o -name \"*.timeout\" \\) | tar cf - -T -'" \
  | python3 "$here/extract-interpreter.py" grbl "$list" "$out/sim"

report=$out/grbl-readback.txt
: > "$report"
# `nc-lint readback` exits 1 when an issue is not explained; any other exit
# (2: a missing output file, a bad noise list) is written as an issue too.
while IFS= read -r f; do
  rc=0
  if [ -e "$out/sim/$f.timeout" ]; then
    echo "$f:?: issue harness: the Grbl validator did not finish in time" >> "$report"
    continue
  fi
  (cd "$src" && "$nclint" readback --grbl-blocks "$out/sim/$f.blocks" --noise "$noise" \
    "$f" "$out/sim/$f.resp") >> "$report" || rc=$?
  if [ "$rc" -gt 1 ]; then
    echo "$f:?: issue harness: nc-lint readback exited $rc" >> "$report"
  fi
done < "$list"
unexplained=$(grep -c ': issue ' "$report" || true)
noisy=$(grep -c ': noise\[' "$report" || true)
{
  echo "# Grbl simulator read-back (non-blocking)"
  echo
  echo "- interpreter: validator of grbl-sim (Grbl 1.1h parser; pinned commits in lane/grbl-sim-build.sh)"
  echo "- programs: $count (lane/families.toml, grbl_sim = true)"
  echo "- issues explained as dialect noise: $noisy"
  echo "- unexplained issues: $unexplained"
  echo
  echo "Unexplained issues:"
  echo
  if [ "$unexplained" -eq 0 ]; then echo "(none)"; else grep ': issue ' "$report" | sed 's/^/- /'; fi
} > "$out/grbl-readback.md"
cat "$out/grbl-readback.md"
[ "$unexplained" -eq 0 ]
