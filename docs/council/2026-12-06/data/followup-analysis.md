# Follow-up issues per merged PR — NeoTech/Camcraft

Read-only analysis. Nothing was posted. Date: 2026-12-06.

## Scope and method

- PRs: the last 200 merged PRs (`gh pr list --state merged --limit 200`): #5288 to #5849, merged 2026-12-03 03:22Z to 2026-12-06 14:20Z (3.5 days).
- Issues: all 1000 issues created since 2026-11-25.
- A PR and an issue are a candidate pair when one of these is true:
  1. The issue title or body names the PR (`#N` or URL), and the issue was opened after the PR opened.
  2. The PR timeline has a cross-reference from the issue.
  3. A PR comment, review or review comment names the issue (this finds review findings filed as issues).
  4. The issue names the source issue of the PR, uses a follow-up word ("follow-up", "found while", "slice", "regression", ...), and was opened after the merge.
- Red-main issues: the failing commit was mapped to its PR with `commits/<sha>/pulls`.
- I read each candidate. I removed trackers (#5703, #5687, #5620, #5853), merge-conflict mentions, "main is red, wait" mentions, and issues from the reviews of PRs that are still open (#5675 from #5597, #5781 from #5702, #5828 from #5847). 280 candidate pairs became **59 follow-up issues**. Each one has exactly one cause and one PR.
- Confidence: 30 high, 12 medium, 17 low. Most low ones are UI/UX-review items on #5484.
- Data: `data/classified.tsv` (one row per follow-up, with a note). Scripts: `scripts/`.

**Limits.**
- The window is short. A PR merged on 2026-12-06 had less than one day to collect follow-ups, so the counts are low.
- An issue that names neither the PR nor its source issue is not found.
- Two regressions on main have no clear PR, so I left them out: #5682 (catalog `2d/adaptive-pocket`) and one of the #5756 candidates.
- "Human" PRs are PRs whose body has no agent marker (`Agent:`, `Written by:`, Claude/Codex link). They are 17 PRs.

## Headline numbers

| Measure | Value |
|---|---|
| Merged PRs | 200 |
| PRs with 1 or more follow-ups | **35 (18%)** (high and medium confidence only: 32, 16%) |
| Follow-up issues | 59 (high and medium only: 42) |
| Follow-ups per PR, mean | 0.30 (0.22 without #5484) |
| Follow-ups per PR, p90 | 1 (all PRs); 2 (PRs with 1 or more) |
| Maximum | 15 (#5484) |

## Causes

| Cause | Count | % | Example 1 | Example 2 |
|---|---|---|---|---|
| (a) Edge case or defect found after merge (not a regression) | 7 | 12% | [#5417](https://github.com/NeoTech/Camcraft/issues/5417) from #5408 | [#5546](https://github.com/NeoTech/Camcraft/issues/5546) from #5452 |
| (b) Review finding deferred to a new issue | 17 | **29%** | [#5368](https://github.com/NeoTech/Camcraft/issues/5368) from #5362 | [#5727](https://github.com/NeoTech/Camcraft/issues/5727) from #5692 |
| (c) Regression caused by the PR | 9 | 15% | [#5386](https://github.com/NeoTech/Camcraft/issues/5386) from #5348 | [#5577](https://github.com/NeoTech/Camcraft/issues/5577) from #5531 |
| (d) Planned scope split or next slice | 8 | 14% | [#5354](https://github.com/NeoTech/Camcraft/issues/5354) from #5348 | [#5396](https://github.com/NeoTech/Camcraft/issues/5396) from #5395 |
| (e) New idea or enhancement sparked by the work | 9 | 15% | [#5425](https://github.com/NeoTech/Camcraft/issues/5425) from #5342 | [#5490](https://github.com/NeoTech/Camcraft/issues/5490) from #5484 (low) |
| (f) Process or tooling issue | 9 | 15% | [#5510](https://github.com/NeoTech/Camcraft/issues/5510) from #5412 | [#5836](https://github.com/NeoTech/Camcraft/issues/5836) from #5512 |
| (g) Other | 0 | 0% | - | - |

Low-confidence items per cause: a 2, b 4, c 1, d 1, e 8, f 1.

**What the causes are, in detail:**

- **(b) Deferred findings.** These are SHOULD-FIX and NIT findings of the counted review, filed and then merged anyway: #5368, #5468, #5727, #5741, #5750, #5674, #5731. Some are findings that a pre-review found and that the PR then scoped out: #5409, #5516, #5519. Others are gaps in a fix that cover a "sibling" place: #5443 and #5444 (more posts with the same cleaner), #5472 (TinyG).
- **(c) Regressions.** 7 of 9 are post-merge gate failures that a gate on the merged tree finds:
  - a compile break from a semantic conflict: #5386, plus the bot duplicate #5387 (#5348, merged in a bulk sweep without `merge-plan --check`);
  - clippy dead code: #5577 (#5531);
  - source-size budget: #5685 (#5484);
  - a post crate build: #5736 (#5705);
  - an xtask pin for a site test path: #5745 (#5716);
  - the release-only wasm build: #5832 (#5512).

  The other 2 are a flaky test that came in with the PR (#5648, from #5432) and a heavy toolpath reading on main (#5756, probably #5463, low confidence).
- **(f) Tooling.** These are pre-existing platform or test faults that a reviewer met and filed:
  - aarch64 Flecs: #5510;
  - macOS golden: #5309;
  - Windows path test: #5567;
  - temp-file race: #5644;
  - stale UI goldens: #5548;
  - wasm only at release: #5836;
  - process gaps: #5522, #5569, #5744.

## Breakdowns

PR type is taken from the title prefix. Priority is the highest P label on the PR or on its linked issue. Effort is the effort label of the linked issue.

**By PR type**

| Type | PRs | With ≥1 | Follow-ups | Per PR | Main causes |
|---|---|---|---|---|---|
| feat | 64 | 16 (25%) | 37 | 0.58 | b 8, e 8, d 7, a 5, f 5, c 4 |
| fix | 71 | 11 (15%) | 13 | 0.18 | b 4, c 3, f 3 |
| process (`docs(process)`, `ci`, `chore`, train) | 25 | 4 (16%) | 4 | 0.16 | b 4 |
| docs | 24 | 4 (17%) | 5 | 0.21 | c 2 |
| test/refactor/other | 16 | 0 | 0 | 0 | - |

**By priority**

| Priority | PRs | With ≥1 | Follow-ups | Per PR |
|---|---|---|---|---|
| P1-P2 | 26 | 5 (19%) | 7 | 0.27 (b 5, f 2) |
| P3-P4 | 73 | 15 (21%) | 16 | 0.22 |
| P5-P8 | 82 | 14 (17%) | 35 | 0.43 (#5484 is P6) |
| none | 19 | 1 (5%) | 1 | 0.05 |

P1 PRs alone: 11 PRs, 4 with follow-ups (36%). All 5 follow-ups are deferred findings (b) or tooling (f).

**By author kind**

| Kind | PRs | With ≥1 | Follow-ups |
|---|---|---|---|
| Agent (marker in body) | 183 | 35 (19%) | 59 |
| Human (no marker) | 17 | 0 | 0 |

The human PRs are small: tests, single fixes, and fixes of earlier follow-ups. Thus the 0 does not show that humans make better PRs.

**Safety path** (the diff touches `crates/{motion,pathkernel,sim,post,gcode,cl}/` or `assets/posts/`, by the path test of `docs/process/review.md`)

| Group | PRs | With ≥1 | Follow-ups | Per PR | Causes |
|---|---|---|---|---|---|
| Safety path | 57 | 10 (18%) | 12 | 0.21 | b 5, a 3, f 3, c 1 |
| Other | 143 | 25 (17%) | 47 | 0.33 | b 12, e 9, c 8, d 8 |

Safety-path PRs create fewer regressions (1 of 9). Their follow-ups are deferred findings and "sibling" defects: for example the Grbl comment cleaners: #5421 (from #5380), and #5443 and #5444 (from #5427).

**By effort of the linked issue:** effort:max has 10 PRs and 16 follow-ups (1.6 per PR). effort:high has 83 PRs and 23 follow-ups (0.28 per PR). medium is 0.25 per PR. low is 0.16 per PR.

## Top 10 PRs by follow-ups

| PR | Follow-ups | Type, priority, safety | Causes | Title |
|---|---|---|---|---|
| #5484 | 15 | feat, P6 | e 6, b 4, d 3, c 1, f 1 | feat(ui): run the workspace on SolidCraft's panel host (UI revD) |
| #5348 | 3 | feat | c 2, d 1 | feat(ui): workspace layout seam and card frame for the panes |
| #5333 | 2 | feat, P6, safety | f 2 | feat(sheet): suppress single automatic tabs of a sheet profile |
| #5427 | 2 | fix, safety | b 2 | fix(post): strip Grbl real-time characters from comment names |
| #5428 | 2 | feat, P6 | a 1, d 1 | feat(ui): viewport overlays: Display pill, hint line, heights key card |
| #5512 | 2 | fix, P3 | c 1, f 1 | fix(build): use the target C character type for Flecs module lookup |
| #5524 | 2 | feat, P6 | d 2 | feat(ui): the Display pill holds Display and four view buttons |
| #5526 | 2 | feat, P8 | e 1, f 1 | feat(ui): a stored Failed state for an operation |
| #5531 | 2 | feat, P6 | a 1, c 1 | feat(ui): revD ribbon - workflow tabs, group names, one card |
| #5735 | 2 | docs | b 1, f 1 | docs: correct the statements that the reviews of merge train 1 found |

Of the top 10 PRs, 5 belong to the UI revD stack (#4245): #5484, #5348, #5428, #5524 and #5531. They make 24 of 59 follow-ups (41%). #5484 alone makes 25%. Most of these came from one UI/UX review of the stack, which filed 10 issues on 2026-12-04 11:42.

## Recommendation: shift-left levers

The "Targets" column is the share of the 59 follow-ups that the lever can prevent. The levers overlap. Together, levers 1-4 target 50 of 59 (85%).

| # | Lever | Targets | What it removes |
|---|---|---|---|
| 1 | **Do not defer review findings.** A SHOULD-FIX is fixed on the head before merge. A "sibling" gap of a fix (the same defect in a different file) is in scope. Only the maintainer can defer a finding, by name. | **29%** (b, 17) | #5368, #5468, #5727, #5741, #5750, #5443, #5444, #5472 |
| 2 | **Gate the merged tree, not only the head.** Before merge, run the quick gate on the trial merge with main: compile (`merge-plan --check`), clippy `-D warnings`, the source-size budget, the xtask pins. Also run a debug wasm build and the toolpath/catalog heavy twin for the changed area. | **25%** (c 9 and gate-gap f 6). The catalog/toolpath check alone is 1-2 items (#5756, and #5682 which has no PR). | #5386/#5387, #5577, #5685, #5736, #5745, #5832, #5836 |
| 3 | **Local pre-review before the PR opens.** An agent of a different model reads the diff and probes the "sibling" places. Use it together with lever 1: in 3 cases a pre-review found the gap, and the author deferred it (#5409, #5516, #5519). | 41% (a and b, 24). This includes the 29% of lever 1. | #5417, #5421, #5497, #5546 |
| 4 | **Design record for effort:high and effort:max.** Before the code, write a design record. It holds the slice plan, the UX acceptance list against the mockup, and what is out of scope. A UI/UX review of the record comes first, not after the stack. | 19% (d and e on high/max, 11). effort:max makes 1.6 follow-ups per PR. | the #5484 UX-review batch, #5502, #5503, #5506 |
| 5 | **Test-first acceptance tests.** The issue "Done means" becomes a failing test before the fix. Add a mutation probe for each constant that a check reads. | 14% (a 7 and #5519) | #5519, #5695, #5546 |

**Not targeted (15%):**
- Planned splits on medium and low effort (#5396, #5525, #5534). These are healthy: the work is planned.
- Owner ideas.
- Policy questions (#5522, #5569, #5744).

**Order of work:**
1. Lever 1 and lever 2. They are low cost and remove about half of the follow-ups. Each of them is a rule change in `docs/process/merge.md` or `docs/process/review.md` and in the quick gate.
2. Lever 4 for UI epics. One unplanned UX review of the revD stack made 25% of all follow-ups.

FOLLOWUP DONE 18%
