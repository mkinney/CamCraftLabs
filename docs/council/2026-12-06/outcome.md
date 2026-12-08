# Council 2026-12-06: outcome report

This page closes CamCraftLabs#5 (shift-left council) and CamCraftLabs#28 (velocity council). It lists each ranked idea and what happened to it.

**Outcomes.**
- **DONE**: a merged PR in this repository does the work.
- **FILED**: an open issue in this repository holds the work.
- **DROPPED**: Labs does not take the idea. The reason is in the last column.

Ideas that change CamCraft's own process or code (rule classes T and M) are for the CamCraft maintainer. Labs does not decide them and does not change CamCraft code. Where a Labs tool serves such an idea, the tool is listed.

## Counts

| Council | Ideas | DONE | FILED | DROPPED |
|---|---|---|---|---|
| Shift-left (CamCraftLabs#5) | 14 | 4 | 4 | 6 |
| Velocity (CamCraftLabs#28) | 10 | 0 | 3 | 7 |

Five issues were filed for this report: CamCraftLabs#114, CamCraftLabs#115, CamCraftLabs#116, CamCraftLabs#117 and CamCraftLabs#118.

## Shift-left council (CamCraftLabs#5)

| # | Idea | Outcome | Link | Reason (dropped) |
|---|---|---|---|---|
| 1 | Mechanical pre-review gate (fmt, clippy, lints, PR body, size) | FILED | CamCraftLabs#114 (a read-only `pr-lint` tool); the links and licence checks are done in CamCraftLabs#59 | |
| 2 | Run the post-merge step list on PR plus main before `merge-ready` | DROPPED | | It is a change to CamCraft's CI and its merge rule. |
| 3 | No deferral of findings; sibling sweep for safety fixes | DROPPED | | It is a CamCraft review rule. |
| 4 | Dialect lint and conformance suite from verified control facts | DONE | CamCraftLabs#1, CamCraftLabs#14 (more rule sets in later PRs); open follow-up: CamCraftLabs#8 | |
| 5 | Mutation testing on the changed functions of a safety PR | DONE | CamCraftLabs#60 | |
| 6 | Property and fuzz tests for bad input at command creation | DONE | CamCraftLabs#48 | |
| 7 | Affected catalog cases, NC diff and read-back at PR time | DONE | CamCraftLabs#14 (catalog lane), CamCraftLabs#101 (read-back); running them at PR time is CamCraft's CI | |
| 8 | Design and acceptance sheet before code; slice before claim | DROPPED | | It is a CamCraft process rule. |
| 9 | Gate on evidence, not path, for the maintainer's word | FILED | CamCraftLabs#31 (evidence cards; first parts merged in CamCraftLabs#52 and CamCraftLabs#76) | The rule change itself is for CamCraft's maintainer; only the tool is here. |
| 10 | Schema and version fingerprint for saved types | FILED | CamCraftLabs#116 | |
| 11 | Failure database and a checklist for each crate | DROPPED | | The source data holds private details and is not published. The checklists would go into CamCraft's own prompts. |
| 12 | Generate docs and tables that go stale | DROPPED | | It changes CamCraft's own build tool. |
| 13 | Hermetic tests, platform matrix, flake quarantine | DROPPED | | It changes CamCraft's CI. |
| 14 | A pin must fail on the parent commit | FILED | CamCraftLabs#115 | |

## Velocity council (CamCraftLabs#28)

| # | Idea | Outcome | Link | Reason (dropped) |
|---|---|---|---|---|
| 1 | Pre-land train on the exact combined tree | DROPPED | | It changes CamCraft's merge flow and CI (rule class M for large batches). |
| 2 | A review binds to the PR's own diff; carry over when the patch-id is unchanged | FILED | CamCraftLabs#117 (shadow mode, report only) | |
| 3 | Gate the maintainer's word on evidence classes | FILED | CamCraftLabs#31 (evidence cards) | The rule change itself is for CamCraft's maintainer; only the tool is here. |
| 4 | An outside-PR lane | DROPPED | | It is a CamCraft process change (class M). |
| 5 | Human decision capacity: decision windows, a wider remit, a delegate | DROPPED | | It concerns people and roles in CamCraft, not tools. |
| 6 | Claim heartbeat and TTL | DROPPED | | It is a rule of CamCraft's claim process. The coordination broker is a separate project. |
| 7 | Raise and measure supply (more authors) | DROPPED | | It is a resource decision, not Labs work. |
| 8 | Mechanical pre-review gate | DROPPED | | It duplicates shift-left idea 1 (CamCraftLabs#114). |
| 9 | A second safety review with a different job | DROPPED | | It is a CamCraft review rule. The evidence pack part is in CamCraftLabs#31. |
| 10 | Flow and fleet telemetry, conflict-aware dispatch, WIP cap | FILED | CamCraftLabs#118 (flow numbers from GitHub) | Dispatch and the WIP cap belong to CamCraft's own tools; only the numbers are taken. |
