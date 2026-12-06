#!/bin/sh
# Runs INSIDE the container of lane/grbl-readback.sh, after grbl-sim-build.sh:
# streams each program listed in /w/list.txt (paths relative to /w) to the
# simulator, as a sender would, and keeps its responses and block positions.
#
# For <file> it writes <file>.resp (the response to each line: `ok` or
# `error:N`) and <file>.blocks (`x, y, z, speed` in steps at the end of each
# planner block). A file that does not finish within the time limit gets
# <file>.timeout instead.
#
# The simulator runs the 16 MHz controller tick by tick, and its clock factor
# (-t 5: five times real time) must stay small, because a larger one makes its
# 32-bit clock arithmetic overflow and the run stalls at random. A program of
# minutes would still take minutes. Two harness edits keep it
# short; neither changes a position or a response (the read-back compares end
# positions and errors, not speeds):
#   * the maximum rates and accelerations ($110-$112, $120-$122) are set to values that the step
#     interrupt (30 kHz at 250 steps/mm: 7200 mm/min) can follow, once, and the simulator keeps them in its EEPROM file;
#   * every F word outside comments is multiplied by FSCALE (default 8) in
#     the text that is sent. The files themselves are not changed.
# The program pause M0 is also removed from the sent text: Grbl holds at M0
# until a person presses cycle start, and nobody does in a headless run.
set -u
cd /w
sim=/gr/grbl/grbl-sim/grbl_sim.exe
fscale=${FSCALE:-8}

# Settings, once. \006 (Ctrl-F) tells the simulator to stop when idle.
printf '$110=3000\n$111=3000\n$112=3000\n$120=1000\n$121=1000\n$122=1000\n\006' \
  | timeout 120 "$sim" -n -t 5 -g /tmp/settings.resp -b /dev/null -s /dev/null > /dev/null 2>&1
grep -q '^ok' /tmp/settings.resp

while IFS= read -r f; do
  awk -v k="$fscale" '
    {
      out = ""; depth = 0; n = length($0); i = 1
      while (i <= n) {
        c = substr($0, i, 1)
        if (c == "(") depth++
        if (c == ")" && depth > 0) { depth--; out = out c; i++; continue }
        if (depth == 0 && (c == "F" || c == "f") && substr($0, i + 1, 1) ~ /[0-9.]/) {
          j = i + 1; num = ""
          while (j <= n && substr($0, j, 1) ~ /[0-9.]/) { num = num substr($0, j, 1); j++ }
          out = out c sprintf("%.3f", num * k); i = j; continue
        }
        out = out c; i++
      }
      print out
    }' "$f" | sed 's/\<M0\>//g' > /tmp/in.nc
  printf '\006' >> /tmp/in.nc
  if timeout "${GRBL_SIM_TIMEOUT:-600}" "$sim" -n -t 5 -g "$f.resp" -b "$f.blocks" -s /dev/null < /tmp/in.nc > /dev/null 2>&1; then
    :
  else
    : > "$f.timeout"
  fi
done < list.txt
