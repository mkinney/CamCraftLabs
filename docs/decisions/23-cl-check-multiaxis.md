---
issue: 23
summary: "cl-check multiaxis first slice: `.mch` kinematics and poses, control-style interpolation with a chord bound, parry3d gouge/holder/fixture checks, pose budget; catalog cases with meshes left"
---

## CamCraftLabs#23 - cl-check multiaxis, first slice: kinematics, poses, gouge and holder/fixture check with parry3d

Method and limits are in [docs/clcheck-multiaxis.md](../clcheck-multiaxis.md); this file records the choices.

### parry3d in the existing `cl-check` crate, no oracle

**Decided.** The multi-axis check is a module (`multiaxis`) and a subcommand (`cl-check multiaxis`) of the `cl-check` crate. It uses `parry3d` 0.31 (Apache-2.0, pure Rust) for shape-to-mesh contact and point containment. No container, no OpenCAMLib or CAMotics.

**Why.** The issue names parry3d and asks for Rust that folds into CamCraft. OpenCAMLib's drop-cutter has no tilted cutter (CamCraftLabs#22), so the 3-axis oracle cannot be the 5-axis one. Sharing the crate reuses the NC word reader, the case TOML style and the shared finding form.

**Dropped.** A new crate: the fold-in shape of CamCraftLabs#10 is a per-piece question, and a module moves out of a crate more easily than two crates merge. Writing our own distance code: parry3d already has convex-to-mesh contact and a BVH.

**Cost to change.** `shapes.rs` is the only file that names parry3d; the rest sees `Obstacle`, `Component::gap` and `Component::sunk`. New dependency for the CamCraft maintainer to decide at fold-in: `parry3d` (it brings `glamx`/`glam`, `simba`, `smallvec` and others; CamCraft does not list it today).

### The machine comes from the `.mch` tree; the frame of the program words must be stated

**Decided.** A rotary is head-side when a `head` part hangs below it, table-side otherwise. Sign is CamCraft's `tool_rh`. The tool axis is `(table rotaries, nearest the tool first)(head rotaries, nearest the base first) Z`. With `controller.rtcp` true (or absent with a leaning head-side axis, as CamCraft infers it) X Y Z are part-frame tip positions. Without it, table-side rotaries turn the work about `pivot` (child: parent's plus `offset`). A work-turning rotary with no `rtcp` key, and any head-side rotary with `rtcp` false, are refused by name.

**Why.** The head-head order is the one CamCraftLabs#22 proved against CamCraft's own CL axes; the table order follows from the same rule (the part turns the other way). For a 4th-axis machine such as the microARC 4, CamCraft's inference would say "RTCP" from the axis vector alone, but its posted program holds Y and Z fixed while A turns, so the words are machine positions. A guess would give false findings on every move, so the file must state it.

**Dropped.** Inferring `rtcp` for table-side machines. Head-side machines without RTCP (the pivot arm to the tool tip needs the tool length and the head pivot, and no catalog case exercises it). A free choice of rotation order.

**Cost to change.** The table-side order and the non-RTCP formula are unproven against a posted table-table program (the tests pin only self-consistency). A catalog or user case with a trunnion would settle them; a wrong sign would show as a pose that disagrees with CamCraft's CL data.

### The control's own interpolation, with a chord bound

**Decided.** Between two waypoints the tip is linear and each rotary angle is linear; the tool axis is the axis of the interpolated angles. The step count is the larger of `ceil(distance / max_step)` and `ceil(largest angle change / sqrt(8 tol / L))`, with `L` the reach of the tool assembly. A move with an unknown start (first move, after G28/G53) is checked at its end only. Rapids are checked the same way and their findings say the path is assumed.

**Why.** The sagitta formula gives a tolerance on the far end of the holder, which is where a chord error matters most; a test measures it. Great-circle interpolation of the axis would follow another path than the control on a move that turns two axes at once (a test pins the linear-angle result for A and B turning together).

**Dropped.** Slerp of the axis. Fixed-angle steps (blind to tool length). Checking a rapid's real joint-space path (it is control-specific).

**Cost to change.** `interp.rs` only.

### Findings: four kinds, merged per line, obstacle and piece

**Decided.** `gouge` (flutes into the part by more than `gouge`), `holder_part` and `holder_stock` (shank or holder within `clearance`), `fixture_touch` (anything within `clearance` of a fixture). One finding per NC line, kind, obstacle and piece, with the worst depth and its pose. Rule ids `CLCHECK-MA-*`. Stock is the uncut block, so `holder_stock` is "costly" with an unsure fix, not "unsafe".

**Why.** The line is what the issue asks for ("caught at its NC line"). The stock is not simulated, so a holder in stock may be in already-cut air; saying so keeps a reviewer from ignoring real findings.

**Dropped.** A stock simulation (a different project; the 3-axis lane uses CAMotics). Flutes against stock (cutting it is the job). Spindle body (not yet read from the machine).

**Cost to change.** Adding a kind is one enum case, one `shared` arm, one test.

### Gouge depth from contact plus axis probes

**Decided.** Depth of a flute piece is the larger of the parry contact depth and, over probe points on its axis that are inside the (oriented, closed) part mesh, the distance to the surface (a lower bound; the radius is not added, because a tip that only touches a floor across the axis would read the radius as a false gouge, found in review of #79).

**Why.** Seen in a first run: the contact depth of a capsule against a mesh stops growing when the axis crosses the surface and can fall again deeper in, and it reads nothing for a tool wholly inside the part. The probes make a deep gouge deeper than a shallow one.

**Dropped.** Contact depth alone. A signed distance field of the part (large, slow to build for a pre-merge lane).

**Cost to change.** `Component::sunk`. The depth is a ranking estimate; the finding threshold is the only exact use.

### A budget of poses, with the factor in the report

**Decided.** `tolerance.budget` bounds the number of poses. If the program needs more, the chord tolerance and tip step grow by 1.25 per try until it fits; the report prints the factor; a budget that cannot be met is an error.

**Why.** The issue asks for a plan for a bounded pre-merge check. Measured about 0.5 ms for a pose on an 80 000-triangle part (release), so a time maps to a budget.

**Dropped.** Sampling every n-th pose (misses short faults without saying so). A time limit (not reproducible in CI).

**Cost to change.** `check::plan`.

### Own sample data; CamCraft files only when a checkout is given

**Decided.** The committed case (`pilot/clcheck/multiaxis/`: a wall block, a tilt-head machine, a program, a clamp) is our own and invented, and the seeded faults run on it in CI. A test that reads CamCraft's `five-axis.nc`, `indexed.nc` and `tilthead.mch` runs only when `CAMCRAFT_CHECKOUT` is set; the files were read with `git show upstream/main:<path>` into an ignored folder. CamCraft's part meshes and `testdata` are not used.

**Why.** AGENTS.md keeps CamCraft read-only and out of the repository, and this work was told not to use its models.

**Dropped.** Rebuilding the catalog mesh from its README (the facet phase is not stated, so findings would be noise). Committing copies of CamCraft files.

**Cost to change.** The "Done means" item (catalog cases with zero untriaged findings) needs the meshes; that is the first thing left.

### Not done in this slice

The catalog cases through the gouge check, the spindle body, head-side machines without RTCP, arcs with a tilted axis, the table-table sign against a posted program, the CI lane for the multi-axis catalog. See the PR body.
