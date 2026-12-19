---
issue: 23
summary: "multi-axis catalog run and fold-in: engine split into `camcraft-clcheck`, shapes from the `.camproj`, catalog triage with depth bounds, table-table sign proof against the posted wrapped program, spindle body, seeded faults in the five-axis catalog case, parry3d/toml dependency questions and a bounded catalog lane"
---

## CamCraftLabs#23 - multi-axis catalog run, project shapes and fold-in

**Decided.** The multi-axis engine moves into a new fold-in crate
`crates/camcraft-clcheck`; `cl-check` keeps the CLI, the 3-axis and lathe
checks and the shared finding form, and re-exports the engine as
`cl_check::multiaxis`.

**Why.** The fold-in rules of CamCraftLabs#10 ask for a plain library with no
Labs crate in its dependencies and a `camcraft-*` name. The engine needs only
serde, serde_json, thiserror, parry3d and toml; the report needs the Labs
`findings` crate, so it stays in `cl-check`. The 3-axis and lathe checks are a
different check with a different oracle and are out of scope for this issue.

**Dropped.** Keeping the whole check in `cl-check` (the name and the `findings`
dependency would not fold in) and moving the 3-axis or lathe checks into
`camcraft-clcheck` (not asked for, and they would drag their case and report
code into the fold-in crate).

**Cost to change.** Low: `cl-check` has a re-export shim. If the shared finding
form ever folds in too, `multiaxis/report.rs` can move into
`camcraft-clcheck` and the shim disappears.

**Decided.** The catalog cases take the tool, holder, spindle body and stock
from the CamCraft `.camproj`; the catalog TOML names files, the tool entity,
the stock fit, tolerances and the pose budget. The own sample case keeps its
tool in TOML because it has no project.

**Why.** CamCraftLabs#95 asks for shapes from the project, not the case TOML,
with a test on a catalog project. The project fields are CamCraft's own: the
tool entity's `holder_d`/`holder_len` are the physical holder bands, and the
machine's `spindle_d`/`spindle_len` are the spindle body.

**Dropped.** Reading tool shapes from the catalog TOML for the catalog cases
(the thing the audit asked to replace) and a general `.camproj` reader beyond
the tool, spindle and stock (more format coupling than the check needs).

**Cost to change.** Low: `multiaxis/project.rs` is one small reader. A new
project field only needs a new function and a test.

**Decided.** All three catalog cases run with their own part meshes; every
finding is triaged in `pilot/clcheck/multiaxis/triage.toml`, and a run fails on
an untriaged finding or a stale entry. The five-axis and wrapped grazes are
recorded with `max_depth` set to the tolerance the project itself states for
the strategy (0.1 mm for the five-axis strategies, 0.2 mm for `rotary_parallel`);
the indexed case has none.

**Why.** The check runs at 0.01 mm, stricter than the projects' own tolerances,
so it reports shallow end-face grazes inside those tolerances. The wrapped
findings were checked by distance from the reported tip to the part mesh: a
3 mm ball grazing the end face by 0.010 to 0.049 mm, real geometry, not a bug.
`max_depth` keeps the record honest: a deeper finding stays untriaged.

**Dropped.** Raising the global gouge threshold to the projects' tolerances
(it would hide faults the 0.01 mm check is there to find, and the seeded-fault
tests need a fine threshold) and filing a CamCraft bug for the grazes (the
distance check shows they are inside the stated tolerances).

**Cost to change.** Low: the triage file is data; a re-posted program that
moves a finding to another line keeps its triage because the line is not part
of the key.

**Decided.** The table-table sign is proved against the posted wrapped program:
with `rtcp = false`, every CL feed move matches the kinematic pose of the
posted waypoint within 0.005 mm and 0.001 of the CL axis; with `rtcp = true`,
the same waypoints must fail. The machine spindle body is added as a collision
shape, checked like the holder.

**Why.** CamCraftLabs#95 asks for a proof against a posted table-table program
and the spindle body. The wrapped case is the catalog's only posted table-table
program, and its project cache holds the CL moves the post was made from. The
spindle body stands on the end of the holder; the tool `reach` stays the end of
the holder so the sampling limits do not change when a body is present.

**Dropped.** A synthetic-only sign test (the existing `kin_tests.rs` covers the
axis order, but the audit asked for a posted program) and treating the spindle
body as a cutting piece or extending `reach` over it (it would change the pose
sampling for tools without a spindle body).

**Cost to change.** Low: the proof is one test and the spindle body is one
component in `shapes.rs`.

**Decided.** The spindle body of the catalog run is pinned by a fourth seed in
the five-axis catalog case: a feed at Z-150 under the part, where only the
project's spindle body (90 mm by 110 mm, on top of the 135 mm tool and holder)
reaches the part. The test requires a `holder_part` finding at the seeded line
whose piece is `spindle`, and no other piece at that line.

**Why.** The unit tests covered `project::spindle` and
`Assembly::with_spindle`, but no test failed when `catalog::run_with` stopped
adding the spindle (found in review of PR #130). The seed fails in exactly that
case: with the spindle dropped from the run, nothing touches at that line.

**Dropped.** A unit test on the assembly that `run_with` builds (it would need
a new public accessor only for the test) and a seed on the wrapped case (the
five-axis case already holds the other seeds).

**Cost to change.** Low: one test in `multiaxis_seeded.rs`.

**Decided.** The three seeded faults are seeded into the five-axis catalog case
and caught at their NC lines. The clean catalog program runs at a 0.5 mm gouge
threshold with no finding; every seeded fault is far deeper.

**Why.** CamCraftLabs#95 asks for the faults in a catalog case, not only the
own sample case. 0.5 mm is above the catalog's worst natural graze (0.074 mm)
and far below the seeded depths, so the clean run is silent and the seeds stand
out without changing the case's normal 0.01 mm tolerance.

**Dropped.** Seeding into all three catalog cases (one case is what the item
asks for, and the other cases add no coverage) and editing posted lines in
place (an appended, clearly named seed is easier to read and cannot drift with
a re-posted line number).

**Cost to change.** Low: the seeds are test data in
`crates/cl-check/tests/multiaxis_seeded.rs`.

**Decided.** `camcraft-clcheck` declares `parry3d = "0.31"` and `toml = "0.8"`
as dependency questions, and `scripts/foldin-check.sh` allows exactly the
packages of `scripts/foldin-lock-allowlist.txt` to enter CamCraft's lock file
beyond the fold-in crates.

**Why.** parry3d is the geometry engine the issue asks for; toml reads the
catalog and triage data. CamCraft's workspace has neither as a direct
dependency, and its lock has toml 1.x only indirectly, so both are questions
for the maintainer, not decisions we make here. The allowlist was measured
against CamCraft main `c5aa918` with `cargo tree` after the copy.

**Dropped.** Dropping parry3d (the gouge and collision check is the point of
the crate), moving to toml 1.x without checking CamCraft's lock and API use,
and a lock check that allows any package (it would not catch a surprise
dependency).

**Cost to change.** Medium: a different geometry engine is a new module; a
toml major version change touches the case and triage readers and the allowlist.

**Decided.** The bounded pre-merge lane is
`.github/workflows/clcheck-multiaxis-lane.yml`: nightly, `workflow_dispatch`
with a `camcraft_ref` input, and pull-request paths over the check. It runs the
catalog through `multiaxis-catalog` with the triage file and the seeded-fault
and table-table tests, against a sparse read-only CamCraft checkout. The pose
budget is in `catalog.toml` (400 000 per case); `check::plan` coarsens the
sampling to fit and reports the factor.

**Why.** CamCraftLabs#95 item 6 asks for a bounded lane. This workflow adds a
`schedule` and a `pull_request` trigger that the owner has not yet approved.

**Open: the maintainer's approval.** The Notes of
[CamCraftLabs#95](https://github.com/mkinney/CamCraftLabs/issues/95) state
that item 6 needs the maintainer's approval for a new Actions trigger. Our
reading (not a statement of #95) is that this covers both of the lane's new
triggers. No approval is recorded on the issue or on PRs #130, #160 or #165
yet, and this file does not record one.
The lane runs as merged in PR #130. The maintainer either approves the
`schedule` and `pull_request` triggers (a link to that comment then belongs
here), or asks for the lane to keep only `workflow_dispatch`.

**Dropped.** An unbounded full-fidelity
run on every pull request (the budget and coarsening factor keep the lane
bounded and honest).

**Cost to change.** Low: the lane is one workflow file and the budget is data.

**Decided.** The stand-in timing test (an own 80 000-triangle cylinder part) is
deleted; the real catalog meshes and their run times replace it.

**Why.** The catalog cases now run with their own part meshes, so a stand-in
part measures nothing the catalog does not, and its findings mean nothing.

**Dropped.** Keeping the stand-in test as a smoke test (the catalog tests are
the smoke test now, and the stand-in mesh was 80 000 triangles of test code).

**Cost to change.** Low: the test is gone; a new benchmark would be new code.
