# Answer: Claude Opus 5.5

- Model id: `claude-opus-5-5`
- Route: written directly by the council agent (this session), from brief.md only, before reading any other model's answer.
- Time: 2026-12-06 (UTC, during this run)

---

## First, what the data actually says about throughput

The brief mixes two things: **latency** (how long a PR waits) and **throughput** (merges per day). Most of the numbers are about latency.

- Days that clear a backlog reach 105–119 merges. So the merge stage can already run at about 120/day for a day. **Merge capacity is not what holds the average at 65.**
- The merge-ready backlog is stable at about 26. A stable queue means arrivals equal departures. By Little's law, 26 PRs ÷ 2.7 merges/h ≈ 9.6 h mean wait in merge-ready (the median is 2.0 h; the long tail is maintainer-gated and outside PRs).
- So the steady 65/day is roughly the rate at which **finished PRs are produced**. Cutting the maintainer wait to zero would not by itself double merges. It would empty the backlog once (one 120-day spike) and then return to about 65.

Doubling therefore needs two things together:
1. **More finished PRs per day.** That means more agent work going into new code instead of refresh, re-review and abandoned claims.
2. **A merge path that does not degrade at 2× load.** That means no more red main, no refresh storms, and a maintainer who is not a 2× bigger queue.

Here is where agent capacity is wasted today, from the data: 196 refreshes; 1.36 re-reviews per PR, of which about 90% find nothing (roughly 40% of all review effort); 20% of claims end with no PR, and 25 claims sit for 74 h with no PR; and in the week before, 4–18 h a day of red main. Removing that waste, and giving the freed capacity to workers, is the main path to 2×. The runners are 67–99% idle, so the extra builds cost nothing to buy.

## Q1. Ten changes, ranked

**1. A review binds to the change, not to the head sha. (M: changes what a counted review is)**
- **Mechanism.** Store the reviewed *diff fingerprint* (the patch-id of the PR's own changes against its merge base). On a refresh, recompute it. Same patch-id, a clean merge (no conflict hunks in files the PR touches), and a green PR ⊕ main build: the review carries over automatically. Only conflict hunks or new commits get a *delta* review, and that review covers only the delta.
- **Effect.** Re-reviews go from 1.36 to about 0.4 per PR, which removes about 190 of 462 reviews per 200 PRs (≈40% of review effort). Reviewer agents become workers: at about 2 reviews per PR, freeing 190 reviews is worth roughly 30–40 more PRs per window of 200 if they are re-tasked. That alone is about +15–20%/day.
- **Cost.** About 2 agent-days in the broker and labeller. No maintainer time after approval.
- **Risk.** A semantic conflict with a clean textual merge, where main changed something the PR relies on. Change 2 covers this; a PR ⊕ main build plus tests is a better check of that than a human-style re-read.
- **Measure.** Reviews per merged PR (target ≤1.5 normal, ≤2.5 safety). Findings per review should rise from 10%.

**2. Run a merge train on PR ⊕ main, speculatively, on the idle runners. (E; planned item: do it first)**
- **Mechanism.** Build the planned train, but run the full post-merge step list on the *candidate tree* before merge. Batch size follows risk: four to eight independent normal PRs, one at a time for safety-floor PRs. Run two or three speculative batches in parallel on the idle runners (7 of 10 are under 10% busy).
- **Effect.** Red main goes toward 0, which removes the 4–18 h/day loss seen a week ago. That loss will come back at 2× volume unless the tree is built before merge. Merging no longer waits for "a free post-merge runner before each merge". A batch merges in one step.
- **Cost.** About 1 week of build. Runner time is already paid for.
- **Risk.** Train complexity. A flaky test blocks a whole batch: quarantine flakes with an owner.
- **Measure.** Red-main hours per day (target <0.5). Merges per merger-hour.

**3. Refresh just in time, not eagerly. (E; re-scopes planned auto-refresh)**
- **Mechanism.** Never refresh a PR because main moved. Refresh only at train entry, or when the tool shows a real textual conflict. Auto-refresh does the conflict-free cases, and its classifier feeds change 1.
- **Effect.** About 196 refreshes go to a few dozen. Each refresh skipped also skips the gate run and the re-review it triggers.
- **Cost.** Small, as part of the planned items.
- **Risk.** A PR finds out about its conflict later. That is fine, because it was waiting anyway.
- **Measure.** Refreshes per merged PR (target ≤0.3).

**4. Gate on evidence, with the maintainer's decisions in two daily windows. (M)**
- **Mechanism.** The digest with prefilled lines, plus a risk class bound to the head:
  - **Class A:** catalog NC and sim output are unchanged on the affected cases, and the change only adds refusals or is a refactor. It merges under a 12–24 h veto window, which the maintainer can use but does not have to.
  - **Class B:** G-code semantics changed, a check was loosened, P1, a dependency, or CI. This still needs the maintainer's line.
  - The maintainer works the digest in two fixed windows a day, and the prefilled line takes one click.
- **Effect.** 54% of PRs are gated today. If half of them are class A, about 260 of the 518 PR-hours disappear. The gated path's 14.4 h median moves toward the 5.8 h of the ungated path. For throughput, the gain is that the backlog stops ageing, so there is less refresh churn (it compounds with changes 1 and 3). The maintainer goes from many interrupts to two 20–30 min sessions.
- **Cost.** About 1 week once the oracles exist (catalog diff, read-back). Run it in shadow mode for 2 weeks first.
- **Risk.** A false "unchanged" when the catalog doesn't cover the changed code. Require code-graph coverage of the touched symbols by catalog cases, or the PR falls back to class B.
- **Measure.**
  - Maintainer minutes per day.
  - The share of gated PRs that are class A.
  - Shadow-label agreement with the maintainer's own decisions (target ≥95% before going live).

**5. An outside-PR lane. (M)**
- **Mechanism.** Ordinary outside PRs currently wait 26.4 h draft→merge and 39 h in merge-ready, and 19 are in conflicts for 38 h. Three changes:
  - The bot refreshes outside branches where "allow edits by maintainers" is on.
  - The second human gets a daily digest of the same kind.
  - Ordinary outside docs and refactor PRs that are class A can be merged by the merger after both humans' standing approval of the class.
- **Effect.** 67 of 200 PRs are outside PRs. Cutting their median from 26 h to about 8 h does not change the agent throughput much, but those PRs are a third of the volume. Today they become stale and conflicted and cost repeated reviews.
- **Cost.** Small. It needs a decision on who may press merge.
- **Risk.** Supply-chain trust. Keep CI, scripts and dependency changes fully manual.
- **Measure.** The outside merge-ready median age (target <12 h), and outside PRs in `conflicts`.

**6. Raise the supply of PR-ready work. (E + T)**
- **Mechanism.** Keep a "ready" queue of pre-sliced issues, each with acceptance criteria and an effort label, deep enough for 130/day (≥2 days of work). Run more parallel workers on the capacity that changes 1–3 free. Use the idle runners for worker builds (shared compile cache).
- **Effect.** This is what actually moves 65 to 130. The rest only stops the waste from eating the extra capacity.
- **Cost.** Coordinator time. AI spend rises roughly linearly with PRs.
- **Risk.** Smaller PRs made only to inflate the count. Watch issues closed and lines changed, not just PRs.
- **Measure.**
  - PRs opened per day.
  - Depth of the ready-issue queue.
  - Worker idle time.

**7. Claim leases with a TTL. (T)**
- **Mechanism.** A claim expires after 4 h with no draft PR unless the worker renews it with a progress note. The broker releases it and re-queues the issue.
- **Effect.** 25 issues are hidden at 74 h, and 99 claim-hours per window are lost. Issue open → claim falls; the p90 of 202 h is partly hidden issues.
- **Cost.** 1 day.
- **Risk.** Churn on genuinely long work. The renewal handles it.
- **Measure.** Open claims with no PR older than 8 h (target 0).

**8. A mechanical gate before review. (E/T; from the earlier council)**
- **Mechanism.** fmt, clippy, the deny lints and the PR-body lint run before a review slot is granted.
- **Effect.** It removes the rounds that review only mechanics (28% of rounds with findings), and `needs-rework` goes from 0.30 to about 0.2. It adds little throughput on its own (findings are rare), but it makes change 1 safer.
- **Cost.** 3–5 days.
- **Risk.** Low.
- **Measure.** Rounds with only mechanical findings (target ~0).

**9. A second safety review that does a different job. (M)**
- **Mechanism.** Safety-path PRs need two reviews today. Replace the second full read with one review plus executable oracles: the catalog diff, read-back, bounded mutation testing, and an adversarial MCP attempt. Keep two full reviews for gouge, collision and sim-acceptance logic and for P1.
- **Effect.** Safety-floor PRs (115 of 200) take 14.8 h vs 4.1 h. Part of that is the second review. Removing it for perhaps half of them saves one review per PR on about 60 PRs.
- **Cost.** It depends on the oracles from the earlier council.
- **Risk.** Losing a human-style read where it mattered. That is why logic changes keep two reviews.
- **Measure.** Escaped safety defects (follow-ups of the regression or edge-case class on the safety path) must not rise.

**10. A live flow dashboard and fleet-wide token accounting. (E)**
- **Mechanism.** Track per day: PRs opened, merged, re-reviews, refreshes, red hours, maintainer minutes, outside age, and tokens per merged PR across all hosts.
- **Effect.** No direct effect. Without it you cannot tell whether supply or the merge path is binding next week, and AI capacity was only measured on one host.
- **Cost.** 2 days.
- **Measure.** It exists and is read.

Auto-bisect (planned) is not in my list. Once change 2 builds the tree before merge, bisecting happens inside the train, and a separate post-merge bisect is rarely needed.

## Q2. Stop
- Refreshing on every move of main, and a full re-review of an unchanged diff after a clean refresh.
- Waiting for a free post-merge runner before *each* merge. Gate the batch's tree instead.
- Holding claims without a PR or a heartbeat.
- Asking the maintainer per PR, at random times. Ask in batches, in windows, with a prefilled line.
- Treating "merged PRs/day" as the goal without a size and defect counterweight.
- Counting mechanical NITs as review rounds.

## Q3. Buy / change / skip
- **Compute: skip buying.** The busiest runner is at 33% and 7 of 10 are under 10%. *Change* how it is used: speculative train batches, PR ⊕ main checks and a shared compile cache. That is about +0 cost, and it enables changes 2 and 8.
- **AI capacity: change before you buy.** There is no rate-limit evidence (one host only), so measure the fleet first (change 10). Then move delta reviews, refresh classification, PR-body lint and claim housekeeping to cheaper models, and keep frontier models for safety reviews and hard issues. Buy more only once supply (change 6) is proven to be limited by tokens: at 2× PRs, expect about 1.6–1.8× tokens if re-reviews fall.
- **GitHub: probably skip.** The broker train is planned, and the native merge queue does not know the risk classes or the maintainer gate. Consider rulesets so that only the merger identity can merge to main, which is cheap and helps safety. Turn on "allow edits from maintainers" for outside PRs (free).
- **People / maintainer time: the best gain per cost.**
  - Two fixed decision windows per day: no money, about 518 PR-hours saved per 200 PRs.
  - A **trusted delegate for class-B decisions on non-safety outside PRs**: the second human already exists, so widen their remit.
  - Do **not** add a second safety decider until the evidence classes exist. A person deciding from diffs without oracles adds risk.
- **Tools:**
  - Build the dashboard.
  - Use patch-id-based review binding.
  - A shared build cache (sccache or similar) on the runners.

## Q4. Where I disagree
- **"Double merged PRs/day" is the wrong target.** It can be met by splitting PRs. Better targets: lead time (draft→merge median ≤4 h for both normal and safety PRs), issues closed per day, red hours ≈0, escaped defects flat, and maintainer minutes per day flat or lower.
- **The maintainer is a latency problem more than a throughput cap.** Fixing only the digest will produce one backlog-clearing spike, not 2×. The lasting gain comes from cutting refresh and re-review waste, so agents produce more.
- **The planned items are in the wrong order.** I would order them: just-in-time auto-refresh with review binding (cheap, and it frees reviewer capacity at once), then the merge train with pre-merge tree build, then the digest with evidence classes, then auto-bisect (last, and perhaps unnecessary).
- **"A review counts only for the head it reviewed"** treats a clean merge of main as if it were new code. That rule is the single largest source of wasted agent work in the data.
