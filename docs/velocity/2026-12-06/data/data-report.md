# Velocity audit — data phase, 2026-12-06

Nothing was posted or changed on GitHub or the broker. Sources: GitHub GraphQL/REST (PR and issue timelines, workflow runs and jobs) and local transcript usage counters. The raw data and the scripts are not published. No charts (matplotlib is not installed here).

**Sample:** the last 200 merged PRs, merged 2026-12-03 16:21Z → 2026-12-06 15:06Z (70.8 h). Plus a snapshot of the 115 open PRs, and 786 issues updated since 2026-12-03.

**Coverage and limits**
- 142 of 200 PRs have a closing-issue link; 139 have a claim before the PR opened.
- The "clean review" stage is detected only where a review states its verdict (87 PRs). For the rest, merge-ready is the proxy for the counted review.
- One PR's timeline was cut off at 150 items.
- **coor was not readable.** This session has no broker credentials, and I did not borrow another agent's token. So queue and lease waits come from GitHub proxies instead (labels, ownership comments).

## 1. Time per stage (hours)

| Stage | n | median | p90 |
|---|---:|---:|---:|
| issue open → claim | 139 | 3.3 | 202 |
| claim → draft PR | 139 | 1.4 | 32.5 |
| draft PR → ready | 200 | 0.7 | 19.5 |
| ready → first review | 186 | 0.9 | 8.7 |
| first review → clean review | 87 | 0.4 | 13.8 |
| clean review → merge-ready | 61 | 0.0 | 2.9 |
| **merge-ready → merge** | 188 | **2.0** | **12.9** |
| merge → post-merge green | 200 | 0.4 | 0.65 |
| **draft PR → merge** | 200 | **9.1** | **48.7** |
| issue open → merge | 142 | 23.7 | 270 |

| Draft PR → merge, by group | n | median | p90 |
|---|---:|---:|---:|
| Collaborator PRs | 133 | 6.1 | 21.9 |
| Outside PRs | 67 | 26.4 | 77.1 |
| Normal level | 85 | 4.1 | 17.6 |
| Safety floor | 115 | 14.8 | 69.4 |
| No `Maintainer:` line | 92 | 5.8 | 26.9 |
| With a `Maintainer:` line | 108 | 14.4 | 58.0 |

For outside PRs, merge-ready → merge has a median of 6.7 h (p90 21.2 h). For collaborator PRs it is 1.0 h (p90 4.0 h).

## 2. Review rounds, refreshes, delta reviews (per merged PR)

| Measure | mean | median | p90 | max |
|---|---:|---:|---:|---:|
| Reviews in the counted format | 2.31 | 2 | 5 | 9 |
| Distinct heads reviewed | 1.52 | 1 | 3 | 6 |
| Re-reviews (reviews − 1) | 1.36 | 1 | 4 | 8 |
| Refresh merges of `main` into the branch | 0.98 | 0 | 3 | 12 |
| Reviews with findings | 0.10 | 0 | 0 | 3 |
| `needs-rework` sets | 0.30 | 0 | 1 | 3 |
| `conflicts` sets | 0.29 | 0 | 1 | 4 |
| `merge-ready` sets | 1.24 | 1 | 2 | 4 |

There were 462 reviews for 200 merges. Only about 10% of reviews raise findings. (Correction: the council found this is 20 of 462 reviews, about 4%; see council-report.md. The figure is left as measured.) So most re-reviews check a moved head (196 refreshes in total), not a defect.

## 3. Where the waiting goes (from ready to merge: 2,537 PR-hours in total)

| Wait | Evidence | PR-hours | Share |
|---|---|---:|---:|
| Maintainer's word | 108 of 200 PRs needed a `Maintainer:` line. On 97 it came after the last merge-ready: median 2.2 h, p90 14.3 h. The merge follows the line within about 1 min (median 0.02 h). | 518 | ~20% |
| Labels needs-maintainer / held-for-merge / ASK | 39 PRs, median 2.3 h, p90 8.2 h (overlaps the row above) | 164 | 6.5% |
| Runners (post-merge gate) | Queue median 0 min, p90 11 min, max 127 min. Run median 22 min, p90 66 min. | ~1 h per merge, mostly after the merge | small |
| Agents (review, refresh, merger loop) | The rest: ready → first review, refresh and re-review loops, merge-ready → merge on PRs without a maintainer gate (median 1.1 h, p90 7.7 h) | ~1,850 | ~73% |

**Merge-ready backlog:** PRs holding `merge-ready` (sampled at each event since 2026-12-03 16Z) had a median of 26, p90 42, min 6 and max 51. The merge stage never ran out of ready work. The median gap between merges was 12 min (p90 47 min). There were only 3 idle gaps longer than 2 h (11 h in total).

## 4. Runners and red `main`

Post-merge gate runs since 2026-12-02: 301 gate jobs.

- **Busy share:** in the 72 h window the busiest runner was busy 33% of the time, the next two 20–21%, and the other seven 1–8%.
- **pr-test.yml:** 10 runs, run median 28 min.
- **Red `main`**, counted from a failed post-merge run to the next green one:

| Day (UTC) | 11-27 | 11-28 | 11-29 | 11-30 | 12-01 | 12-02 | 12-03 | 12-04 | 12-05 | 12-06 |
|---|---|---|---|---|---|---|---|---|---|---|
| red h | 6.1 | 10.3 | 4.1 | 18.1 | 7.0 | 7.7 | 2.1 | 1.7 | 1.5 | 0.0 |
| failed runs | 44 | 26 | 20 | 82 | 9 | 20 | 10 | 1 | 4 | 0 |

In the sample window `main` was red 4.2 h of 72 h (6%). In the week before it was red 4–18 h per day.

## 5. Claims released without a PR (issues updated since 2026-12-03)

- 210 claim episodes (the `claimed` label set, then removed). 128 have ended.
- **26 of those 128 (20%) ended without a linked PR.** They were held a median of 0.3 h and at most 79 h, 99 claim-hours in total.
- 82 claims are still open; 25 of them have no linked PR (median age 74 h).

## 6. Open PR snapshot (115)

| State | Collaborator: n (median age) | Outside: n (median age) |
|---|---|---|
| merge-ready | 20 (10 h) | **15 (39 h, max 166 h)** |
| conflicts | 4 (11 h) | **19 (38 h, max 244 h)** |
| needs-rework | 4 (15 h) | 14 (32 h) |
| needs-maintainer / held | 3 (3–55 h) | 5 (79 h) |
| draft | 16 (4 h) | 14 (14 h) |

## 7. Merged PRs per day

| Day | 11-22* | 11-23 | 11-24 | 11-25 | 11-26 | 11-27 | 11-28 | 11-29 | 11-30 | 12-01 | 12-02 | 12-03 | 12-04 | 12-05 | 12-06† |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| merged | 31 | 79 | 62 | 58 | 105 | 100 | 44 | 59 | 119 | 37 | 66 | 61 | 66 | 86 | 27 |

\* partial day (the search API caps results at 1,000). † up to 15:30Z.

The level is flat at about 65/day (median), with spikes to 100–119 on days that clear a backlog. There is no upward trend.

## 8. Token cost per merged PR — an estimate, with limits

- **Method:** I summed the usage counters (no message content) of the local Claude Code transcripts for this repository on **this host only**, 2026-12-03 → 2026-12-06 (about 3.6 days, when 240 PRs merged repo-wide).
- **This host, Claude:**
  - Opus: 6,602 calls; 3.10 M output tokens, 1.60 B cache-read tokens, 12.9 M cache-write tokens, 14 k uncached input tokens.
  - Sonnet: 0.21 M output tokens, 27 M cache-read tokens.
  - Haiku: negligible.
- **This host, Codex:** 4 sessions, 31.7 M input tokens (99% cached), 31 k output tokens.
- **Per merged PR, this host's share only:** about 13 k Opus output tokens, 6.7 M cache-read tokens and 54 k cache-write tokens.
- **Limits:** the review `Agent:` lines show at least 6 hosts on this account, plus a second human's account, the project org and Codex/Grok agents. None of those are visible here. So the true fleet cost per PR is several times higher (a rough guess is ×4–8), and I can't attribute tokens to individual PRs.
- There were **0** rate-limit or usage-limit errors in the local transcripts over the window. There is no evidence here that AI capacity is the bottleneck on the measured host.

## 9. Which resource limits throughput

| Resource | Evidence | Verdict |
|---|---|---|
| **Maintainer's decision time** | 54% of merges need a `Maintainer:` line. The merge follows the line within about 1 min, but the line comes a median 2.2 h (p90 14 h) after merge-ready. That is 518 PR-hours, about 20% of all ready→merge time. Maintainer-gated PRs take 2.5× longer from PR to merge (14.4 h vs 5.8 h). Outside merge-ready PRs wait a median of 39 h, because only two people may press merge on them. | **Primary limit** |
| **Merge-stage serialization** (merger loop and agent time) | Merge-ready backlog median 26 (never below 6), while merges run about every 12 min. A waiting backlog moves `main` under it, which causes 196 refreshes and 1.36 re-reviews per PR. Re-reviews cost review capacity but find little (10% of reviews have findings; the council measured about 4%, see the correction above). | **Secondary limit; it feeds itself** |
| Review capacity | First review a median of 0.9 h after ready (p90 8.7 h). Reviews are not the queue that stays full; merge-ready is. Re-reviews of refreshed heads take about 40% of review effort. | Not binding now. Cutting refresh churn frees it up |
| Runners, cores, RAM | Gate queue median 0 min (p90 11 min). Busiest runner 33% busy, 7 of 10 under 10%. A gate run takes 22 min (p90 66 min), which delays a merge only where the merger waits for a free runner. | **Not a bottleneck.** No purchase indicated |
| Red `main` | 6% of the window, down from 4–18 h/day in the week before. In the bad week, red `main` (merges stop) was the main loss. | Fixed for now; watch it |
| AI usage limits | No limit errors on the measured host. Fleet-wide data is not visible from here. | No evidence of a limit (one host only) |
| GitHub API / Actions | Far from the API limits during this audit. The runners are self-hosted, so these Actions minutes are not billed. | Not a bottleneck |
| Claims without a PR | 20% of ended claims had no PR (99 claim-hours). 25 open claims have no PR at a median of 74 h, which hides issues from other workers. | Minor loss |
