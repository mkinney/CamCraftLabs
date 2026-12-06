# Shift-left council: NeoTech/Camcraft, 2026-12-06

**What was done.** Eleven models got the same brief (`brief.md`, 1,853 words), each separately; none saw another's answer. Each answer is saved verbatim in `answers/` with its model id and time. The answers are verbatim except for the sanitization: the term "the private manual library" replaced a short form of that name. Nothing was posted to GitHub.

**The models:**
- Claude Opus 5.5 (this agent; it wrote its answer before reading any other).
- Claude Fable 5.2. This came through a Fable subagent, because `claude -p` needed an approval that was not available.
- Gemini 4 neon-xhigh through agy.
- Grok 4.7 through the grok CLI.
- DeepSeek v4-pro through its API.
- Six models through OpenRouter: OpenAI gpt-6.2-astra-pro, Google gemini-4-carbon, Meta llama-4-maverick, Mistral large-4-0, Qwen4-max and Kimi k3.1-pro.

**Notes:** no model failed (Mistral needed one retry with a larger token limit). OpenAI was reached through OpenRouter. Meta's answer is short and generic: counted, little weight.

## 1. Ranked ideas (duplicates merged; n = models out of 11)

The table ranks ideas by how many models proposed them, weighted by the effect the data shows. "Rules" says what the idea needs: **T** is a tightening (still a process PR and an independent review), **M** needs the maintainer because it loosens a rule or changes who decides, and **E** is engineering only (code or CI) with no rule change.

| # | Idea | n | Expected effect (from the brief's data) | Cost | First step | Rules |
|---|---|---|---|---|---|---|
| 1 | **Mechanical pre-review gate.** Add `fmt --check`, clippy `-D warnings` on the touched crates, and workspace lints that deny `unwrap_used/expect_used/panic` to the quick gate. Lint the PR body, decision file, `Process change` lines, Gates sha, size, test placement and screenshots. The broker grants no review slot while it is red, and new `#[allow]`s count as findings. | 11 | About 27% of findings. 38 of the 134 finding rounds were mechanical-only, so review rounds per PR fall from 3.3 toward about 2. It also removes the clippy and size reds. | 2–5 agent-days; 1–3 min per PR | Write `xtask pr-lint` from the finding catalog in the SL-A report. Ratchet the lints on the diff only. | T |
| 2 | **Run the post-merge step list on PR ⊕ main before `merge-ready`.** Compile, clippy, xtask pins, the size budget, and the wasm/release build when its paths are touched. A parity test checks that the lists match. | 11 | 7 of the 9 regressions. Post-merge red should fall from 6% to about 1–2%. | A few days; 5–10 runner-min per head (dedupe by tree hash) | Path-filtered `merge-tree` + check job in `pr-test.yml`. It is the cheap half of the train (#349). | E (+T to require it) |
| 3 | **No deferral of findings, and a sibling sweep.** A BLOCKER is never deferred. A deferred SHOULD-FIX needs a named reason, an owner, and ideally a failing or `#[ignore]` pin. A code-graph query lists the sibling posts and modules, and each one is fixed, shown unaffected, or recorded. | 10 | 29% of follow-ups, the largest cause, and the main cause on the safety path. Models expect it to halve. | Rule text, plus 1–3 days for the sibling query | Check recall: replay 20 past sibling follow-ups and see whether the query finds each one. | T |
| 4 | **Control-kg dialect lint and conformance suite.** Verified facts only, each failure cites manual and page, and `alarm_if` facts become negative tests. One matrix runs all ~30 posts through the same canonical cases. | 11 | Post logic and sibling defects (part of the 32% logic class). It is the deterministic core of the planned NC review (#5884). | 1–2 weeks; seconds per run | Start with the words the posts actually emit, for 6–8 controls. Report coverage, and do not count 0% coverage as a pass. | E |
| 5 | **Bounded mutation testing before review on safety PRs.** `--in-diff`, tests narrowed (by the code graph), a 15-min cap; survivors posted to the worker. | 11 | The 10% "pin missing or weak" findings. The trial found real gaps in 2 of 5 PRs. | 2–4 days; ≤15 runner-min per safety PR | Pin the two known survivors (T-junction, NaN/negative dwell) now, then add the runner job. 10 of 11 models say non-blocking; Mistral says blocking. | E |
| 6 | **Property and fuzz tests for validation at command creation.** Feed NaN, ±inf, 0, negatives and degenerate geometry to every command and assert a clean error and an empty toolpath. Keep minimized cases. | 11 | The 2.5% validation findings, part of the 12% post-merge edge cases, and the Prime Directive enforced mechanically. | About a week | One shared proptest harness over the MCP command registry. | E |
| 7 | **Affected catalog cases, NC diff and read-back on the PR, not at release.** The code graph selects the cases; normalized NC plus toolpath hash. | 10 | Wrong-pass and post regressions before merge. It is the oracle that idea 9 needs. | 2–20 min per safety PR | Move the catalog audit (#5839) and read-back (#5761) to PR time, ahead of the release images (#5835). | E |
| 8 | **Design and acceptance sheet before code for `feat`, `effort:max` and UI epics.** UX review on the first slice; a max issue must be sliced before anyone claims it. | 10 | feat runs at 0.58 follow-ups per PR, max at 1.6, and one UI epic made 41% of all follow-ups. | One light review per epic | A template of one page or less. The coordinator refuses to dispatch an unsliced max issue. | T |
| 9 | **Gate on evidence, not on path, for the maintainer's word.** A safety-path PR whose catalog NC and sim are unchanged, whose touched code the catalog covers, which strictly adds refusals, and which has two clean reviews would merge without the maintainer's word, or under a 24-hour veto in the digest. The maintainer's word stays for changed G-code semantics, loosened checks, P1, dependencies and process. | 7 | Of 35 merge-ready PRs, 24 wait for the maintainer; models expect 50–75% fewer. Dissent: OpenAI and Kimi keep the maintainer's authority and instead ask earlier, with an evidence card bound to the head; DeepSeek and Mistral narrow it only for format or tooling changes. | 3–5 days after ideas 7 and 4 | Trial it in shadow mode: label PRs "would auto-clear" for 2 weeks and let the maintainer audit the labels. | **M** |
| 10 | **Schema and version fingerprint.** Persisted structs, cache keys and generator params are hashed; a change without a version bump (or with no migration fixture) fails. | 9 | About 5% of findings. | 1–3 days | A lockfile test on the serde schemas. | E |
| 11 | **Failure database plus a checklist for each crate.** Built from the 524 findings and 59 follow-ups. The worker's and reviewer's prompts get the top 5 items for each crate; recurring mechanical items graduate into lints. | 11 (mostly in Q2) | Slowly reduces repeat classes and makes the levers measurable. | Days; a weekly refresh | Reuse the SL-A and follow-up scripts as a weekly job. | E |
| 12 | **Generate the docs and tables that go stale; lint rule restatement.** | 6 | 14% stale docs plus 5% restated rules. | About a week | `xtask docgen --check` for the MCP tool table and the post list. | T |
| 13 | **Hermetic tests and a platform matrix.** Temp dirs through `tempfile`, nightly aarch64, macOS and Windows runs, and a flake quarantine with an owner and expiry. | 6 | The 15% tooling follow-ups. | About a week plus runner time | `disallowed_methods` for `temp_dir`; one nightly matrix job. | E |
| 14 | **Pin must fail on the parent.** CI applies only the test to the base and expects an assertion failure. | 3 | Pins that do not pin. | 1 day | A CI job on `fix` PRs. | T |

## 2. Strongest disagreements with the current process

1. **The maintainer gate is defined by path, not by risk or evidence** (7 of 11). Safety-path PRs caused 1 of 9 regressions, yet they park 69% of the ready queue on one person. Several models say a daily wall of 20+ diffs leads to rubber-stamping, which is worse for safety than a narrow gate. A minority says the gate is not too safe but too late, and that the maintainer should be asked at draft time with a decision card (OpenAI, Kimi). All agree that **the digest (#351) alone does not shrink the queue**.
2. **Two reviews of the same kind are not independent** (8 of 11). Two models reading the same diff share blind spots. The proposals: give the second safety review a different job (an adversarial MCP attempt to break or gouge the change, or a conformance and siblings check), or use one review plus executable oracles (mutation, catalog diff, kg lint). Keep two full reviews for changes to gouge, collision or sim-acceptance logic and for P1.
3. **The Prime Directive is enforced by prose, not by the compiler** (6 of 11). No workspace lint denies `unwrap/expect`, and the quick gate has neither clippy nor fmt.
4. **Batches of four are arbitrary, and bulk merges without a combined-tree build cause regressions** (6 of 11). Batch size should follow risk: one PR at a time for safety and cross-cutting PRs, larger batches for independent low-risk ones.
5. **Re-rank the planned items** (8 of 11): first the train or pre-merge parity (#349) and read-back plus catalog audit at PR time (#5761, #5839); then the digest (#351); then auto-bisect (#353), which matters less once the red rate falls. Last come the release images (#5835: a release artefact, not discovery) and an *LLM* independent NC review (#5884). The NC review must be deterministic first (read-back, kg lint, open-source interpreters), with an LLM at most proposing discrepancies. **Auto-refresh (#352)** should run just in time, at train entry or on a real conflict, not on every move of main (Gemini ×2, Grok, OpenAI). A MECHANICAL refresh must not buy another counted review (Grok, Mistral).
6. **"Follow-ups per PR" is the wrong health number** (5 of 11). New ideas and planned slices (29%) are healthy. Track escaped defects, deferred review debt, red-main minutes and maintainer minutes separately.
7. Minority points: decision files only for non-routine choices and an advisory 400-line limit (DeepSeek, Qwen, Gemini-agy); a `Validated<Cmd>` type (Gemini-agy).

## 3. Stop doing (agreement count)

- Spending counted review rounds on fmt, PR-body text, decision-file shape or NITs (11).
- Deferring BLOCKER or SHOULD-FIX findings, safety siblings above all, by "filing an issue" (10).
- Finding clippy, compile, wasm or size failures for the first time in the batch, release or post-merge gate (10).
- Running a UX review after a UI stack has merged, and claiming `effort:max` issues unsliced (9).
- Treating goldens, a mutation score, image snapshots or another LLM's NC read as proof of correctness (6).
- Restating laws in skill and agent files (5).
- Merging batches that were never built as one tree (5).
- Eager auto-refresh of every PR on every move of main (4).
- Asking the maintainer about tooling and platform faults (Mistral).

## 4. Assets: use better / add next

**Use better (ranked; n = models that named it):**
1. **Control kg → dialect lint and test generator** (11). Today it is a lookup. Build it as an oracle that cites manual and page and uses verified facts only. First quarantine or re-check the one unverified older set. Treat a hit as a finding, because the facts were extracted by an LLM.
2. **Code knowledge graph → sibling lists, impact-based test selection (it narrows mutation runs and makes the motion crate affordable), and selection of affected catalog cases** (10).
3. **Review and follow-up history → failure database, a checklist for each crate, risk-based routing, and a lint catalog** (11).
4. **Example catalog + MCP → a PR-time oracle and a case × post matrix** (10). All agree that 19 cases is too few to support "output-neutral" claims, so grow the catalog by design, toward the operations × controls matrix.
5. **Real machines → a scheduled, logged protocol** (9): dry run or single block, then air or wax cut, then metal, on a fixed set of catalog cases each release. Use them only after read-back and the kg lint pass, and never to decide whether new output is safe.
6. **The private manual library → citations and dispute resolution** for kg facts and post waivers (7).

**Add next (ranked by value for effort):**
1. **Failure database / near-miss vault** (11). Each record holds the minimal MCP repro, the bad and fixed revisions, the violated invariant and its siblings. It is cheap because the data already exists.
2. **Dialect test suite from the kg** (11). Start with the posts' real target controls (Fanuc 0i/30i, Haas, LinuxCNC/GRBL, one Heidenhain, one Siemens).
3. **Degenerate-geometry and parameter fuzz corpus** (10): T-junctions, slivers, self-touching loops, NaN and extremes, with minimized crashes kept.
4. **Open-source control interpreters as executable oracles** (5: Fable, Gemini ×2, Opus, Grok implicitly). Post the program, run it through the LinuxCNC rs274 interpreter and GRBL/FluidNC simulators, and compare the motion with the CL. This catches cases where our post and our own read-back are wrong in the same way, and it is clean-room safe.
5. **Real-machine results corpus** (11): NC hash, control and options, alarms, measurements, photos. It is small and slow to build, but it is the only ground truth. Gemini-carbon suggests feeding hardware-verified quirks back into the kg.
6. **Metamorphic invariants** (3), such as transforming the part and expecting the same transform of the toolpath, or a tighter tolerance never adding a gouge; and **versioned save/cache fixtures** (3).
7. **Recorded user and agent sessions**: lowest rank for most models (8 of 11), because users are few, a reviewer running the flow is worth more, and sessions carry a privacy cost.

## 5. Three recommended next steps

1. **Build the cheap engineering levers now; they need no maintainer word** (ideas 1 engineering part, 2, 5 first step, 6, 10). Put one `xtask pr-lint` plus clippy and fmt in the quick gate, run the post-merge parity job on PR ⊕ main, pin the two mutation survivors, and add the command proptest harness. Measure for the next 200 PRs: mechanical-only rounds, post-merge red rate, and regression follow-ups.
2. **Send the maintainer one ASK with three process changes, each with its measure**: (a) the no-deferral and sibling-sweep rule (idea 3); (b) design sheets for epics and max issues, and no claim before slicing (idea 8); (c) a **shadow-mode** trial of the evidence-based gate (idea 9). In the trial, agents label which waiting PRs *would* auto-clear and why, for two weeks, and the maintainer audits the labels before any rule loosens. Also send the maintainer the re-ranking of the planned items (section 2.5).
3. **Turn the kg into an oracle.** Build `nc-lint` from verified facts for the controls the posts target, run it with affected catalog cases and read-back on every post PR, and start the failure database and the real-cut log in the same format, so each later finding becomes a test.


## 6. Added by the operator, not from the council

The operator added these after the report was written, because no model named them. Each was checked against sections 1 to 5 above. Already named there, so not repeated: the LinuxCNC `rs274` interpreter (section 4, add-next 4), property tests (idea 6), fuzz corpora (add-next 3), mutation testing with cargo-mutants (idea 5) and the `nc-lint` dialect lint (idea 4). Licences are the operator's reading and must be confirmed before use. **GPL and LGPL tools run only as separate programs, inside their own containers** (see `AGENTS.md` and the README Provenance): no vendoring, no linking.

| Tool | What it checks | Licence | How it would be used |
|---|---|---|---|
| OpenCAMLib drop-cutter | Gouge check: drops a cutter on the model and compares the toolpath heights with the surface. | LGPL | External program in a harness. It is the oracle for the `cl-check` pilot. |
| CAMotics | Cut-stock compare: simulates the posted NC on stock and compares the result with our sim. | GPL | External program only. Compare the removed volume and the final surface. |
| NIST RS274NGC reference interpreter | A second, independent reading of posted NC against the published RS274NGC behaviour. | Public domain (US government work) | Build and run as an external program on posted programs; compare the motion with the CL. |
| parry3d, FCL | Collision between holder, fixture, tool and part, including 5-axis. | Apache-2.0 (parry3d), BSD (FCL) | Test-only oracle for our own collision check, run on catalog cases. |
| Clipper2, geo, i_overlay | 2D polygon offset and boolean references for pocket and contour offsets. | Boost (Clipper2), MIT or Apache-2.0 (geo, i_overlay) | Dev-dependencies for differential and property tests of our offsets. Each new dependency is named in its PR. |
| OpenCascade `checkshape`, NIST and CAx-IF STEP corpus, admesh, Manifold | Valid solids on import; real STEP files; mesh repair and manifold checks. | LGPL (OpenCascade), public or free-to-use files (STEP corpus; check terms), GPL (admesh), Apache-2.0 (Manifold) | External programs for `checkshape` and admesh. The corpus feeds import tests. Manifold is a mesh-boolean reference. |
| OpenVDB | Voxel stock as an independent reference for the stock simulation. | MPL-2.0 | Test-only reference for the removed volume. |
| Kani | Bounded model-checking proofs of clamps and index arithmetic. | Apache-2.0 or MIT | A `cargo kani` job on small pure functions in the safety crates. |

**Labs pilots.** `nc-lint` (CamCraftLabs PR #1) is the first step of idea 4. `cl-check` is planned (see the README Utilities table); it will use OpenCAMLib and CAMotics (rows 1 and 2).
