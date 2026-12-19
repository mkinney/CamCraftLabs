---
issue: 22
summary: "cl-check 3+2 and indexed 4th axis, first slice: each tool axis checked as 3-axis work in its tool frame, rotary axes and chain order from the project machine, posted axis compared with the CL axis; lathe, oracle run and report wiring left"
---

## CamCraftLabs#22 - cl-check: 3+2 and indexed 4th axis (first slice; the lathe is not done)

### Each tool axis is checked as 3-axis work in its own frame

**Decided.** Moves are grouped by tool axis. For each group, `cl-check` turns the moves into the tool frame (a rotation that takes the axis to +Z, `index::frame`) and passes the same rotation to `ocl_drop.py` (`--frame=`), which turns the part mesh. The drop-cutter check, the findings and the stats then run unchanged; the per-group stats are merged. A 3-axis case is one group with no rotation, so its numbers do not change.

**Why.** It is the method the issue names, and a round cutter only cares about its own axis, so the axis is all the frame needs (the spin about the axis is free). The tool-frame Z of a pocket floor is its distance along the tool axis, which is the number in the catalog README (13 mm), so `floor_z` in the case data reads straight off it.

**Dropped.** Rotating the posted points by the A and B angles directly: it needs the kinematics twice (NC and CL) and the CL moves already carry the axis. Teaching OpenCAMLib a tilted cutter: it has none. Keeping one oracle call with several meshes: one mesh and one call for each axis is simpler.

**Cost to change.** `index::groups` and the `--frame` argument are the only places that know about it. Arcs with a tilted axis are refused by both readers (an XY arc is not a circle in the tool frame); a case with a tilted helical or arc move needs a plane-aware sampler.

### The rotary axes and their order come from the machine in the project

**Decided.** `index::rotary_from_camproj` reads the rotary axes of the project's machine (letter, axis vector, `chain_order`, `turns_part`). The tool axis is the machine +Z turned by the last axis in the chain first and the first axis last (A about X over B about Y gives Rx(A) Ry(B) Z). A machine whose rotary axes turn the part (`turns_part`) is refused.

**Why.** The order is not a convention to guess. The first version used the other order (Ry(B) Rx(A)), and it agreed with the README's "A30 B30" and with the front and back pockets, but not with the tilted pocket in the posted program, which posts A33.69 B25.659 for the same CL axis (0.433, -0.5, 0.75). Only Rx(A) Ry(B) gives that axis from those angles. A test now pins both facts. The README's A30 B30 is the CAM input; the post solves the machine angles.

**Dropped.** Hard-coding A about X, B about Y. Table-type (part-turning) machines: no catalog case and no verified sign convention yet.

**Cost to change.** Table-type machines need `tool_axis` to use the inverse rotation, and a case that proves the sign.

### A rotary word turns the head, and the move that turns it has an unknown start

**Decided.** The NC reader (`read_indexed`) sets the tool axis from the rotary words. The first move after the head turned (in the same block, or after a block with only rotary words, such as `G00 A0.`) has an unknown start, as after G28, so it is not sampled. Rotary words are ignored when no rotary axes are given (3-axis cases read as before).

**Why.** The control picks the way from the old pose to the new one (TCP is on, so XYZ are part-frame positions at the end, not along a straight line during the turn). Sampling a straight line there would be a guess. The retract rapids that follow are checked in their own frame.

**Dropped.** Treating the turn as a straight rapid in the new frame (a false gouge or a false pass). A separate "turn collision" check: not in this slice.

### The posted axis is compared with CamCraft's CL axis (`index::axis_mismatches`)

**Decided.** The first CL move of each operation gives its axis (CamCraft's own `axis` field). A feed move whose posted axis differs by more than a tolerance is a mismatch, reported at the NC line of the block that turned the head. Rapids are not compared: the head goes back to A0 between operations.

**Why.** It needs no oracle, it runs in CI-sized time, and it catches "a wrong index angle" at the line that holds the word: with A90 posted as A80 the mismatch is 10 degrees at that line (tested against the real catalog program). On the real program the three operations agree to 0.01 degrees, and the NC and CL feed moves agree to 0.002 mm (test `nc_and_cl_agree_on_axes_and_feed_points`).

**Dropped.** Relying on the drop-cutter alone for the wrong angle: it would report the gouge on the cutting lines, not the line with the index word.

**Cost to change.** It is a library function with tests; it is not yet in the CLI report or in the shared finding form (see "Not done" in the PR).

### Tests that need CamCraft files skip themselves in CI

**Decided.** `tests/indexed_catalog.rs` reads the catalog case from the directory in `CAMCRAFT_CHECKOUT` and returns at once when it is not set. The unit tests (rotation, grouping, rotary words, axis mismatch) need no files and run in CI.

**Why.** AGENTS.md keeps CamCraft read-only and out of this repository; CI has no checkout. The files were read with `git show upstream/main:<path>`, so no checkout's HEAD moved.

**Dropped.** Committing the catalog files here (copies of another repository's files).

### Not done in this slice

The lathe 2D check, the OpenCAMLib run of the indexed case, the seeded gouge in the rotated frame, and the CLI and report wiring of the axis check. See the PR body.
