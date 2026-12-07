#!/bin/sh
# Runs INSIDE the container of lane/grbl-readback.sh, after grbl-sim-build.sh
# (CamCraftLabs#26): passes each program listed in /w/list.txt (paths relative
# to /w) through the validator of grbl-sim, which is Grbl's own parser.
#
# For <file> it writes <file>.resp (the answer to each line: `ok` or
# `error:N`) and <file>.blocks (`x, y, z, 0` in steps of 1/250 mm, one row for
# each line that moved the position). A file that does not finish within the
# time limit gets <file>.timeout instead. Nothing runs in simulated time, so
# there is no stall and no lost input: the answers are exact, line for line.
#
# The positions are the parser's own end points. Grbl cuts arcs into short
# lines inside the planner; the parser position after an arc is its end point,
# which is what the comparison needs.
set -u
cd /w
val=/gr/grbl/grbl-sim/gvalidate.exe

while IFS= read -r f; do
  # The validator reads to the end of the input; a last line without a
  # newline would be lost, so the sent text always ends with one (and a file
  # that has one gets no extra empty line, which Grbl would answer too).
  # The program pause M0 is removed from the sent text: Grbl holds at M0 until
  # a person presses cycle start, and the validator never returns. The line
  # keeps its place, so each line still gets one answer.
  { cat "$f"; [ -z "$(tail -c1 "$f")" ] || printf '\n'; } \
    | sed -E 's/(^|[^A-Za-z])M0([^0-9.]|$)/\1\2/g' > /tmp/in.nc
  if timeout "${GRBL_VALIDATE_TIMEOUT:-20}" "$val" -o "$f.resp" /tmp/in.nc > /dev/null 2> "$f.pos"; then
    :
  else
    # A non-zero exit is the validator's first error code, not a failure to run.
    [ -s "$f.resp" ] || : > "$f.timeout"
  fi
  awk '
    BEGIN { px = 0; py = 0; pz = 0 }
    $1 == "POS" {
      x = int($2 * 250 + ($2 < 0 ? -0.5 : 0.5))
      y = int($3 * 250 + ($3 < 0 ? -0.5 : 0.5))
      z = int($4 * 250 + ($4 < 0 ? -0.5 : 0.5))
      if (x != px || y != py || z != pz) { printf "%d, %d, %d, 0\n", x, y, z }
      px = x; py = y; pz = z
    }' "$f.pos" > "$f.blocks"
done < list.txt
