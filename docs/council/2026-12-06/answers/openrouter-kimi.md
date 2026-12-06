# Answer: openrouter-kimi

- Model id: `moonshotai/kimi-k3.1-pro`
- Route: OpenRouter chat completions (requested `moonshotai/kimi-k3.1-pro`)
- Time received: 2026-12-06 15:19 UTC
- Finish: stop; tokens in/out: 3025/12383

---

All process/gate changes below would be `Process change: yes` and require maintainer approval. None weakens the Prime Directive or clean-room rules.

## Question 1 — ranked changes

1. **Put every deterministic check before the counted review.**  
   **Mechanism:** Extend the quick gate with `fmt --check`, cached clippy `-D warnings` for touched crates, production-target `unwrap_used`/`expect_used`/panic lints, PR-body/decision-file/process-marker lint, file/test-layout checks, schema-fingerprint/version-bump checks, and deterministic documentation checks. Full-workspace clippy remains pre-merge. Reviewers should not receive a red mechanical PR.  
   **Effect:** This directly addresses 27% of findings and the 38 review rounds containing only mechanical findings. Realistically expect 15–25% fewer review findings and most of those 38 rounds eliminated—not 28% fewer total rounds.  
   **Cost:** Roughly 3–5 days; seconds for record lint and a few cached minutes for clippy.  
   **Risk:** Lint fatigue and blanket suppressions. Require justification for suppressions; do not use LLMs to “enforce” ambiguous documentation rules.  
   **Measure:** Mechanical findings per 100 PRs, mechanical-only review rounds, and clippy/format-related red-main runs.

2. **Make trial-merge integration testing a draft-PR gate, not a late diagnostic.**  
   **Mechanism:** In a temporary worktree, merge current main, then run workspace/all-target compilation, affected feature combinations, xtask pins, source-size checks, and release-wasm where relevant. Repeat when main moves; the planned merge train remains the final authority.  
   **Effect:** Seven of nine regression follow-ups were post-merge gate failures. Most are discoverable here. This could remove up to 7/59 follow-ups and plausibly reduce red post-merge runs from about 6% to 3%.  
   **Cost:** 3–7 days plus duplicate CI compute; use path-based selection and caching.  
   **Risk:** A green result becomes stale as main advances, and compute can explode with 35 queued PRs. Only the combined train result is merge authorization.  
   **Measure:** Conflicts caught before review/merge, red-main rate, and regression follow-ups per 200 PRs.

3. **Prove pinning tests can fail, and use bounded mutation results during safety review.**  
   **Mechanism:** For bug fixes, CI applies only the test to the base revision and requires the intended failure. For safety PRs, run the proposed 15-minute, narrowed-test mutation job on a runner before review; attach surviving mutants to the PR. Require reviewers to disposition safety-relevant survivors, but do not demand zero survivors. Immediately add pins for the T-junction and NaN/negative-dwell gaps.  
   **Effect:** Targets the 10% missing/weak-pin findings. The 2/5 PRs with real gaps demonstrate value, but are too small a sample for a global defect forecast.  
   **Cost:** About a week for automation; approximately 15 runner-minutes per safety PR.  
   **Risk:** Mutation score becomes a safety proxy; equivalent mutants waste time. An 86.9% catch rate is not evidence of safe output.  
   **Measure:** Percentage of bug pins failing on base, relevant survivors receiving tests, and later defects in mutated code.

4. **Add reusable property and fuzz oracles for command creation and safety invariants.**  
   **Mechanism:** Provide common generators for NaN/infinity, negative/zero values, extreme scales, degenerate geometry, near-touch/T-junctions, axis singularities, malformed saves, and post inputs. Run short deterministic campaigns on touched crates and longer nightly campaigns. Assert: no panic; invalid commands are rejected at creation; unsafe simulation blocks posting; partial output is marked incomplete.  
   **Effect:** Directly covers the 2.5% parameter-validation findings and some of the 32% logic/safety findings, especially defects reviewers cannot enumerate manually.  
   **Cost:** 1–2 weeks for good generators; modest PR compute and larger nightly runner time.  
   **Risk:** Crash-only fuzzing misses gouges, while poorly specified properties produce false failures. Keep semantic invariants separate from crash checks.  
   **Measure:** Unique defects found before review, minimized corpus additions, and seeded-invariant violations caught.

5. **Close findings and sibling defects before calling review complete.**  
   **Mechanism:** A BLOCKER cannot be deferred. A SHOULD-FIX can be deferred only if the reviewer explicitly downgrades it with rationale and a linked issue. For every defect, use the code graph plus textual search to list sibling posts/modules and either fix them, test their immunity, or record why they differ.  
   **Effect:** Deferred findings account for 29% of follow-ups. Halving that class saves roughly 8–9 issues per 200 PRs; sibling prevention should further reduce recurring safety-post defects.  
   **Cost:** Small tooling cost; larger author/reviewer effort per affected PR.  
   **Risk:** Scope creep and enormous PRs. Timebox the sweep and use a shared fix or tightly related follow-up PR where safer.  
   **Measure:** Deferred findings per PR, repeated sibling defects, and defect-related follow-ups—not newly filed ideas.

6. **Review feature acceptance and whole epics before merging their stacks.**  
   **Mechanism:** Feature and `effort:max` work starts with a short acceptance matrix: requirement, example, refusal case, and test. UI epics receive MCP-driven screenshots and a holistic UX review on the first vertical slice, before dependent PRs merge. Split work that cannot fit this review.  
   **Effect:** Targets feat PRs’ 0.58 follow-ups/PR and `effort:max` PRs’ 1.6. Reasonable targets are 0.4 and 1.0 respectively. The UI epic’s 41% share is an outlier, not a stable forecast.  
   **Cost:** Earlier reviewer tokens and occasional rework of unmerged code.  
   **Risk:** Design-review theatre or a new coordinator bottleneck. Keep acceptance artifacts executable and timebox design review.  
   **Measure:** Follow-ups by PR type/effort and UX changes requested after stack merge.

7. **Make substantive reviews fewer, earlier, and genuinely falsification-oriented.**  
   **Mechanism:** Require author self-review against the acceptance matrix. A counted reviewer covers requirements, logic, tests, and siblings in one pass; NITs go to automation or a non-counted comment. Follow-up reviews inspect deltas plus unresolved findings. The second safety reviewer works from requirements and artifacts, not the author’s rationale, and must attempt at least one falsifying case.  
   **Effect:** Together with items 1–2, target a reduction from 3.3 to at most 2.5 review rounds/PR without increasing escapes.  
   **Cost:** Little build effort; potentially fewer total tokens.  
   **Risk:** Artificial round limits encourage rubber-stamping, and a different vendor account is not proof of independence. Do not cap necessary rounds.  
   **Measure:** Rounds/PR, late findings, and escaped defects by reviewer/model.

8. **Move maintainer decisions earlier and reduce the evidence-reading burden.**  
   **Mechanism:** Send the `ASK:` when a gated draft is technically ready, not after all reviews and `merge-ready`. Generate an approval packet containing exact safety surface, acceptance evidence, unresolved findings, mutation survivors, and affected catalog results. Bind approval to a head SHA; non-mechanical deltas invalidate it. Cap gated WIP—initially around 12—while agents continue ungated work.  
   **Effect:** Addresses 24 of 35 merge-ready PRs waiting. Targets: fewer than 12 waiting and median decision age below 24 hours. This improves flow and stale-review rework, not directly defect rates.  
   **Cost:** A few days of tooling; the same number of maintainer decisions, but less reading.  
   **Risk:** Premature or rubber-stamp approval. Never introduce timeout-based or delegated silent approval.  
   **Measure:** Waiting count/age, maintainer minutes per decision, and approvals invalidated by deltas.

9. **Make platform and test-environment faults boring CI failures.**  
   **Mechanism:** Add hermetic temp-directory/environment helpers and path-triggered aarch64, macOS-golden, Windows-path, UI-golden, and release-build smoke jobs. Run broader platform coverage nightly rather than on every PR.  
   **Effect:** Could prevent roughly half of the nine process/tooling follow-ups per 200 PRs and save reviewers from diagnosing pre-existing faults.  
   **Cost:** About a week plus existing-runner time.  
   **Risk:** Quarantining flaky tests until they are ignored. Every quarantine needs an owner and expiry; never quarantine a safety oracle.  
   **Measure:** Tooling follow-ups, flake rate, and reviewer time spent on environment faults.

10. **Re-rank existing catalog plans toward pre-merge semantic checks.**  
   **Mechanism:** Prioritize the planned **catalog audit and posted-program read-back** over release images. On safety/post diffs, use the code graph to select affected catalog cases at draft time; run the full audit nightly/release. Read posted NC back and compare motion, coordinates, modal state, refusals, and completion against intended CL/toolpaths.  
   **Effect:** Current numbers do not support a percentage forecast; this closes a presently weak correctness oracle between review and users.  
   **Cost:** Medium implementation effort, small affected-case PR cost.  
   **Risk:** Read-back can share the post’s mistaken assumptions, and goldens can ratify wrong behaviour. They are regression/semantic checks, not proof of safety.  
   **Measure:** Seeded post faults caught, affected cases executed, and time-to-detection.

### Stop doing / do less

- Stop counted reviews before mechanical gates are green, and stop spending counted rounds on NITs or record formatting.
- Stop merging unresolved BLOCKERs or treating “I filed an issue” as resolution.
- Stop fixing one generated post without a sibling sweep.
- Stop post-merge holistic UX review of already-merged epics.
- Stop treating goldens, mutation scores, or another LLM’s NC review as proof of correctness.

### Where I disagree

- **The follow-up metric is partly misleading.** New ideas and planned scope splits are 29% of follow-ups and are often desirable. Optimize escaped defects and deferred review debt separately, or agents will hide issues.
- **“Repro first” should be work-type specific.** Bug fixes need a base-failing reproduction; features need acceptance/refusal cases; documentation and pure refactors need neither an artificial bug nor a pinning test.
- **The maintainer gate is not too safe; it is too late.** The planned digest helps reading, but does not fix late requests or excessive gated WIP.
- **Batch size four is arbitrary.** Use one-PR trains for safety/cross-cutting changes and larger batches only for independent, low-risk changes. Throttle auto-refresh to active candidates. Merge trains solve integration, not weak oracles.
- **`effort:max` is not a quality strategy.** Its 1.6 follow-ups/PR suggests scope and oracle quality matter more than model class.
- Among existing plans, I would prioritize merge train plus semantic catalog audit/read-back, then auto-bisect. Release images and “independent” LLM NC review come last unless the latter has a genuinely independent executable oracle.

## Question 2 — assets and new data, ranked by value/effort

1. **History + code knowledge graph → a machine-readable failure database.**  
   Convert the 524 findings and follow-ups into records containing symptom, minimal reproduction, violated invariant, root cause, affected symbols/posts, detecting test, and detection stage. At draft time, retrieve at most three high-confidence similar failures and the sibling-symbol set; remain silent when there is no good match. This is cheap, uses already-paid-for experience, and directly supports items 5–7.

2. **New minimized fuzz/property corpus.**  
   Seed it with every mutation survivor, review escape, degenerate geometry, invalid parameter, save-version case, and platform failure. Store the smallest reproducer, not merely a random seed. Very high value for modest effort; nightly fuzzing can grow it without burdening the quick gate.

3. **Control kg + the private manual library → an executable dialect conformance suite.**  
   Add per-post minimal programs for canned cycles, modal state, units/planes, tool compensation, alarm/refusal conditions, and control options. G83’s 58-control coverage is an obvious starting matrix. Each expectation should cite manual/page and derive only from permitted public documentation. Block on verified facts only; sample their semantics manually because “verified extraction” does not mean complete control behaviour.

4. **Catalog + MCP + goldens → a versioned replay corpus.**  
   Store MCP command traces, minimal or generated geometry, parameters, CL, NC, simulation result, and semantic expectations—not just screenshots. Replay affected traces per PR and the complete corpus nightly. Add old save/cache versions and deliberate refusal cases. Goldens remain change detectors; the new semantic expectations supply correctness value.

5. **Real machines → a real-cut outcome corpus.**  
   Record NC hash, source revision, exact control/options, setup, tools, stock, dry-run/single-block results, alarms, measurements, and operator observations. Start with a small set of high-risk first-article programs rather than routine PR validation. This is the strongest external oracle but expensive and slow. Cuts must remain human-supervised with conservative limits and feed override; never let an agent autonomously validate a first-run program.

6. **Recorded user sessions, but only later and opt-in.**  
   Collect anonymized real UI/MCP workflows and where users abandon or retry them. These are valuable for UX and missing acceptance cases, but currently less valuable than executable safety oracles. More synthetic swarm sessions would mostly reproduce existing agent assumptions.
