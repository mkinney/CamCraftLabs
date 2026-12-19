---
issue: 129
summary: "cl-check indexed on a part-turning 4th axis: the public `multiaxis/wrapped` case with its frame stated in the case file and proved against posted and CL data; one table axis accepted, mixed, two-table and Z-axis tables refused; turning feeds counted, not drop-cutter sampled (the multi-axis lane checks them); per-block posted/CL pose comparison at the line of the rotary word; pinned clean baseline and wrong-angle plus rotated-gouge seeds in the indexed lane"
---

## CamCraftLabs#129 - cl-check indexed: table-type part-turning 4th axis

### The catalog case and its kinematics

**Decided.** The public case for a part-turning 4th axis is CamCraft's `examples/catalog/multiaxis/wrapped` at the pinned commit `bd6c63e61c8f56f9f9a2bfff4d67046f072c57c1`. Its project machine (Tormach 770MX + microARC 4) has one rotary axis, `A` about `[1, 0, 0]`, with `turns_part: true`. A program point is a machine position: the part-frame tool tip is the posted X Y Z turned by `+A` about the A axis through the program origin, and the part-frame tool axis is `+Z` turned the same way. This is CamCraft's `tool_rh` sense, the sense that `camcraft-clcheck`'s `Kinematics::pose` uses for a table rotary.

**Why.** The sign and frame are taken from posted and catalog data, not from the axis name. The post writes the frame into the program: "4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE". The table-table proof of CamCraftLabs#23 (`the_table_table_sign_is_proved_against_the_posted_program`) pairs every CL feed move of this project with a posted waypoint in this frame, within 0.005 mm and 0.001 of the axis, and fails with tool centre point control assumed. The new `table_catalog` test checks the same thing again through this reader. Every CL feed pose of all three operations has a posted block in this frame. The other frame leaves CL moves with no posted block. The case is the only posted part-turning program in the public catalog. CamCraft's `.camproj` does not record the pivot or the controller frame, so the case file states them (`rtcp = false`, `table_pivot = [0, 0, 0]`). This is the same statement that `pilot/clcheck/multiaxis/catalog.toml` makes for the same case.

**Dropped.** Inferring the rotation from the letter `A`: the issue forbids it, and the project gives the axis vector. Reading the pivot from the machine's `nose_to_axis`/`axis_to_table`: those place the table on the machine, not the program origin. Accepting `rtcp = true` for a table: no catalog program verifies that frame, and a guessed frame could hide a fault.

**Cost to change.** A new pinned commit needs the reader and the comparison tests run again. A machine whose table axis is not on the program origin needs only a different `table_pivot`. A tool-centre-point table program needs a posted catalog case first; until then it is refused.

### What the indexed reader accepts and refuses

**Decided.** `index::rotary_from_camproj` accepts a tool-turning chain, as before (CamCraftLabs#22), or exactly one part-turning axis whose frame the case states. It refuses:

- a chain that mixes part-turning and tool-turning axes;
- two or more part-turning axes (table-table, the multi-axis check's domain);
- a part-turning axis along Z, which never changes the tool axis, so its angle cannot be checked against the CL axis;
- a part-turning axis with no `table_pivot`, and a `table_pivot` with no such axis.

The case file refuses `rtcp`/`table_pivot` unless both are stated, with `rtcp = false` and `indexed = true`.

On a table, the NC reader turns each end of a move by its own angle:

- A feed block that keeps A gives a straight `Feed` in the part frame. The drop-cutter check runs on it in its tool frame.
- A feed block that changes A (including a full 360-degree ring, where the axis ends where it started) is `Simultaneous`. It is not sampled, because its part-frame path is not a line.
- A rapid that changes A has an unknown path. A block with only an A word is such a rapid, because it moves the part under the tool.
- An arc that turns A is refused. An arc is accepted only with the tool axis along +Z, as before.

CL moves whose axis differs from the move before them are `Simultaneous` too. Report stats name the count in a new `simultaneous_moves` field and in a text line.

**Why.** Drop-cutter is a fixed-axis test. Sampling a turning move as a line would place the tool where it never goes. Rotating each sample into its own frame would need one oracle mesh per sample. The multi-axis lane of CamCraftLabs#23/#95 already checks every interpolated pose of the posted wrapped program for gouge and collision with the part mesh. The issue asks to avoid duplicating that work. Counting the turning moves in the report keeps them visible. The two lanes together check every block.

**Dropped.** Approximating turning moves by constant-angle pieces in the drop-cutter oracle: one mesh rotation per piece, and an error of up to the piece angle times the radius. Treating the whole wrapped program as a refusal: 343 posted feed blocks hold A still and are real indexed work. Rapids that turn A sampled as machine-straight lines: that is a control choice, and the reader already leaves the turning rapid's start unknown for the tilt-head.

**Cost to change.** Adding the turning moves to this lane needs a per-sample frame in `ocl_drop.py`, which is a different oracle interface. Dropping the refusals needs a verified catalog case for each layout.

### Posted/CL axis comparison for a table

**Decided.** `table::axis_mismatches` works per operation:

1. It pairs each CL feed move, in order, with the first later posted feed block that reaches the same part-frame tip (within 0.005 mm) with the same axis (within `axis_degrees`, 0.01 degrees). A CL move with no pair does not move the search on.
2. For each posted feed block left without a pair, it looks for an unpaired CL move between the neighbouring pairs that ends at the same machine position. If it finds one, that is the block's CL move, and the two axes must agree.
3. Otherwise the block is one the post added between two CL moves. Its axis must lie on the turn between its paired neighbours. The excess is reported in degrees.
4. One finding (`Kind::AxisMismatch`, rule `CLCHECK-AXIS-MISMATCH`) covers the run of blocks that started from the same rotary word. Its line is the block that holds the word, and its `count` is the number of feed blocks in the run.
5. CL feed moves that no posted block reaches are a report error, "no posted block with their pose". They are never dropped without a report.

The tilt-head comparison of CamCraftLabs#22 is unchanged, apart from computing `count` in `index::axis_mismatches`.

**Why.** On a table the CL axis changes inside each operation, so the tilt-head rule (one CL axis per operation) does not apply. The post adds blocks between CL moves (more than 20 on an end-face pass of the wrapped case), so the pairing is in order and has no fixed window: a 4-block window failed the clean program. Matching on machine position finds the CL move of a block whose only fault is its rotary word. That gives the exact angle error: 10 degrees for the 10-degree seed. The part is a solid of revolution, so a wrong index angle does not change any drop-cutter result. Only this comparison can see it.

**Dropped.** Matching posted and CL moves one to one: the counts differ (2 767 posted and 1 389 CL feed moves in `Wrap rough`). Matching on machine position alone: a ring pass repeats the same X Y Z at every angle. A fixed search window: it is too small for some passes and too large for others. Reporting a missing CL pose as a new finding kind: the shared finding schema stays unchanged, and an error stops the lane just as visibly.

**Cost to change.** Low. The comparison is one module with unit tests and catalog tests. A different post that adds blocks off the turn between CL moves would show as findings, and the rule would need data from that post.

### The clean table baseline and the seeds

**Decided.** The clean wrapped run has no finding on either path. The deepest sample is 0.0056 mm below the drop-cutter Z, inside the 0.010 mm tolerance. That empty, reviewed list is pinned in `pilot/clcheck/table-known-findings.json` and checked by the same `indexed-triage.jq` as the tilt-head case. The lane also requires exact NC feed and simultaneous counts and no axis mismatch. Two seeds come from `seed-faults.py`:

- `table-wrong-angle` posts the Wrap finish index word at NC line 3241 as A28.826 instead of A38.826. The lane requires that the only finding is one axis mismatch: line 3241, `Wrap finish`, 4 feed blocks, 10 degrees (+/-0.01, the axis tolerance, because the posted A has 3 decimals; measured 9.9996), at its recorded point, with no error.
- `table-rotated-gouge` posts the Wrap finish pass block at NC line 3268 0.5 mm closer to the A axis (Z9.499 instead of Z9.999 at A29.636). The lane requires exactly two findings: the gouge at line 3268 (0.5001 mm, 4 samples, at its recorded point) and the block back out of it at line 3269 (0.4287 mm). Both are past the operation's 0.2 mm tolerance. It also requires the posted/CL error for that one CL move (Wrap finish CL move 20).
- In every output format, turning moves that were not sampled are named in a `cl-check: note:` line on stderr, and in `simultaneous_moves` in the JSON. The lane checks the note for the clean case.

The lane is the existing `cl-check indexed lane` workflow, with the wrapped files added to its sparse checkout and its timeout raised to 60 minutes.

**Why.** The issue asks for a pinned, reviewed clean baseline with zero untriaged findings, and for seeds caught at their NC lines. The baseline entries and their review are in `pilot/clcheck/results/table-catalog.txt`. Reusing the tilt-head triage script keeps one exact-match rule for both indexed baselines.

**Dropped.** A separate workflow: the oracle container, the pinned commit and the seed generator are already in the indexed lane. A larger global gouge tolerance for the 0.2 mm `rotary_parallel` operation: the operation tolerance already applies per operation.

**Cost to change.** A new CamCraft commit, oracle version or mesh needs a new pinned run and a reviewed baseline diff. The seed line numbers are those of `bd6c63e` and are checked by `seed-faults.py` before it edits.
