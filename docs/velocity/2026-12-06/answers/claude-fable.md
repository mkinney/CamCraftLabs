# Answer: claude-fable

- Model id: `claude-fable-5-2`
- Route: a fresh Claude Code subagent running on the Fable model, given only brief.md (same route as the shift-left council, where `claude -p --model claude-fable-5-2` was refused for needing approval)
- Time received: 2026-12-06 ~17:00 UTC

---

# Velocity council answer

## Bottom line

In steady state, merges per day equal ready PRs arriving per day. The merge-ready backlog (median 26) is about 10 hours of output, so draining it is a one-day gain, not a doubling. The 100–119 days show the merge mechanics already reach about 110/day when decisions arrive in bulk. Sustained 130/day needs four things together:

- **Maintainer decisions must not scale with volume.** Today that is 108 lines in 70.8 h, about 37/day; at 130/day and 54% it would be about 70/day.
- **Agent effort must move from re-review to authoring.** Refresh re-reviews are about 40% of review effort.
- **Inflow must reach about 135 ready PRs/day.** The brief does not measure inflow at all.
- **Red main must stay near zero.**

## Q1. Ranked changes

**1. Evidence-gated maintainer word.** *Loosens a rule; needs the maintainer.*
- **Mechanism:** a bot builds PR ⊕ main and diffs catalog NC across all posts plus simulation and collision output. Class A (byte-identical, or only new refusals) merges on two clean reviews under a 24 h veto. Class B (any changed NC, loosened check, P1, dependency, process) keeps the word. Class A also requires that the changed lines are executed by at least one catalog case; otherwise the PR is Class B.
- **Effect:** 57.5% of PRs are safety floor (115 of 200) and 54% need a line. If half are Class A, lines at 130/day are about 35/day, the same as today. It also removes up to half of the 518 PR-hours of maintainer wait. The Class A share is unknown; one week of shadow mode gives it.
- **Cost:** 1–2 weeks to build the harness; runner time is available; about 5 maintainer minutes a day on the veto list.
- **Risk:** catalog gaps produce a false "unchanged". The coverage condition is the guard.
- **Measure:** share of merges needing a line falls from 54% to 25% or less, with zero vetoes or reverts on Class A.

**2. Bind the review to the PR's diff, not the head.** *Loosens a rule.*
- **Mechanism:** a review stays valid when the refresh is conflict-free, main has not changed a file or symbol the PR touches (code graph), and the combined-tree gate is green. A delta review is needed only for hand-resolved conflicts or an overlap.
- **Effect:** removes most of the roughly 185 refresh re-reviews per 200 merges, about 60 a day. If a review costs a quarter of a PR's tokens (my assumption), that frees capacity for about 15 PRs/day. Reviews per PR drop from 2.31 to about 1.4.
- **Cost:** small; a range-diff plus a graph query.
- **Risk:** a semantic conflict that compiles and passes. On safety paths the NC diff from item 1 on the combined tree covers this better than a re-review does.
- **Measure:** reviews per PR at 1.5 or less; refreshes per PR from 0.98 to 0.3 or less.

**3. Merge train, redesigned.** *Planned; engineering, but a batch above four is a rule change.*
- **Mechanism:** the train merges into a temporary ref and never pushes main into PR branches. It runs the full post-merge step list before merging, with batches of up to eight and bisection on red.
- **Effect:** red main cost 6% in the sample and 4–18 h/day the week before; target under 1%. That is about +4/day in normal weeks and removes the 37–44 days. Capacity is fine: at a 22 min median gate, 65 batches/day × 4 is 260/day; at the p90 of 66 min it is only 87/day, hence batches of eight or two lanes.
- **Cost:** 1–2 weeks; runners are at most 33% busy.
- **Risk:** one flaky test ejects good PRs, so it needs a flake quarantine.
- **Measure:** red-main hours/day; ejection rate under 5%.

**4. Raise inflow.** *Tightens a rule.*
- **Mechanism:** a claim with no draft PR after 4 h auto-releases. Release the 25 stale claims (median 74 h) now. Reassign reviewer agents freed by item 2 to issue work. Measure the depth of the ready-unclaimed issue queue.
- **Effect:** 20% of claims end without a PR. The 3.3 h median from open to claim suggests good issues are taken quickly, so issue supply may be the next limit; 130/day needs about 135 actionable issues a day.
- **Cost:** small.
- **Risk:** churn on hard issues; escalate effort rather than re-claim.
- **Measure:** PRs opened per day (not tracked today), and zero stale claims.

**5. Outside PRs: separate the decision from the button.** *Changes who acts; needs the maintainer.*
- **Mechanism:** either human writes a sha-pinned `Maintainer: merge <sha>` line and the merger merges through the train. After 12 h in `conflicts` or `needs-rework`, the fleet fixes the PR on a takeover branch that preserves authorship.
- **Effect:** outside PRs are 33% of merges and their inflow costs the fleet no authoring. 48 are stuck now (15 merge-ready at 39 h, 19 conflicts, 14 needs-rework), about 0.7 day of output. Merge-ready → merge should fall from 6.7 h towards 1 h.
- **Cost:** small.
- **Risk:** less human attention on outside code. The word stays human and pinned to a sha.
- **Measure:** outside merge-ready median age from 39 h to under 8 h; outside conflicts from 19 to under 5.

**6. Maintainer digest.** *Planned; engineering.*
- **Mechanism:** two fixed windows a day, sorted by evidence class, with the NC diff inline.
- **Effect:** line latency p90 falls from 14.3 h to about 6 h, and the backlog from 26 to about 10, which means fewer refreshes. It adds no throughput by itself.
- **Risk:** this is the biggest safety risk on the list. Prefilled lines at 37–70 a day turn the word into a click. Ship it only together with item 1.
- **Measure:** maintainer minutes/day, and the share accepted unchanged. Above 95% means the gate decides nothing.

**7. Mechanical pre-review gate plus the PR ⊕ main quick gate at ready.** *Tightens a rule.*
- **Effect:** 27% of findings are mechanical, so needs-rework should fall from 0.30 to about 0.2 per PR, and the first-to-clean review p90 of 13.8 h shrinks.
- **Cost:** 130 PRs × 1.5 heads × 28 min is about 91 runner-hours a day, against 240 available.
- **Risk:** low.
- **Measure:** share of review rounds with only mechanical findings from 28% to under 5%.

**8. Conflict-aware dispatch.** *Engineering.*
- **Mechanism:** the coordinator does not run two issues that touch the same symbols at once, and splits hot files that hit the source-size budget.
- **Effect:** conflicts fall from 0.29 per PR to about 0.15, and the 12-refresh tail goes away.
- **Risk:** hot areas get serialized.
- **Measure:** conflicts per PR.

**9. Auto-bisect plus auto-revert.** *Auto-bisect is planned; auto-revert changes who decides.*
- **Mechanism:** the culprit is reverted within one gate cycle and re-queued. Nobody fixes forward on a red main.
- **Effect:** caps each red episode at about 45 min.
- **Risk:** a revert of posted-G-code changes must itself pass the gate.
- **Measure:** median red episode length.

**10. Make the second safety review an adversarial MCP job.** *Tightens a rule.*
- **Effect:** no throughput gain. It is the compensating control that makes items 1 and 2 defensible.
- **Cost:** about the same tokens as today's second review.
- **Measure:** findings per second review compared with today.

## Q2. Stop or do less

- **Delta reviews of mechanically refreshed heads.** They cost about 40% of review effort and find almost nothing.
- **Auto-refresh on every move of main.** It is infeasible: 65 merges/day × 35 merge-ready PRs is about 2,275 gate runs a day, or about 830 runner-hours against 240. Refresh only inside the train.
- **Path-based safety classification.** A "floor" that catches 57.5% of PRs is not a floor.
- **The human button press on outside PRs.** Keep the decision, drop the click.
- **Fix-forward on red main.**
- **Claims without a heartbeat.**
- **A second review that repeats the first.**
- **Counting merges as the goal**, as explained in Q4.

## Q3. Resources

- **Compute: skip.** Ten runners, the busiest at 33%. Items 3 and 7 fit in the existing capacity. Add a shared compile cache only if the train's p90 stays at 66 min.
- **AI capacity: measure before buying.** Only one host is visible. Its 6.7 M cache-read tokens against 13 k output tokens per PR is a 500:1 ratio, so agents mostly re-read context. Fix that first (scouts, shorter sessions, less polling). Move mechanical lint, refresh classification and body lint to cheap models, and keep frontier models for authoring and safety review. Doubling output roughly doubles spend unless item 2 lands.
- **GitHub: change.** If the repository is org-owned, the native merge queue does item 3 (temporary merge refs, batching, ejection) for free; evaluate it before building a train in the broker. Add rulesets that require the evidence check and the sha-pinned line as status checks.
- **People: change, not buy.** The need is fewer decisions, not more maintainer hours. Give the second human the word for Class B outside PRs. Set two decision windows a day and a budget of about 30 decisions a day. If shadow mode shows Class B above that, a delegate is needed, and that is the real ceiling.
- **Tools: buy or build three.** The catalog NC-diff harness (the highest-value item), fleet-wide token and capacity telemetry, and a flow dashboard showing PRs opened per day, ready-issue queue depth and decisions per day.

## Q4. Disagreements

- **The verdict in 3.7 conflicts with the table in 3.4.** Agents account for 73% of waiting and the maintainer for 20%. More importantly, waiting hours are not a throughput limit. Cutting latency raises merges per day only where it frees agent capacity or stops PRs rotting. The brief never reports PRs opened per day or the depth of the issue queue, so the primary limit is unproven. My bet is inflow plus rework, capped by maintainer decision count.
- **The review numbers are inconsistent.** 0.10 reviews with findings per PR is 20 reviews, about 4% of 462, not 10%. And 60 `needs-rework` sets exceed either figure. Fix the measurement before tuning review rules on it.
- **"Double merges per day" can be gamed.** Smaller PRs would hit it. With 57% of PRs on the safety path and one human, doubling the count without item 1 doubles rubber-stamping, which lowers safety while every rule is still formally followed. A better goal is issue open → merge time (median 23.7 h, p90 270 h) together with the escaped-defect rate and maintainer minutes per day.
- **Order of the planned work.** I would do the evidence gate in shadow mode and the diff-bound review first, then the train, then the digest. I would drop standalone auto-refresh. A digest before the evidence gate makes the maintainer's word cheaper without making it rarer.
- **Shadow trial length.** One week covers about 450 PRs, which is enough.
- **Batch cap of four.** It is too low at the p90 gate time.
