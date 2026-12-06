#!/bin/sh
# Runs INSIDE the throwaway container of lane/grbl-readback.sh (CamCraftLabs#26).
# Builds the Grbl simulator `grbl-sim` (GPL) from the public Grbl v1.1h sources
# and makes two small build-time edits that a headless run needs. Nothing here
# is linked into or copied into our crates: the simulator stays a separate
# program in its container.
#
#   1. platform_ns(): on a current gcc the double-to-uint32 conversion of the
#      clock reading is undefined and gives a constant, so the simulated time
#      never advances and the simulator never answers. The edit does the same
#      sum in 64-bit integers.
#   2. print_steps(): the simulator ends when it has read the last byte and the
#      state is idle, which can be between two blocks, before the planner has
#      run them. The edit also waits until the planner and the input buffer are
#      empty.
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

sed -i 's/timestamp = ts.tv_sec\*1e9+ts.tv_nsec;/timestamp = (uint32_t)((uint64_t)ts.tv_sec*1000000000ULL+(uint64_t)ts.tv_nsec);/' platform_LINUX.c
grep -q '1000000000ULL' platform_LINUX.c
sed -i 's/if (sim.exit == exit_REQ \&\& sys.state < STATE_HOMING ) {/if (sim.exit == exit_REQ \&\& sys.state < STATE_HOMING \&\& plan_get_current_block() == NULL \&\& serial_get_rx_buffer_count() == 0) {/' grbl_interface.c
grep -q 'serial_get_rx_buffer_count() == 0' grbl_interface.c
make FLAGS="-g -O2 -fcommon" >/dev/null 2>&1
test -x grbl_sim.exe
echo built grbl-sim "$SIM" on grbl "$GRBL"
