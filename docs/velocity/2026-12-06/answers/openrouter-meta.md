# Answer: openrouter-meta

- Model id: `meta-llama/llama-4-maverick`
- Route: OpenRouter chat completions (requested `meta-llama/llama-4-maverick`)
- Time received: 2026-12-06 16:56 UTC
- Finish: stop; tokens in/out: 3626/1840

---

### Q1. Rank the 10 best changes

1. **Implement the "Gate on evidence, not on path, for the maintainer's word" proposal** (Section 4, idea 7).
   - Mechanism: Change the maintainer's gate condition for safety-path PRs to rely on evidence (unchanged catalog NC and simulation output, only adds refusals, clean reviews).
   - Expected effect: Reduce the wait for the maintainer's word for eligible PRs. Currently, 54% of merges need the maintainer's line, with a median wait of 2.2 h. Assuming 20% of these PRs are safety-path and eligible, this could reduce the total wait by ~10% (518 PR-hours * 0.54 * 0.2 = 56 PR-hours saved). This translates to an increase in merges/day.
   - Cost: Low build effort, negligible ongoing compute/tokens, some maintainer minutes for initial setup and monitoring.
   - Risk: Potential for safety issues if evidence is not correctly interpreted. Mitigated by a 2-week shadow-mode trial.
   - Measure: Track the number of PRs merged without the maintainer's word and the time saved.

2. **Merge Train** (Section 5).
   - Mechanism: Queue merge-ready PRs, build the combined tree, merge a green batch, bisect a red one.
   - Expected effect: Reduce merge-stage serialization. With a median of 26 merge-ready PRs, batching can reduce the effective merge time. Assuming a reduction in merge time by 50% due to batching, the "merge-ready → merge" stage could decrease from 2.0 h to 1.0 h, saving ~1 h per PR. This could increase throughput.
   - Cost: Moderate build effort, some ongoing compute for batch testing.
   - Risk: Increased complexity in merge logic, potential for semantic merge conflicts.
   - Measure: Track the reduction in "merge-ready → merge" time and the batch size.

3. **Maintainer Digest** (Section 5).
   - Mechanism: Provide a batched list of decisions waiting for the maintainer with prefilled `Maintainer:` lines.
   - Expected effect: Reduce the maintainer's decision time. With a median wait of 2.2 h for the maintainer's word, streamlining this process could save ~1 h per PR, reducing the total wait by ~10% (518 PR-hours * 0.5 = 259 PR-hours saved).
   - Cost: Low to moderate build effort, negligible ongoing cost.
   - Risk: Potential for maintainer fatigue if the digest is not properly prioritized.
   - Measure: Track the time taken for the maintainer to respond to the digest.

4. **Auto-refresh just-in-time** (Section 4, idea 9).
   - Mechanism: Refresh PR branches just before merge or on real conflict, rather than on every move of main.
   - Expected effect: Reduce unnecessary refreshes and re-reviews. With 196 refreshes in total and 1.36 re-reviews per PR, reducing refreshes by 50% could save ~0.7 re-reviews per PR, translating to a reduction in review effort.
   - Cost: Moderate build effort, some ongoing compute for just-in-time refresh logic.
   - Risk: Potential for merge conflicts if refresh is delayed too long.
   - Measure: Track the number of refreshes and re-reviews after implementation.

5. **Mechanical pre-review gate** (Section 4, idea 1).
   - Mechanism: Implement a gate that checks for fmt, clippy, deny `unwrap/expect`, PR-body, and decision-file lint before review.
   - Expected effect: Reduce the number of review rounds spent on mechanical issues. 27% of review findings were mechanical; reducing these could save ~0.27 reviews per PR.
   - Cost: Low build effort, negligible ongoing compute.
   - Risk: Potential for false positives if the gate is too strict.
   - Measure: Track the reduction in review rounds with mechanical findings.

6. **Run post-merge step list on PR ⊕ main before `merge-ready`** (Section 4, idea 2).
   - Mechanism: Run the post-merge gate on the PR branch merged with main before marking it merge-ready.
   - Expected effect: Catch post-merge gate failures earlier, reducing red main occurrences. Currently, red main is a significant issue, with up to 18.1 h of downtime per day.
   - Cost: Moderate build effort, some ongoing compute for additional gate runs.
   - Risk: Potential for increased compute cost and longer PR processing time.
   - Measure: Track the reduction in red main occurrences.

7. **Adversarial second safety review** (Section 4, idea 8).
   - Mechanism: Make the second safety review a different job, potentially through the MCP server.
   - Expected effect: Improve the quality of safety reviews by reducing blind spots. Currently, only about 10% of reviews raise findings.
   - Cost: Moderate build effort, some ongoing compute/tokens for additional reviews.
   - Risk: Potential for increased review time and cost.
   - Measure: Track the number of safety issues caught by the second review.

8. **Auto-bisect of a red post-merge gate** (Section 5).
   - Mechanism: Automatically bisect a failed post-merge gate to identify the culprit PR.
   - Expected effect: Reduce the time taken to identify and fix issues causing red main. Currently, red main can cause significant downtime.
   - Cost: Moderate build effort, some ongoing compute for bisecting.
   - Risk: Potential for incorrect bisection results.
   - Measure: Track the time taken to resolve red main issues.

9. **Increase AI capacity or optimize AI usage** (Section 3.5).
   - Mechanism: Either increase the AI model subscriptions/API spend or optimize the usage of AI models for different roles.
   - Expected effect: Potentially increase the throughput of PRs by reducing AI-related bottlenecks, though current data does not indicate AI capacity is the primary limit.
   - Cost: Variable, depending on the specific changes made.
   - Risk: Potential for increased cost without corresponding gain if not properly optimized.
   - Measure: Track the AI usage and cost in relation to PR throughput.

10. **Implement a PR test runner workflow more widely** (Section 3.5).
    - Mechanism: Encourage the use of the existing PR test runner workflow to test PRs before they are marked merge-ready.
    - Expected effect: Reduce the number of post-merge gate failures by catching issues earlier.
    - Cost: Low build effort, some ongoing compute for additional tests.
    - Risk: Potential for increased compute cost if overused.
    - Measure: Track the adoption and effectiveness of the PR test runner workflow.

### Q2. What should we STOP doing (or do less)?

- **Auto-refresh on every move of main**: This causes unnecessary refreshes and re-reviews. Implementing just-in-time refresh could significantly reduce this.
- **Full review after every refresh**: If a refresh results in a mechanical change, a full re-review might not be necessary.

### Q3. Which resources should we buy or change?

- **Compute (runners)**: Not a current bottleneck, but ensuring there is sufficient capacity for increased workload due to changes like merge train and pre-merge gate runs is essential.
- **AI capacity**: Not the primary limit now, but optimizing AI usage or increasing capacity if needed for future growth could be beneficial.
- **GitHub features (like merge queue or rulesets)**: Could be beneficial for streamlining processes, especially if they align with the project's needs and can reduce manual effort.
- **People / Maintainer time**: The primary limit. Streamlining the maintainer's workflow (e.g., with a maintainer digest) is crucial. Adding a second maintainer or delegate could significantly help but requires careful consideration of the additional cost and process adjustments.
- **Tools**: Any tool that can help streamline the PR process, improve review quality, or reduce manual effort is worth considering.

### Q4. Where do you honestly disagree?

- The primary focus on doubling merges per day might overlook other important metrics like the quality of merges and the maintainer's workload. Ensuring that safety and quality are not compromised is paramount.
- The current process is heavily reliant on the maintainer's decisions. While streamlining this process is essential, ensuring that safety and critical decisions are not rushed is crucial.
- Some proposed changes, like the merge train, could introduce new complexities and risks (e.g., semantic merge conflicts). These need careful evaluation and testing.

Pure engineering changes: Mechanical pre-review gate, auto-refresh just-in-time, auto-bisect, PR test runner workflow.
Tightening a rule: Adversarial second safety review.
Loosening a rule or changing who decides: Gate on evidence for the maintainer's word.
