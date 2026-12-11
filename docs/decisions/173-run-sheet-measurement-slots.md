## CamCraftLabs#173 - the run sheet's blank records cover the features the program headers name

Refs CamCraftLabs#173, #172, #99. The run sheet is what the owner follows at the machine;
a blank record without a slot for a feature the header names is a request that goes
unrecorded.

**Decided.** Every feature a program header's `(RECORD - ...)` line names has a slot in
the blank records of `lane/nc-sim-machine/RUN-SHEET.md`: the DRO reading at the far end or
the top for the travel programs (02 to 04), the tool change prompt text for program 01 (in
`notes`, the only text field), the wall for program 10, and the pocket centre X and Y for
program 11. The nominals come from the headers' own geometry, not from a new source: the
travel readings 3.0000, 2.5000 and 3.0000 in (each header's WATCH line), the centre 0.750
in per axis (the 0.8 in pocket centred in the 1.5 in stock), and the wall 0.300 in per
side ((1.5 - 0.9) / 2, the 0.9 in pocket centred in the 1.5 in stock). The program headers
and the G-code are not changed.

**Why.** CamCraftLabs#173 step 7 asks the owner to "measure the features that the program
header names", and CamCraftLabs#172 says each header "tells the operator what to record".
The review of PR #196 raised the missing slots twice ("NIT: some measurements asked for in
the program headers have no slot in the run sheet's blank records", naming programs 10 and
11), and they stayed open. The same gap covers the travel readings (programmes 02 to 04,
whose sample record for 02 already carries the DRO measurement) and the prompt text
(programme 01), so this closes the whole class, not only the two examples. The record
format takes any measurement, so the slots need no code change; the test in
`crates/nc-sim/tests/run_records.rs` fills every blank and requires it to validate.

**Dropped.** Cutting "wall" and "centre X and Y" from the program headers instead: the
headers are the request list (#172), and both features are measurable. A test that
matches the header text against the slot names: the RECORD lines are free text and such a
match would be brittle; the blank parse-and-fill test keeps the sheet honest instead.
Another reading of "wall": the wall thickness between the pocket and the stock edge is the
only reading distinct from pocket X, pocket Y and depth that a caliper measures as one
number; it is flagged here for the owner to accept or reject, as with the TD10627 pocket
source (CamCraftLabs#173).

**Cost to change.** If the owner rejects the "wall" reading, the slot in blank 10 and step
5 are renamed or removed; no code or test changes. The record format, the settle tool and
the machine file are untouched.
