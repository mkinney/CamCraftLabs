# Answer: openrouter-kimi

- Model id: `moonshotai/kimi-k3.1-pro`
- Route: OpenRouter chat completions (requested `moonshotai/kimi-k3.1-pro`)
- Time received: 2026-12-06 17:05 UTC
- Finish: stop; tokens in/out: 3712/15019

---

The key caveat: **removing waiting time does not automatically double throughput**; agents can work elsewhere while a PR waits. Doubling requires three things simultaneously: merge service above 130/day, substantially less repeated review per PR, and enough human decisions to supply approximately **130 × 54% ≈ 70 approvals/day**.

## Q1. Ranked changes

1. **Make the merge train the only merger, with speculative combined-tree testing.**  
   **Mechanism:** Build successive batches from merge-ready PRs, test each exact prospective main tree, commit green batches in order, and automatically bisect red batches. Do not refresh every PR whenever main moves. Target an average batch of at least 2.5 and a cycle under 25 minutes.  
   **Effect:** A 12-minute median single-PR merge gap implies only about 120/day even if continuously busy. A train delivering `2.5 PRs / 25 min` provides **144/day**. The existing median backlog of 26 supplies roughly ten such batches. Target merge-ready→merge from 2.0 h median/12.9 h p90 to below 0.5/2 h.  
   **Cost:** The largest engineering item; more parallel gate runs, but runners are idle. Minimal maintainer time after approval.  
   **Risk:** Semantic conflicts between individually green PRs; large batches can make bisection expensive. Start with two, grow to four.  
   **Measure:** Green PRs per train-hour, batch size, train-cycle p90, merge-ready backlog and age.  
   **Type:** Pure engineering.

2. **Replace head-refresh re-review with review of the actual change, plus combined-tree evidence.**  
   **Mechanism:** Reviews remain valid when main moves if the PR source head and semantic diff are unchanged. Refresh only at train entry or on a real conflict. Conflict resolutions and source edits require a scoped delta review; genuinely new code requires full review. This changes the planned auto-refresh bot substantially.  
   **Effect:** At 130/day, current rates imply **300 reviews and 127 refreshes daily**. At 1.5 reviews and 0.2 refreshes per PR, that becomes **195 reviews and 26 refreshes daily**—only 30% more reviews than today’s roughly 150/day. This attacks the reported 40% of review effort spent checking moved heads.  
   **Cost:** Medium: content-addressed diffs, broker state, reviewer tooling.  
   **Risk:** Calling a semantic conflict “mechanical” is unsafe. Carry-forward is valid only with an unchanged source diff and a green exact combined-tree gate.  
   **Measure:** Reviews/PR, refreshes/PR, review findings/PR, and post-merge escapes. Findings must not simply disappear.  
   **Type:** Loosens review-head enforcement; maintainer approval required.

3. **Run the complete post-merge step list before main, on the train tree.**  
   **Mechanism:** Include clippy/dead code, source-size budget, every crate build, release-only wasm, and other post-merge checks in the little-used PR workflow and train gate. Keep post-merge verification and auto-bisect as backstops. Sandbox untrusted fork jobs with no secrets.  
   **Effect:** Seven of nine observed regressions were post-merge gate failures. Red main consumed 6% of the sample, equivalent to roughly **4 PR/day at 65/day**, and previously reached 18.1 hours in one day. Target red main below 1%, preventing roughly 8 PR/day of loss at 130/day and much larger bad-week losses.  
   **Cost:** Medium engineering; substantially more compute, but the busiest runner is only 33% busy.  
   **Risk:** A train gate that differs from post-merge merely moves failures; fork-code execution can compromise runners unless isolated.  
   **Measure:** Red-main hours/day, failed post-merge runs, and percentage of failures first caught pre-merge.  
   **Type:** Engineering that tightens gating.

4. **Ask for maintainer decisions earlier, using an evidence digest—not a rubber stamp.**  
   **Mechanism:** Raise the decision request as soon as the PR’s class is known, in parallel with implementation and review. Digest entries should contain the head SHA, risk class, recommendation, dissent, NC/simulation evidence, and explicit approve/reject controls. A prefilled line is acceptable only after an explicit human action.  
   **Effect:** Maintainer waiting accounts for 518 PR-hours, about 20% of ready→merge waiting; 97 approvals arrived after the last merge-ready. Most of that latency can overlap other work. But even an optimistic linear model gives only `65 / 0.8 ≈ 81/day`: **the digest alone cannot double throughput**.  
   **Cost:** Small engineering; no additional decision count and potentially less context switching.  
   **Risk:** Batch approval without reading evidence. Bind approval to SHA and evidence hash; any code change invalidates it.  
   **Measure:** Decisions still requested after merge-ready, decision latency p90, and maintainer minutes/decision.  
   **Type:** Engineering/process scheduling; no approval loosening by itself.

5. **Fund actual human decision capacity: add a qualified delegate and an explicit daily budget.**  
   **Mechanism:** A second qualified maintainer may approve defined safety-floor, P1, and outside-PR classes under the same rules. Keep rule loosening and especially sensitive dependency/process decisions with the original maintainer. Use predictable decision windows plus an asynchronous queue.  
   **Effect:** At 130/day, approximately 70 approvals/day are needed. At three minutes each, that is **3.5 human-hours/day**; two people still spend about 105 minutes each. If that time is not funded, 130/day is incompatible with the current approval rules.  
   **Cost:** The expensive item: roughly 1–2 hours/day per human, plus onboarding and audits.  
   **Risk:** Inconsistent standards or delegated rubber-stamping. Sample decisions for adversarial audit. Do **not** treat unchanged catalog NC output as general proof that a safety algorithm change is safe.  
   **Measure:** Decision capacity/day, oldest pending decision, human minutes/merged PR, and audited disagreement/rework rates.  
   **Type:** Changes who decides; maintainer approval required.

6. **Let agents execute already-approved outside merges, and triage outside PRs continuously.**  
   **Mechanism:** Once a human approves an exact outside head, the merger agent may enqueue it. Humans still decide. Bots promptly identify conflicts, request specific contributor action, and close abandoned PRs after a published timeout.  
   **Effect:** Outside PRs are 67/200 merges and have 26.4 h median draft→merge. Their merge-ready→merge median is 6.7 h versus 1.0 h for collaborator PRs—a rough median-based saving of `67 × 5.7 ≈ 382 PR-hours` per equivalent sample. It also addresses the 15 outside merge-ready PRs currently aged 39 h median and 19 conflicted PRs.  
   **Cost:** Low-to-medium engineering; little extra maintainer time.  
   **Risk:** Head substitution or malicious fork changes; revalidate actor, SHA, gates, and runner isolation.  
   **Measure:** Outside merge-ready age, outside lead time, and merges executed without additional human handling.  
   **Type:** Changes who executes, not who approves; approval required.

7. **Make broker queues event-driven and instrument agent service separately from waiting.**  
   **Mechanism:** Assign review immediately when a stable draft is available; run mechanical gates, evidence generation, and review concurrently. Wake reviewers and the train on events rather than polling. Record whether each queue delay is idle work, an occupied worker, or an absent worker.  
   **Effect:** Agents account for roughly 1,850 PR-hours, 73% of ready→merge waiting, but not all is recoverable capacity. Target no-maintainer merge-ready waits from 1.1 h median/7.7 h p90 to 0.25/2 h and first-review p90 from 8.7 to 3 h. Buy more AI only if instrumentation shows occupied workers causing these queues.  
   **Cost:** Medium broker work and modest additional tokens.  
   **Risk:** Lease races and premature review of unstable code.  
   **Measure:** Queue delay by cause, worker utilization, and PRs completed per active agent-hour.  
   **Type:** Pure engineering.

8. **Expire abandoned claims and cap concealed WIP.**  
   **Mechanism:** Require heartbeats; release claims after a short heartbeat outage. A long-lived claim without a draft must publish its reproduction, blocker, or branch and explicitly re-lease. Preserve work when releasing the issue.  
   **Effect:** Claim completion was 80%; raising it to 95% yields **18.75% more PRs per started claim**, if claim initiation stays constant. It also releases 25 currently open PR-less claims aged 74 h median. This is a supply improvement, not a guaranteed 18.75% fleet-wide gain.  
   **Cost:** Very small.  
   **Risk:** Expiring legitimate long investigations; heartbeat-based expiry avoids fixed arbitrary task limits.  
   **Measure:** PR-less ended claims, stale open claims, and completed PRs/claim start.  
   **Type:** Tightens lease discipline.

9. **Add the mechanical pre-review gate, but expect modest throughput gains.**  
   **Mechanism:** Before counted review, enforce fmt, clippy, panic/unwrap lint, PR-body/decision-file lint, and other mechanical checks automatically.  
   **Effect:** It removes mechanically checkable findings, but only about 10% of reviews raise findings. If 28% of finding rounds are mechanical-only, that is roughly 2.8% of all review rounds. **This will not materially double throughput by itself.**  
   **Cost:** Small; cheap models can own lint classification.  
   **Risk:** Treating “lint clean” as substantive review.  
   **Measure:** Mechanical findings in counted reviews should approach zero; monitor total reviews/PR.  
   **Type:** Tightens pre-review quality.

10. **Make safety evidence and the second safety review genuinely different.**  
    **Mechanism:** Automatically attach affected catalog results, NC diffs/read-back, simulation verdict changes, and coverage limitations. Replace the second same-kind safety review with an adversarial MCP-driven attempt to produce a wrong path, missed refusal, or invalid posted word.  
    **Effect:** This is primarily what makes faster handling of the 115/200 safety-floor PRs defensible; their 14.8 h median lead time versus 4.1 h for normal PRs shows the opportunity. Do not count it as direct throughput.  
    **Cost:** Significant catalog and adversarial-test engineering, plus runner time.  
    **Risk:** False confidence from limited catalog coverage. Unchanged output permits a faster human decision, not automatic proof of equivalence.  
    **Measure:** Evidence-generation latency, adversarial findings, decision time, and post-merge safety escapes.  
    **Type:** Tightens safety review.

## Q2. Stop or reduce

- **Stop refreshing every branch on every main move** and fully re-reviewing merge-only heads.
- **Stop manually executing outside merges after the human decision is already recorded.**
- **Stop asking for maintainer approval only after merge-ready.**
- **Stop using a second generic review as the safety second review**; replace it, do not remove independent scrutiny.
- **Stop allowing silent stale claims and indefinite conflicted outside PRs.**
- Do not stop delta review for real edits, combined-tree testing, or post-merge verification.
- Dialect lint, mutation testing, and fuzzing are worthwhile safety projects, but there is no evidence they are immediate throughput doublers; do not put them ahead of the train and human-capacity work.

## Q3. Resources

- **Compute: change, do not buy yet.** Seven runners are only 1–8% busy and the busiest is 33% busy. Add build caches, speculative train jobs, and isolated ephemeral workers for fork code. Buy runners only if gate-queue p90 remains above roughly 10 minutes at target load.
- **AI capacity: measure before buying.** No rate-limit evidence exists, but fleet-wide utilization is unmeasured. Use cheaper models for lint, classification, and digests; retain strong models for safety and adversarial review. Purchase burst API capacity only when broker data shows saturated workers, rather than merely old PRs.
- **GitHub: change configuration, avoid unnecessary plan spending.** API quotas are far from limits. Use rulesets/CODEOWNERS and small apps for SHA-bound approvals and evidence. Evaluate GitHub merge queue against building the broker train, but operate **one train**, not two competing systems.
- **People: buy/change.** This is the clearest constrained resource. Add a qualified delegate and fund a daily decision budget. Office hours help predictability but do not create capacity. Silence, a 24-hour veto, or prefilled text must not become implicit approval.
- **Tools: build selectively.** Prioritize the train, exact combined-tree gates, semantic-diff classification, evidence cards, and queue/utilization measurement. Skip additional dashboards unless they drive a specific queue action.

## Q4. Honest disagreement

**“130 merged PRs/day” is gameable and may reward splitting rather than progress.** Track validated issues closed, change scope, revert/post-merge failure rates, safety escapes, and human minutes alongside PR count. Do not coalesce or split PRs to manipulate the metric.

The planned order should be: **train plus exact pre-merge gate → review-carry-forward/JIT refresh → human decision capacity → outside execution → smaller optimizations**. Auto-refresh as currently described would feed the self-inflicted refresh loop; auto-bisect is a backstop, not the primary fix. Finally, I would not adopt blanket evidence-based exemptions for safety-path changes after a shadow trial alone: limited NC and simulation catalogs can support a human decision, but they cannot establish semantic equivalence.
