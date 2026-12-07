#!/bin/sh
# Runs INSIDE the throwaway container of lane/grbl-readback.sh (CamCraftLabs#26).
# Builds the validator `gvalidate.exe` of the Grbl simulator project `grbl-sim`
# (GPL) from the public Grbl v1.1h sources. The validator links Grbl's own
# G-code parser and answers each line as Grbl does (`ok` or `error:N`), with no
# serial port and no clock. Nothing here is linked into or copied into our
# crates: the program stays a separate program in its container.
#
# Three small build-time edits (sed lines; no patch text is kept):
#   1. The validator stops at the first error. The edit lets it go on, so that
#      every line gets its answer.
#   2. The validator sets no state, so a dwell, a program end or a spindle
#      change waits for a planner that never runs. The edit puts Grbl in its
#      own check mode (`$C`): the parser runs every line and plans no motion.
#   3. After each answer the validator prints the parser's position (mm, machine
#      coordinates) on stderr as `POS x y z`. lane/grbl-validate-run.sh turns
#      these into the positions that the comparison reads.
# The build also needs `-fcommon` (duplicate definitions on a current gcc).
#
# Pinned sources (full commit ids): Grbl 1.1h and grbl-sim master of 2019.
set -eu
GRBL=bfb67f0c7963fe3ce4aaf8a97f9009ea5a8db36e
SIM=9bdd1654c7eb6cacf03e35340b38c962bcebe013

git clone -q https://github.com/gnea/grbl.git /gr
git -C /gr checkout -q "$GRBL"
git clone -q https://github.com/grbl/grbl-sim.git /gr/grbl/grbl-sim
git -C /gr/grbl/grbl-sim checkout -q "$SIM"
cd /gr/grbl/grbl-sim

grep -q 'orig_report_status_message(status_code);' validator.c
sed -i 's|orig_report_status_message(status_code);|orig_report_status_message(status_code); fprintf(stderr, "POS %.6f %.6f %.6f\\n", gc_state.position[0], gc_state.position[1], gc_state.position[2]);|' validator.c
grep -q 'POS %.6f' validator.c
sed -i '/exit_code = status_code;/{n;s/sys.abort = 1;//;}' validator.c
if sed -n '/exit_code = status_code;/{n;p;}' validator.c | grep -q abort; then
  echo "the abort edit did not apply" >&2
  exit 1
fi
grep -q '^  protocol_main_loop();' validator.c
sed -i 's|^  protocol_main_loop();|  sys.state = STATE_CHECK_MODE; protocol_main_loop();|' validator.c
grep -q 'sys.state = STATE_CHECK_MODE' validator.c
make FLAGS="-g -O2 -fcommon" gvalidate 2>&1 | tail -n 20
test -x gvalidate.exe
echo built gvalidate "$SIM" on grbl "$GRBL"
