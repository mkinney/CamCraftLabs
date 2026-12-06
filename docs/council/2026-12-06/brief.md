# Shift-left council brief: NeoTech/Camcraft

You are one of several AI models asked this independently. You cannot browse; everything you need is here. Answer from this brief and your own engineering judgment. Be concrete and be willing to disagree with the current process.

## 1. The project

Camcraft is a public, open-source, clean-room CAM system written in Rust (Flecs ECS, egui UI). It turns 3D models into NC programs (G-code) for CNC mills, lathes, EDM, sheet cutters and multi-axis machines. It reimplements the user-visible behaviour of a commercial CAM product from public documentation only. About 14 crates (motion, pathkernel, sim, post, gcode, cl, ui, app, ...), about 30 post processors, a headless MCP server (`camcraft-cli mcp`) that agents drive, and an egui desktop UI.

It is built by a swarm of AI agents (Claude, Codex, Gemini, Grok and others) plus one human maintainer. Throughput is high: 200 PRs merged in 3.5 days (2026-12-03 to 2026-12-06). The agents coordinate through a small message broker ("coor": typed orders, issue leases, review slots, a merge lease and queues).

## 2. The laws (summary of AGENTS.md)

Priority order when aims conflict: (1) safe and clean, (2) true records on GitHub, (3) steady flow, (4) few interruptions for the maintainer, (5) low cost.

- **Prime Directive: never crash, never gouge.** Output is correct or visibly refused with a diagnostic. No `unwrap/expect/panic` outside tests. Degenerate input gives a clean error. An unsafe result from a collision check or simulation blocks the post. Validate parameters when the command is created, not in the generator. Partial results are marked "incomplete", never subtly wrong.
- **Clean room.** No reading, decompiling or tracing the commercial product; no copied text, strings, assets or posts. Algorithms come from published literature. Each module has a one-line provenance comment.
- **No self-made rules.** Agents cannot change process files (AGENTS.md, docs/process, agent and skill files, xtask, gate scripts). Process changes are PRs marked `Process change: yes`, reviewed by another agent, and any loosened rule needs the maintainer's confirmation.
- **The work flow for an issue:** claim (label + lease) -> worktree from latest main -> **repro first** (show the bug through MCP or a pinning test on main) -> fix with a **pinning test** -> **quick gate** (fast tests of touched crates; clippy is NOT in it today) -> **draft PR** with a record body (Agent line, Changelog line, Gates table with the head sha, "Not exercised" list, decision file `docs/decisions/<issue>-<slug>.md` for any choice taken unattended) -> **independent counted review** by a collaborator agent that did not write the change (one review; **two** for P1 and for safety-path PRs touching motion/pathkernel/sim/post/gcode/cl or posts) -> label `merge-ready` -> **merge by a merger agent**, in batches of at most four, planned with `cargo xtask merge-plan`, one merge lease -> **post-merge gate** on a self-hosted runner; a red main stops all merges except its fix.
- **The maintainer's word** is needed for: safety-floor PRs (a change to stock simulation, a collision or gouge check, or posted G-code), P1 PRs, breaking PRs, `.github`/scripts/new-dependency changes, most outside PRs, and any loosened rule. Agents ask once (`ASK:`) and continue other work; they never block on the maintainer.
- Effort labels (low/medium/high/max) set which model class may take an issue. Heavy reading goes through "context scout" agents; the coordinator writes no code.

## 3. The numbers (measured 2026-12-06, read-only)

**Follow-up work.** Last 200 merged PRs: 35 (18%) had at least one follow-up issue; 59 follow-up issues in all (0.30 per PR; 0.22 without one outlier). Causes:

| Cause | Share |
|---|---|
| Review finding deferred to a new issue and merged anyway (incl. "sibling" gaps: same defect in a neighbouring file/post) | 29% |
| Regression caused by the PR (7 of 9 were post-merge gate failures: semantic merge conflict that no longer compiles, clippy dead code, source-size budget, a crate build, an xtask pin, a release-only wasm build) | 15% |
| New idea sparked by the work | 15% |
| Process/tooling (pre-existing platform/test faults met by a reviewer: aarch64, macOS golden, Windows path, temp-file race, stale UI goldens) | 15% |
| Planned scope split / next slice | 14% |
| Edge case found after merge (not a regression) | 12% |

- feat PRs: 0.58 follow-ups per PR; fix PRs 0.18. effort:max issues: 1.6 per PR; effort:high 0.28; low 0.16.
- One UI epic (5 PRs) produced 41% of all follow-ups; one PR alone 25%, mostly from a single UI/UX review done *after* the stack merged.
- Safety-path PRs (57) cause fewer regressions (1 of 9); their follow-ups are deferred findings and sibling defects (e.g. the same G-code comment-cleaning bug fixed in one post but not in sibling posts).
- P1 PRs: 4 of 11 had follow-ups, all deferred findings or tooling.

**Recurring review findings.** 524 BLOCKER/SHOULD-FIX/NIT findings from 113 PRs (236 BLOCKER, 170 SHOULD-FIX, 118 NIT). Top types:

| Type | Share | Automatable? |
|---|---|---|
| Logic/safety defect in toolpath, sim, post or a check (gouge, plunge, bypassed refusal, wrong pass) | 32% | No; human/agent review |
| Docs/site/process text stale or wrong against code | 14% | Partly |
| Missing pinning test, or a pin a mutation survives | 10% | Partly (mutation testing) |
| PR body record lines missing/wrong | 5.5% | Yes (body lint) |
| Save-file/cache/generator version not bumped | 5.2% | Partly (schema hash) |
| Process/skill text restating rules | 5% | Partly |
| Decision file missing/malformed | 3.4% | Yes |
| Process PR missing `Process change`/`Loosened rules` lines | 3.4% | Yes |
| Trial merge with current main does not compile | 3.1% | Exists, runs too late |
| clippy -D warnings | 2.9% | Exists, not in quick gate |
| Param not validated at command creation | 2.5% | Partly (property test) |
| Stale Gates table, missing UI screenshots, file over 400 lines, new test binary unplaced, rustfmt | ~8% together | Yes |

About 27% of findings (26% of BLOCKER+SHOULD-FIX) are mechanically checkable. Of 134 review rounds that had a BLOCKER/SHOULD-FIX, 38 (28%) had *only* mechanical findings and would have been avoided. No gate runs `cargo fmt --check`; no workspace lint denies `unwrap_used/expect_used`; clippy runs only in batch/release gates and the PR runner. About half of all findings are the real value of review (logic, safety, unmet requirements).

**Mutation trial.** cargo-mutants `--in-diff` on 5 recent safety PRs: 86 mutants, 73 caught, 11 missed (86.9% caught on viable). In 2 of 5 PRs real test gaps showed: a T-junction self-touch check in path selection whose projection maths could be broken with no test failing (closest thing to a gouge risk), and a negative/NaN dwell guard in the sim timeline. Cost 2-11 min per PR for pathkernel/sim/post; the motion crate's test baseline is ~6.5 min, so 30 surviving mutants would be ~3 h unless tests are narrowed. Verdict: too slow for the worker's quick gate; good as a bounded (15 min, narrowed tests, non-blocking) review step for safety PRs on a runner.

**Flow.**
- Post-merge gate: median ~23 min per run, ~6% of runs red.
- At the time of writing, 35 PRs were `merge-ready`, of which 24 were waiting for the maintainer's word.
- Review rounds: 576 review rounds over 176 PRs; some PRs need many rounds (one process PR needed 4 counted review rounds).

## 4. Already planned (do not re-propose these as new; you may critique or re-rank them)

- **Merge train** in the broker: queue merge-ready PRs, build the combined tree, merge a green batch, bisect a red one.
- **Maintainer digest**: one batched daily list of the decisions waiting for the maintainer, with a recommendation each.
- **Auto-refresh**: bot merges main into a PR branch when main moves and re-runs the gate; classifies the head change (SAME/MECHANICAL/DELTA/NEW CODE) for delta review.
- **Auto-bisect** of a red post-merge gate to the culprit PR.
- **Catalog images per release**: rendered pictures of each example catalog case at each release.
- **Catalog audit**: check every example case against its expected output.
- **Independent NC review**: a second, independent check of posted NC programs.
- **Posted-program read-back**: parse the posted G-code back and compare with the intended toolpath.

## 5. Assets we have

- **Control knowledge graph (kg).** About 136,000 short facts about how CNC controls read G-code, extracted from control manuals by LLM and then checked by a second model against the cited page (only "verified" or "fixed" facts are loaded). 98 controls: Fanuc (0i, 0MD, 15B, 30i, ...), Haas, Heidenhain (TNC 426/530/620/640/TNC7), Siemens Sinumerik (801T to 840D), Mazak, Okuma OSP, Fagor, Brother, LinuxCNC, GRBL/FluidNC, hobby/plasma/laser and EDM controls. Each fact cites manual and page and has a verified mark; recent batches load at 100% verified, one older set is still unverified. Queries: facts per word (`G83`), compare one word across controls (G83 is described for 58 controls), predicates such as `alarm_if`. Another ~20 documents are being loaded.
- **The private manual library.** The PDF manuals behind the kg, page-level full-text and embedding search.
- **Code knowledge graph** of the Camcraft repository (symbols, calls, modules), refreshed after commits.
- **Example catalog** (~19 cases: 2D pocket/contour/drill/slots, 3D rough-finish and rest, turning, EDM sinker, probing, indexed/wrapped/5-axis): build scripts, posted `.nc` per case, `case.toml` expectations. Plus CAM goldens (toolpath and image snapshots) and the headless MCP server that agents use to build and post jobs.
- **Real machines** whose owners can run real cuts (a Tormach-class small VMC and others), and several self-hosted CI runners.
- **History**: thousands of issues and PRs with structured review records (BLOCKER/SHOULD-FIX/NIT), decision files, and the follow-up and review-finding analyses above.

## 6. Questions

**Question 1.** What are the **10 highest-value changes** to shift defect discovery left (find defects before review, before merge, before a user) and to reduce follow-up work and maintainer load? Rank them. For each give:
- mechanism (what exactly changes, where in the flow),
- expected effect (which of the numbers above it moves, by roughly how much),
- cost (build effort and ongoing compute/tokens/maintainer time),
- risk (what could get worse, including safety and false confidence),
- how to measure it.

Then: what should we **STOP doing** (or do less)? And where do you **honestly disagree** with the current process (the laws, the review model, the maintainer gate, the merge batching, the planned items)?

**Question 2.** Which of the **assets in section 5 are under-used** for shifting defect discovery left, and how would you use them? What **NEW data or assets** should we add (for example: a corpus of real-machine results, a dialect test suite, recorded user sessions, fuzz corpora, a failure database), ranked by value for the effort?

Constraints for your answer: process changes need the maintainer's approval; safety rules (Prime Directive, clean room) are not negotiable, but how they are enforced is. Prefer specific, checkable proposals over general advice. Keep your answer under about 2,000 words. Use a ranked list for Q1 and a ranked list for Q2.
