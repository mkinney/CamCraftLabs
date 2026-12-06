# Answer: deepseek

- Model id: `deepseek-v4-pro`
- Route: DeepSeek API (chat completions)
- Time received: 2026-12-06 16:59 UTC
- Finish: stop; tokens in/out: 3756/16940

---

## Goal arithmetic

The sample is 200 merges in 70.8 h = **67.8 merges/day**, so doubling is **~130/day**. That means the average merge gap must fall from **21.2 min to ~11 min**. The median gap is already 12 min, so the real opportunity is the long tail: p90 merge-ready→merge 12.9 h, outside PRs 39 h median in merge-ready, maintainer p90 14.3 h, red-main stops, and refresh/re-review loops.

---

## Q1. Ranked changes

### 1. Real merge train with combined-tree gate and just-in-time refresh
**Mechanism.** Change the merger agent from sequential batches of up to four to a true server-side merge train. One lease builds a synthetic tree of main + the next N merge-ready PRs (start N=4), runs the full post-merge gate on that combined tree, merges green, bisects red. Branches are not refreshed when main moves; they are tested in the combined tree and refreshed only at train entry or on real conflict. A mechanical head movement gets a gate re-run, not another full review.

**Expected effect.** This attacks the largest wait share: ready→merge agent/serialization wait is ~1,850 PR-hours / 2,537 total, ~73%. Merge-ready→merge mean is 12.7 h; p90 is 12.9 h. A train changes the per-PR merge overhead plus the refresh/conflict loop. Refreshes were 196 for 200 PRs, and re-reviews of refreshed heads are ~40% of review effort. Realistically this can cut average merge gap from 21.2 min to ~11-13 min, which is ~110-130 PR/day.

**Cost.** Medium build effort, extra runner minutes only; runner capacity is not a limit. No maintainer time per PR.

**Risk.** A combined red tree stops a whole batch. Mitigate with small N, auto-bisect, and the PR⊕main gate from item 5.

**Measure.** Mean/p90 merge-ready→merge, refresh/PR, average merge gap, red-main hours/day.

**Type.** Engineering/process change; needs maintainer sign-off.

---

### 2. Evidence-based “class B” safety-floor merge without a blocking `Maintainer:` line
**Mechanism.** Split safety-floor PRs into class A and class B. Class B can merge without the maintainer’s line if: posted G-code semantics are unchanged or only refusals are added, stock simulation/collision output is unchanged, there are no dependency/process/P1 changes, there are two counted reviews including one adversarial review, and the full PR⊕main gate is green. Use a 24-hour maintainer veto window. Run this in shadow mode for two weeks first.

**Expected effect.** 108 of 200 PRs needed a `Maintainer:` line; 97 waited after merge-ready, median 2.2 h, p90 14.3 h, totaling ~518 PR-hours. Safety-floor PRs are 115 of 200. If half qualify as class B, that removes ~250-300 PR-hours of tail wait. This is not the whole doubling, but it removes a large maintainer tail without removing maintainer authority from real semantic changes.

**Cost.** Build the classifier and evidence card; maintainer spends minutes only on vetoes. Needs maintainer approval.

**Risk.** False “output unchanged” confidence. Mitigate with exact NC diff/read-back, simulation evidence, adversarial review, and shadow mode.

**Measure.** Share of safety-floor PRs merged as class B, maintainer wait p90, escaped NC/sim defects.

**Type.** Loosens who decides; needs maintainer approval.

---

### 3. Agent-merged ordinary outside PRs with a 48-hour human veto
**Mechanism.** Outside PRs that are not safety-floor, not dependencies, not process changes, and not P1 can be merged by the merger agent after: mechanical gate, two independent counted reviews, full PR⊕main gate, and a 48-hour human veto window. Start with an allow-list of outside contributors who have a clean history.

**Expected effect.** Outside PRs are 67/200. Their draft→merge median is 26.4 h vs 6.1 h for collaborator PRs; merge-ready outside median is 6.7 h, p90 21.2 h; open outside merge-ready are median 39 h, max 166 h. Moving ordinary outside PRs to ~8 h saves well over 1,000 PR-hours per 200-PR window and removes one of the largest p90 stalls. Throughput gain plausibly +10-20 PR/day.

**Cost.** Policy change and veto monitoring. Low per-PR cost.

**Risk.** Outside code is less trusted. Mitigate by excluding safety-path/dependency/process changes, requiring two reviews, and keeping the human veto.

**Measure.** Outside draft→merge median/p90, outside post-merge failure rate, veto rate.

**Type.** Loosens who merges; needs maintainer approval.

---

### 4. Deterministic pre-review gate
**Mechanism.** A bot rejects a PR before counted review if any of these fail: fmt, clippy, denied `unwrap/expect/panic`, PR-body elements, changelog line, gates table, decision file.

**Expected effect.** The earlier council found 27% of review findings were mechanically checkable and 28% of rounds with findings had only mechanical findings. Review findings are only ~0.10 per PR, so the direct time saving is modest, but this removes false starts and makes later automation safer. It is a prerequisite for trusting class B and outside auto-merge.

**Cost.** Low.

**Risk.** Low.

**Measure.** Mechanical findings per review, rework sets, reviews with findings.

**Type.** Pure engineering.

---

### 5. Full PR⊕main gate before `merge-ready`
**Mechanism.** Every PR must run the post-merge step list on a synthetic merge with current main before it becomes merge-ready. The merge train reuses the same combined gate.

**Expected effect.** Red main was the main loss a week earlier: up to 18.1 h/day and 82 failed runs. In the sample window it was still 4.2 h of ~72 h, ~6%. The PR runner workflow exists but is little used; runners are not loaded (busiest 33%). Adding ~28 min per PR gate is affordable and prevents most post-merge red-main stops, worth several merges/day plus avoidance of all-stop tail events.

**Cost.** Build workflow; runner minutes already available.

**Risk.** More queue time if runner load grows, but current data says it will not.

**Measure.** Red-main hours/day, post-merge failure rate, gate queue p90.

**Type.** Process tightening/engineering.

---

### 6. JIT refresh and head classification
**Mechanism.** Bot refreshes a PR branch only when it enters the train or has a real conflict. It classifies the new head as SAME / MECHANICAL / DELTA / NEW CODE; only DELTA and NEW CODE get a counted delta review.

**Expected effect.** There were 196 refreshes for 200 PRs, 0.98/PR, and re-reviews of refreshed heads take ~40% of review effort. This should drop refreshes toward ~0.2/PR and remove most mechanical re-reviews, saving agent time and reducing conflict churn.

**Cost.** Low/medium.

**Risk.** A semantic conflict can hide; the PR⊕main gate catches it.

**Measure.** Refreshes/PR, re-reviews/PR, conflict rate.

**Type.** Engineering/process change.

---

### 7. Claim lease timeout
**Mechanism.** Broker automatically releases claims with no draft PR after 6 hours, and no claim lives more than 24 hours without a PR unless the maintainer marks it held.

**Expected effect.** 20% of ended claims (26/128) ended without a PR; 25 open claims had no PR at median 74 h. That hides issues from other workers. This change reduces issue open→claim p90 of 202 h and frees several percent more useful work.

**Cost.** Trivial.

**Risk.** Agents may create draft spam to hold claims. Require a minimal worktree/draft checkpoint.

**Measure.** Stale claims >6 h, claims ending without PR, issue open→claim p90.

**Type.** Tightens a rule; needs maintainer approval.

---

### 8. Adversarial second safety review through the MCP server
**Mechanism.** The second safety review is not the same kind of code review. It is an adversarial job: an agent drives the headless MCP server, probes collision/gouge paths, checks posted G-code against a dialect knowledge graph, runs NC read-back/diff, and runs affected example-catalog cases.

**Expected effect.** This directly supports item 2. The current two same-kind reviews share blind spots. Reviews with findings are low now, so the throughput gain is indirect; the gain is safety confidence while reducing the maintainer gate.

**Cost.** Medium build effort.

**Risk.** Still not a substitute for code review; it must be paired with one normal review.

**Measure.** Adversarial findings, escaped safety defects.

**Type.** Tightens enforcement; process change.

---

### 9. Auto-triage of stale conflicted/rework PRs
**Mechanism.** Bot auto-closes or returns to draft PRs in `conflicts` for more than 48 h, `needs-rework` for more than 7 days, and stale drafts for more than 14 days, with a single comment and reopen instructions.

**Expected effect.** Open conflicts are 23 PRs, outside median 38 h, max 244 h. WIP is 115 PRs. Removing dead WIP cuts noise and reduces false “busy” load, maybe a few percent throughput.

**Cost.** Low.

**Risk.** Closing valid outside work. Reopen should be cheap.

**Measure.** Count/age of conflicted and rework PRs.

**Type.** Tightens a rule; needs maintainer approval.

---

### 10. Maintainer digest with prefilled `Maintainer:` line — but frequent
**Mechanism.** Already planned. Batch remaining class A decisions every 2-4 h, not daily. Each item has recommendation, evidence card, and a prefilled line the maintainer can accept/reject in one message.

**Expected effect.** Reduces maintainer p90 wait if the batch interval is short. Current wait after merge-ready: median 2.2 h, p90 14.3 h. A daily digest would make median latency worse; every 2-4 h can help. It saves perhaps 100-200 PR-hours.

**Cost.** Low; few maintainer minutes per day.

**Risk.** Prefilled decisions can become rubber stamps; keep the evidence card required.

**Measure.** Maintainer wait p90 for remaining gated PRs.

**Type.** Process change; already planned.

---

## Q2. What to stop doing or do less

1. **Stop full human merging of ordinary outside PRs.** The median outside merge-ready wait is 39 h; that is authority latency, not defect review. Replace with item 3.
2. **Stop auto-refreshing on every main move and full re-reviewing refreshed heads.** 196 refreshes for 200 PRs; re-reviews of refreshed heads are ~40% of review effort; only ~10% of reviews raise findings. Use JIT refresh and classified delta review.
3. **Stop open-ended claim leases.** 20% of claims end without a PR; 25 open claims have no PR at median 74 h. Auto-release after 6 h no draft.
4. **Stop same-kind second safety review.** It shares blind spots. Use the adversarial MCP review instead.
5. **Stop requiring a mandatory `Maintainer:` line for all safety-path PRs.** Reserve it for changed posted G-code semantics, loosened checks, P1, dependencies, and breaking/process changes; use evidence/veto for class B.

---

## Q3. Resources: buy, change, or skip

### Compute — **skip buying**
Evidence: 10 self-hosted runners; busiest 33% busy, next two 20-21%, rest 1-8%. Gate queue p90 11 min; post-merge run median 22 min, p90 66 min. Runners are not the limit.  
Change: run the PR⊕main gate and merge-train gate on existing runners.

### AI capacity — **skip more frontier capacity; change routing**
Evidence: no rate-limit errors on the visible host; no measured AI capacity limit. Cost is high per merged PR.  
Change: mechanical gate, refresh classification, non-safety lint, and first-pass PR-body checks should use deterministic tools or cheap models. Reserve frontier models for real delta review, adversarial safety review, and maintainer evidence summaries.

### GitHub features — **mostly skip; small change**
Evidence: API quotas far from limits; self-hosted runners; custom broker already exists.  
Change: use rulesets/branch protection to enforce the mechanical gate and merge-readiness labels. Consider GitHub merge queue only if the custom train proves fragile. Expected gain is small.

### People / maintainer time — **buy/change here first**
Evidence: maintainer is the primary tail: 54% of merges need a `Maintainer:` line; maintainer-gated PRs take 2.5× longer; outside merge-ready PRs wait median 39 h because only two humans may merge.  
Change: designate or pay a second trusted maintainer/delegate for class B vetoes and ordinary outside PRs; give the current maintainer a short daily batched decision budget with prefilled lines. This is the highest-leverage resource change.

### Tools — **build, don’t buy**
Build: evidence-card generator, NC diff/read-back, dialect lint, PR⊕main gate, refresh classifier, train/bisect tool. These are the safety mechanisms that make the looser gates acceptable.

---

## Q4. Where I disagree

1. **“Double merged PRs per day” is the wrong goal.** The medians are already fast; the problem is the tail. A better target: reduce p90 draft→merge to less than ~15 h, maintainer wait p90 to less than ~4 h, outside ordinary p90 to less than ~20 h, and red main to under ~1% while keeping safety findings flat. If that yields 100-130/day, fine. Simply optimizing merge count risks inflating low-value PRs and WIP.

2. **The planned maintainer digest is necessary but not sufficient.** The bottleneck is authority and decision latency, not formatting. If the maintainer remains the only gate and the digest is daily, it can make median latency worse. Prefilled lines help only if paired with class B pre-authorization or veto.

3. **Planned auto-bisect after red main is reactive.** It should be a backstop. The primary fix is the PR⊕main gate before `merge-ready` and the combined-tree train gate.

4. **The measured verdict calls the maintainer primary, but for doubling, merge serialization is co-primary.** The raw share of ready→merge wait is ~73% agents/refresh/merger loop, not maintainer wait. Therefore item 1 must go first; maintainer delegation alone will not double throughput.
