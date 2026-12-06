# Answer: grok

- Model id: `grok-4.7`
- Route: grok CLI (`grok -p`, 1 turn, web search off)
- Time received: 2026-12-06 17:04 UTC

---

The merge counter is already in equilibrium at about **68 PRs/day** (200 merges in 70.8 h). A stable `merge-ready` pile (median 26) means arrivals and landings match. Peak days of 100–119 are backlog drawdown, paid back by days of 37–44. Making the merger faster, by itself, drains that pile and returns you to whatever the start rate is.

Sustained 130 requires about **60 more starts per day** and a land path that can absorb them without re-creating the red-main weeks (4–18 h/day halted). Mean gap now is **21.2 min** (130/day needs **11.1 min**). The best observed day is already about a 12-minute gap. You only beat that by landing several PRs per main move.

These ten are one stack. Gains overlap. Expected result if the whole stack lands: **about 100–120 sustained**, and 130 only in a week where starts/day actually rise. Train plus digest alone: a short spike, then back near 70, with a good chance of more red main.

## Q1. Ranked changes

**1. Gate the maintainer on behavior, and gate behavior on the NC record.**  
*Loosens who decides. Needs approval.*  
A required artifact, `PR ⊕ main`, stores the catalog NC diff, the stock-sim hash, and whether the only sim change is new refusals. Unchanged NC, no loosened check, clean mechanical gate, one adversarial pass: the merger may land it with no `Maintainer:` line. The line stays for a changed cut, a loosened check, P1, dependencies, process, and new dialect facts. Apply the same artifact to `pathkernel` / `motion` / `cl`, which today can change a toolpath on the “normal” clock (85/200 PRs, median 4.1 h) while a comment in a sim file waits on the safety clock (115/200, median 14.8 h).  
*Effect:* 108/200 PRs waited on a human line (518 PR-hours; median 2.2 h after the last `merge-ready`). If about half of the safety-path set is behavior-preserving, roughly 20 PRs/day leave that queue. Maintainer load falls from ~39 safety decisions/day toward ~15–20, which is what makes a higher volume compatible with a real look. Overlap with item 2 is large; together they are the stall cut from ~65 toward ~100, not a separate +30.  
*Cost:* a few days to pin the catalog diff; runners you already have (busiest is 33% busy). Minutes per decision should fall, and the count of decisions must fall.  
*Risk:* a hash that ignores a real engagement change is a silent gouge. Treat “sim unchanged” as fail-closed. Any tool failure blocks the post.  
*Measure:* share of merges with a `Maintainer:` line, from 54% to under 25%, and maintainer decisions/day under 20, with zero landed NC diffs that skipped the artifact.

**2. Deterministic just-in-time refresh. A moved head keeps its review when the PR’s own diff is unchanged.**  
*Engineering. Tightens what may skip review.*  
Stop rebasing on every main move. At train entry, a program (not a model) classifies the diff: same hunks, or a new hunk. Only a new hunk, a conflict, or a dependency/lockfile change requires a delta review.  
*Effect:* 196 refreshes on 200 PRs; re-reviews of moved heads are about 40% of 462 reviews, and only about 10% of reviews find anything. Recovering half of that agent time is on the order of **+15 starts/day** if those agents author instead. It also attacks the 12–47 min merge gaps (p90 gap 47 min) that pull the mean from the 12 min median down to 21 min.  
*Cost:* small broker change. Token use should fall.  
*Risk:* an LLM “looks mechanical” label is an unattended safety decision. Do not ship that. Mis-classified hunks are the failure mode; sample 20 SAME results a day for a week by hand.  
*Measure:* counted reviews per merge from 2.31 toward 1.3; refreshes per merge from 0.98 toward the fraction that actually conflicted (today `conflicts` is 0.29).

**3. Speculative merge train, one main move per batch.**  
*Engineering. Re-scope the planned train.*  
Build the combined tree on idle runners while the next batch is assembled. Land a green batch as **one** merge. Bisect a red one. Non-semantic PRs batch up to 4. A PR that changes NC or loosens a check lands alone, after its `Maintainer:` line.  
*Effect:* this is the only item that changes the ceiling. One land per PR at a 12 min gap caps you near **120/day**, and that number was a drawdown day. A batch of 4 every ~25 min (today’s post-merge run is median 22 min) is about 9/hour if supply exists. It will not create supply. It is what keeps a start rate of 120 from turning into a `merge-ready` pile of 50 and a refresh storm.  
*Cost:* the largest build here, on the order of one to two weeks in the broker. Compute fits on the seven runners now at 1–8% busy.  
*Risk:* two behavior-preserving patches can still interact. Keep NC-changing PRs out of batches. A train that lands before items 1, 2, and 5 will spend its time bisecting. Rollout order: pre-land gate, then diff-class, then evidence gate, then train.  
*Measure:* mean minutes per landed PR (target under 12) and red-main hours (target under 1 h/day). Batch size stays 4 until a red batch is bisected in under 45 min.

**4. More authors, against a queue setpoint.**  
*Resource change. Engineering only in the setpoint.*  
Review is not tight (first review median 0.9 h) and one host showed no rate limits, but that host is not a fleet measurement. After item 2 frees review time, point those agents at new issues. Add author capacity only while the **fresh-eligible** queue (merge-ready, review still valid, not waiting on a human) stays under about 10 and red-main stays under 5%. If the eligible queue is above 10, more authors make the refresh tax worse.  
*Effect:* this is the missing +starts. A fixed fleet that already clears easy issues in a median **3.3 h** will not invent 60 more PRs/day because the merger got quicker. Expect **+20–40/day** only if you actually add authors or reassign them, and only if issue inflow exists (see Q4).  
*Cost:* API spend. Judge it with starts/day, not with a receipt.  
*Risk:* thin PRs opened to fill the quota. Item 9 is the counterweight.  
*Measure:* PR starts/day and issue opens/day. Stop adding authors if merges rise and NC-changing landings do not.

**5. Run today’s post-merge list on the train snapshot before land.**  
*Engineering. Tightens the gate.*  
7 of 9 regressions in the earlier council were post-merge failures. Causes already seen: semantic conflicts that do not compile, clippy dead code, source-size budget, a crate build, release-only wasm. Those belong on the pre-land status, as required checks, on runners that are idle.  
*Effect:* this window lost 4.2 h/72 h (about 6%, ~4 merges/day). The previous week lost 4–18 h/day and up to 82 failed runs. Averaged across both regimes this is roughly **+10–20 merges/day**, and it is the difference between a 130-target week and a halted one. Higher land rate raises conflict odds, so this has to precede the train.  
*Cost:* runner time you are not using. The separate PR-test workflow has 10 runs total; point it at `PR ⊕ main`.  
*Risk:* a flaky pre-land check becomes the new stall. Quarantine flakes; do not rerun until green by luck.  
*Measure:* red-main hours/day and failed post-merge runs/day, next to merges/day.

**6. Auto-bisect and revert the culprit.**  
*Engineering. Planned item; keep it, do not lead with it.*  
A red main now stops every merge except the fix. Identify the PR, revert, reopen it with the log.  
*Effect:* turns a multi-hour halt into a fraction of an hour. In this window that is a handful of merges/day. On an 18 h red day it is the whole day.  
*Cost:* small once the train’s combined build exists.  
*Risk:* a revert of a stacked semantic change needs a human if the NC artifact changed. Auto-revert the rest.  
*Measure:* time from red post-merge to green main. Target under 30 min.

**7. Let the merger land ordinary outside PRs.**  
*Loosens who decides. Needs approval.*  
Outside PRs are 67 of 200 merges (median draft-to-merge 26.4 h versus 6.1 h) and the rotten queue: 15 merge-ready at a median 39 h (max 166 h), 19 in conflicts at 38 h (max 244 h). Ordinary fix/perf/refactor/docs from a fork may be agent-merged when item 1’s artifact is clean, there is no new dependency, and two reviews exist, one of them adversarial through the MCP server. Humans still land outside PRs that change NC, loosen a check, or touch process, CI, or dependencies.  
*Effect:* the cleanest extra supply that is not PR-splitting. The open outside set is about as large as one window’s outside merges. Recovering the ones dying in `conflicts` / age is plausibly **+8–12/day**. The rest is latency.  
*Cost:* adversarial review tokens. Maintainer minutes should drop.  
*Risk:* a fork crafted to pass the catalog. Fail closed on missing catalog coverage, new deps, and any NC diff.  
*Measure:* outside merge-ready age, median from 39 h to under 8 h; outside conflict count from 19 toward the collaborator scale (4).

**8. Expire claims that have no draft.**  
*Tightens a rule.*  
26 of 128 ended claims (20%) produced no PR. 25 open claims with no PR sit at a median **74 h** and hide the issue. Drop the claim at 4 h with no draft, hard-stop at 24 h (the max hold was 79 h; 99 claim-hours were wasted in-window).  
*Effect:* small, about **+3–6 starts/day**, plus those issues become visible. Not a doubling lever. Do it because it is cheap and the current lease is how work disappears.  
*Cost:* a broker timer.  
*Risk:* two agents start the same issue. A new claim lease handles that; a duplicate PR is cheaper than a 74 h lock.  
*Measure:* open claims with no PR, from 25 at 74 h to near zero over 24 h; share of claims that die, from 20% downward.

**9. Mechanical pre-gate, and a hard entrance rule for the train.**  
*Tightens. Engineering.*  
Fmt, clippy, `unwrap`/`expect` ban, PR-body lint, decision-file lint, and “repro existed on main” before `merge-ready`. The earlier council’s 27% mechanical findings matter less for volume than for train health: only about 10% of reviews find anything, so mechanical-only rounds are a few percent of review load. The entrance rule is the part that protects the metric. A PR with no pinning test and no repro does not enter the train.  
*Effect:* about **+2–4 merges/day** from fewer `needs-rework` loops (0.30 per PR; first-review to clean p90 is 13.8 h). Its real job is to stop item 4 from being gamed.  
*Cost:* low. CI you can run on idle runners.  
*Risk:* a lint that fails closed on false positives becomes a stall. Keep the new lints warning-only for three days, then required.  
*Measure:* share of review findings that are mechanical, toward zero; share of train entrants with a pinning test, at 100%.

**10. A decision budget for the residual human set, with a prefilled line.**  
*Process. Needs approval. This is the digest, shrunk.*  
After item 1, send one card per remaining decision: recommendation, evidence artifact, a `Maintainer:` line ready to accept. Cap the ask at what one person can actually read (about 15–20/day). Two fixed windows beat an always-open drip if, and only if, the queue is this small. Build this **after** the evidence gate. A digest of today’s 54% will train everyone to accept the prefilled line unread, and a twice-daily batch can raise the current 2.2 h median.  
*Effect:* cuts the p90 wait of 14.3 h on the PRs that still need a human. Throughput effect is about **+5/day** once the queue is small, mostly from fewer overnight stalls (merges already happen every UTC hour; the human does not).  
*Cost:* maintainer minutes, deliberately concentrated.  
*Risk:* rubber-stamp. If accept-as-is exceeds about 90% for two weeks, the cards are not decisions.  
*Measure:* median time from card to `Maintainer:` line, and the fraction accepted unchanged.

## Q2. Stop, or do less

- Stop full re-review when a refresh does not change the PR diff. That is about 40% of review effort for a 10% finding rate.
- Stop treating a directory (`sim`, collision, post) as the safety trigger. The dangerous artifact is the posted program and the removal sim, whatever crate wrote them.
- Stop the second review of the same kind. It shares the first review’s blind spots, and most of the 1.36 “re-reviews” per PR are moved heads plus that extra look. Replace it, on NC-changing PRs only, with one adversarial run through the MCP server. Do not add it on top.
- Stop rebasing every time main moves. 0.98 refreshes per PR, max 12, is self-inflicted work.
- Stop failing main on clippy dead code, the source-size budget, and the release-only wasm build. Run them before land. They already produced red days of 18 h and 82 failed runs.
- Stop claim leases with no draft. They hid 25 issues for a median 74 h.
- Do not put mutation testing or a G-code dialect knowledge graph on the PR path. Both were favored by the last council. Both spend the runner slack and the tokens the train needs. A nightly mutation run on main is the version that does not tax the 22-minute gate.
- Do not chase review latency. Ready to first review is already median 0.9 h.
- Do not lead with the maintainer digest. In this window the merger was almost never idle (3 gaps over 2 h, 11 h of 70.8 h). Speeding a 2.2 h human response does not cut a 21-minute mean land gap.

## Q3. Resources

**Compute: change, do not buy.** Ten self-hosted runners, busiest 33%, seven of them at 1–8%, gate queue median 0 min. The PR-test workflow has 10 runs. Spend that idle on `PR ⊕ main` and train builds. Buy more cores only after the busiest runner stays over about 70% for a week. Expected gain per dollar of new machines now is ~0.

**AI capacity: change the mix, then buy authors only against the setpoint in item 4.** No rate-limit errors on the one measured host; about 13 k output tokens and 6.7 M cache-read tokens there per merge, fleet likely 4–8×, and the other hosts were not measured. “No errors on one host” is not evidence the fleet can produce 60 more starts/day. Use a cheaper model for mechanical lint repair and card formatting. Keep a frontier model on toolpath changes and the adversarial pass. Extra subscriptions are the right buy only while fresh-eligible WIP stays under 10.

**GitHub: skip the merge-queue product; use rulesets.** The broker already has leases, a batch cap, and a `Maintainer:` rule GitHub’s queue does not understand. A ruleset that requires the pre-land checks and the evidence artifact is worth turning on, so an agent cannot bypass them. API quotas are far from limits. No plan upgrade for its own sake.

**People: change the calendar, do not hire first.** Outside PRs already have two humans allowed to merge them and still sit 39 h. Twenty ordinary outside PRs at a few minutes each is under an hour. Two scheduled blocks a day clear that queue; a third employee does not fix a queue nobody is opening. Revisit a second maintainer timezone only if, after item 1, residual decisions still show a p90 near 14 h. That second person is for coverage across hours, not for reading 74 safety PRs a day. One maintainer cannot truly review 74/day, which is what 130 merges × the current 57% safety-floor share would demand.

**Tools: build three, and nothing else.** The evidence artifact, the deterministic diff classifier, and the train/bisect in the broker. Another platform will not move the 21-minute gap.

## Q4. Disagreements

The measured verdict calls maintainer decision time the primary limit and merge serialization the secondary one. The equilibrium says otherwise. Utilization of the land step is already high (ready pile never under 6, usually ~26; idle 15% of the window). At a stable pile, throughput equals starts, about 70/day. The maintainer adds latency (2.2 h median after `merge-ready`, and the merge follows the line within a minute) and adds staleness. The maintainer is not the fuse on the daily counter until the eligible subset of that pile actually hits zero, which the moderate gaps suggest happens in stretches. Fix eligibility and landing together. Speeding the human alone lifts latency and leaves the rate near 70.

“About 130 merges/day” is the wrong target until starts are measured beside it. Median issue-open to claim is **3.3 h**, so ready issues are not sitting in a deep pool. The p90 of 202 h is a hard-issue tail, and 20% of claims die. A merger that can do 130 will be fed by thinner PRs unless issue inflow also grows. Count three numbers every day: starts, merges, and merges whose NC diff is non-empty. If the third stays flat while merges hit 130, the swarm split work to meet a quota, refresh tax and red main will rise, and safety got worse.

The planned order is wrong. A train first, then a digest of every safety-path PR, auto-refreshes on each main move, and a bisect, optimizes a queue that should first be made smaller and more trustworthy. Auto-refresh that asks a model whether a change is “mechanical” is a loosened safety rule wearing an engineering label. The digest, built against today’s 54% gate, will become a rubber stamp precisely because 2.2 h × 39 safety PRs/day cannot be real review.

The safety floor is aimed at the wrong object. Prime Directive stays. Enforcing it by path name over-controls refactors in guarded crates and under-controls geometry crates that merge on the 4.1 h clock. That hole matters more at 130/day than at 65.

Red main is described as fixed. The causes (semantic conflict, style budget, a release-only target) scale with land rate. A doubling plan that does not move those checks before land will buy back the week of 18 h halts and finish below the rate you have now.
