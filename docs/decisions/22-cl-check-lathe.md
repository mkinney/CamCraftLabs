---
issue: 22
summary: "cl-check lathe, second slice: separate pure-Rust 2D check (insert shape against the turned profile), insert offsets read off the posted data, per-operation windows with named unreachable points, refusal over guessing, own data in CI and the five turning catalog cases at 0 findings"
---

## CamCraftLabs#22 - cl-check lathe (second slice: the 2D turning check)

### The lathe is a separate pure-Rust 2D check, not the drop-cutter path

**Decided.** `cl-check lathe` reads the posted G00/G01 moves, moves a 2D insert shape along them in the (r, z) half plane and compares it with the part's meridian. No OpenCAMLib, no container. It lives in `crates/cl-check/src/lathe/` next to `multiaxis/`, with its own case file and CLI subcommand.

**Why.** The issue asks for "a 2D check: compare the tool path, with the insert shape, against the part's turned profile". A turned part is a solid of revolution, so the 3D drop-cutter adds nothing, and the lathe has no tool axis to rotate. The check needs no oracle, so it runs in CI and can fold into CamCraft. The prior slice could not start its container; this slice has no such dependency.

**Dropped.** Revolving the profile into a mesh and running the 3D path check (slow, and the nose circle becomes a ball whose shape the check cannot distinguish from a form tool). CAMotics for the lathe (it is 3-axis milling).

**Cost to change.** The check is one function (`check::run`) over `nc::Op`, a `Profile` and `Insert`; an oracle run would be a second implementation behind the same findings.

### The insert is a signed distance with the posted point as origin, three shapes

**Decided.** `Insert` is `round` (disc), `form` (disc cut to a width) or `blade` (rectangle open to larger radius). The posted point is the imaginary tip, so a round or form shape holds `centre`, the direction (-1, 0 or 1 in r and z) from the posted point to the nose centre, in nose radii. The shape data (nose radius, width) are the project's tool values. The offsets were read off the posted coordinates against CamCraft's own CL path of the bushing and contour cases: bore bar centre = posted + 0.4 (-1, +1), OD insert + 0.8 (+1, +1), form gauge + 6 (+1, 0). The blade covers Z from the posted Z over its width; the groove case needs this (Z35 and Z38 for the groove Z35..Z41).

**Why.** The README of the catalog says "the posted coordinates include the insert orientation offsets" and gives no table. Reading them off the data (and pinning them by the zero-finding catalog runs and the "wrong tip direction" seeded fault) avoids copying an orientation table from a control manual or a CAM post. The orientation word of the CamCraft post comment ("INSERT ORIENTATION 2") is not used.

**Dropped.** A table from the ISO insert orientation numbers: it is a control fact that needs a manual page and our own words, and the catalog does not need it. A thread insert (V shape): the thread operation is skipped with a note, because G32 passes are not straight tip paths either.

**Cost to change.** `tool.rs` holds the whole shape model. A new shape is one enum arm with `sdf`, `outline` and `validate`.

### Leftover is judged per operation against its window, and unreachable points are named

**Decided.** An operation has a `z` and an `r` window (case data) and a `leave`. A leftover is a profile point in the window that no feed sample of that operation reaches within `leave` plus the operation `tolerance`; it is reported at the feed move that comes nearest. A point that no gouge-free position of the insert can touch (found by trying each outline point of the insert on the point and testing the position against the profile and the material) is counted and listed in a note, not reported.

**Why.** Without the second rule a round nose in an inside corner is a false leftover at every step shoulder (21 and 40 points in the catalog). With a window and no note a real miss would hide. The note keeps the number and the first point visible, so a change that hides a real fault shows as a changed count. A seeded test shows a shortened pass still gives a finding next to a corner.

**Triage of the first run.** The first windows covered the whole profile in Z. They gave 6 leftovers in three cases: the end faces Z0 and Z60 (taper, contour: not faced by these operations), the convex chamfer-start corner (contour) and the edge of the thread major radius below the face (cone-thread). None was a program fault, and no gouge was found. Each window was narrowed with a comment in the case file. This is a triage by us, on data we wrote; a reviewer should read the windows.

**Dropped.** Judging leftover against a simulated stock (CAMotics does this for 3-axis): the lathe stock is a revolved blank and needs its own removal model. Reporting every unreachable point as a finding: too noisy to be used.

**Cost to change.** Windows are data. A stock model would replace the window rule.

### Refusal over guessing, and a visible skip

**Decided.** An unreadable block (arc, canned cycle, G91, U or W, nose compensation, G50 with a position) is an error with its line, not a skipped block. An operation of the program with no case entry, a case entry with no operation, and a T word that differs from the tool's `tcode` are errors. A case operation can be marked `skip` with its reason (the thread operation); the report prints the note.

**Why.** A check must be right or visibly refuse. A path that was not read must not look like a clean path.

**Dropped.** Ignoring unknown G codes: a missed arc would pass as clean.

### Own data in CI, catalog data on request

**Decided.** `pilot/clcheck/lathe/stub.toml` and `stub.nc` (a part, three tools and three operations written for this check) run in CI with all seeded faults. The five CamCraft turning cases have committed case files (`pilot/clcheck/lathe/catalog/`) and read the program and mesh from `--camcraft` / `CAMCRAFT_CHECKOUT`; their tests return at once when it is not set. The files were exported with `git show upstream/main:<path>`; none is committed.

**Why.** CamCraft is read-only and is not a part of this repository's CI. Own data keeps the seeded faults in CI.

**Dropped.** Committing copies of the catalog programs.

### Not done in this slice

The OpenCAMLib run of the indexed case and its rotated-frame seeded gouge, table-type 4th axis, the review items 1 to 4 of PR 70 (finding coordinates in the tool frame, the "4th axis" wording, the `--frame` test, the axis-mismatch line test), thread inserts, arcs and canned cycles on the lathe. See the PR body.
