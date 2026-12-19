---
issue: 118
summary: "flow-telemetry: a read-only command (fetch, report, compare) over public PR and workflow-run data through the gh CLI; the queries ask for no login or text, so people appear only as roles; the repository is an argument, and the committed sample week is NeoTech/Camcraft 2026-11-30 → 2026-12-07 with red main from `post-merge.yml`; the snapshot is not committed; no new dependency"
---

## CamCraftLabs#118 - flow-telemetry: read-only flow numbers, roles not names

**Decided.** A workspace crate `flow-telemetry` with three commands: `fetch`
saves a snapshot, `report` prints the numbers of one date range, `compare`
prints two ranges side by side. It reads with the `gh` CLI as an external
program (GraphQL for PRs and their timelines, REST for workflow runs); every
call is a read. The queries ask for no login, name, title or body: people
appear only as GitHub author associations (roles). The repository is an
argument; the sample week is NeoTech/Camcraft, 2026-11-30 → 2026-12-07,
because it is the repository the velocity council measured and it has the
`merge-ready` label and a post-merge gate. The sample uses
`--workflow post-merge.yml`, the workflow the data report used for red main.
The snapshot of the sample (2.6 MB of public PR data) is not committed; the
two generated reports are.

**Why.** The issue's done-means list asks for a command, a short doc page, a
sample report for one real week and no names of people in the output. Not
asking for names at all is stronger than removing them later: a snapshot
cannot leak what was never read. NeoTech/Camcraft is public, and its PR
numbers, label names, times and roles are public data. The red-main numbers
of the sample agree with the council's data report to 0.1 h on four of six
days (docs/flow-telemetry.md).

**Dropped.** Counting reviews written as plain comments: it needs a format
rule for each repository and means reading comment text. Reviewer logins
for a per-person view: against the issue. A new dependency for dates
(chrono or time): the reader needs only UTC `Z` timestamps, which a
small year loop reads. The search API for PRs: it caps at 1,000 results,
less than two weeks of NeoTech/Camcraft.

**Cost to change.** The snapshot has a `schema` number (1); a new field with
a default keeps old snapshots readable, a changed field raises the number.
Counting comment reviews later is a new event kind and a reader option.
