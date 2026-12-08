# docs/decisions - one file per PR

Each PR records the decisions that it made in its own file:

    docs/decisions/<issue>-<slug>.md      e.g. docs/decisions/2-ncfacts-schema.md for CamCraftLabs#2

The entry format follows CamCraft's `docs/decisions/README.md`: a heading, then what was decided, why, what was considered and dropped, and what it would cost to change later. CamCraft's own files write these as short bold-led paragraphs; use the same:

```markdown
## CamCraftLabs#N - <title>

**Decided.** What was chosen.

**Why.** The reason, with evidence.

**Dropped.** What was considered and not chosen, and why.

**Cost to change.** What a later change would need.
```

Only for critical decisions: the list is in [AGENTS.md](../../AGENTS.md) ("Decisions: critical ones only"). One PR, one file. A review fix on the same PR edits that PR's file, never the file of a different PR. A PR that decides nothing (a typo, a CI tweak) needs no file.

**Issue numbers.** Labs and CamCraft number their issues separately. Write each Labs reference as `CamCraftLabs#N`, never a bare `#N`. At fold-in, the CamCraft PR renames the file to `<CamCraft issue>-<slug>.md`, adds a `## #<CamCraft issue> - <title>` heading above the Labs one, and keeps the `CamCraftLabs#N` references. CamCraft's release cut then gathers the file into its `RECOMMENDED.md`.

## Decision index

| Issue | Decision | File |
|---|---|---|
| CamCraftLabs#96 | nc-lint web controls test: the picker list is derived from the engine's built-in rule sets and asserted equal to it, instead of a hardcoded six-id list, so a new set is covered the day it lands | [96-controls-list-test.md](96-controls-list-test.md) |
| CamCraftLabs#89 | Deploy of the evaluation site from GitHub Actions: rsync over ssh with a new key limited by `rrsync` to the labs folder, a `--rrsync` mode of `deploy.sh` (target only `[user@]host:`, no path), no `DEPLOY_PATH`, environment `labs-site` (main only), pinned actions, `--remap-path-prefix`, smoke test with curl; no hosting service, no `--delete` | [89-labs-site-deploy.md](89-labs-site-deploy.md) |
| CamCraftLabs#46 | nc-sim close: a decided partial-scope close (step 1 done); step 2 in CamCraftLabs#99, steps 3 to 5 in CamCraftLabs#121 | [46-close-status.md](46-close-status.md) |
| CamCraftLabs#24 | offset-check catalog cases, last slice: four comparison modes (loops, on, rings, inside), boundary kinds `circle`, `sketch` and open sides, direction left free for edge work, drills and threads listed as not an offset, shared findings form; observations for CamCraft's owner recorded, not filed | [24-offset-check-catalog.md](24-offset-check-catalog.md) |
| CamCraftLabs#6 | ncfacts-extract part 2: `verify` writes ncfacts v0 (extract's output stays a local draft), a recorded run on the public GRBL v1.1 wiki with a local and an API backend, the run merged with the committed grbl data as a CI fixture, and the live CLI output loaded by the Rust loader in CI | [6-ncfacts-extract-part2.md](6-ncfacts-extract-part2.md) |
| CamCraftLabs#44 | Discord bot: `/machinability` and `/audit` wired in as queued jobs ("working" first, then an edit), real HTTPS attachment download with `ureq`, a test that no attachment stays on disk, test-server steps written and not run | [44-discord-bot-heavy-commands.md](44-discord-bot-heavy-commands.md) |
| CamCraftLabs#88 | Support-tiers page on the evaluation site: `web = true` in folder `support/`, built by `build.sh` with the site banner and build commit, style and filter as files of the folder (`script-src 'self'`); output check exempts only the listed `.cps`/`.mch` file names, checks inline script/style of pages as strictly as prose and, in `.js`/`.css` files, flags only names with a real top-level domain; protocol-relative URLs now caught; a machine's tier counts only for the machine the report names | [88-support-page.md](88-support-page.md) |
| CamCraftLabs#88 | Publishing the evaluation pages on craftydevs.org under `camcraft/labs/` is OK'd by the repo owner; the CamCraft maintainer accepted the support page | [88-publishing-ok.md](88-publishing-ok.md) |
| CamCraftLabs#88 | Evaluation site: static folder with a computed index of the web tools only (status from issues and merged PRs, three groups), nclint-web live page, an output check for links, banner, commit and private data; `deploy.sh` copies one folder into `camcraft/labs` only, never `--delete`, run by the owner, not CI | [88-evaluation-site.md](88-evaluation-site.md) |
| CamCraftLabs#26 | Grbl-family read-back in the lane: validator of grbl-sim (Grbl's own parser in check mode) replaces the streamed simulator, M0 stripped, comparison lets a move to the reached place use no row, 9-entry noise list (error 20), non-blocking `grbl-readback` job, 70 goldens at 0 untriaged; no FluidNC or Carvera rules (no verified facts) | [26-grbl-readback-lane.md](26-grbl-readback-lane.md) |
| CamCraftLabs#9 | nc-lint Heidenhain TNC ISO (DIN/ISO) and Sinumerik 810M rule sets: an ISO block tokenizer the rule file selects, 9 Heidenhain and 13 810M rules from verified ncfacts, two new check kinds (`program_frame`, `param_range`), `same_group` reads M codes too, Klartext rule set dropped (the Klartext post has no golden under the lane roots) | [9-nc-lint-heidenhain-iso-810m.md](9-nc-lint-heidenhain-iso-810m.md) |
| CamCraftLabs#34 | Formula checks emit the shared form: `formulas::check` with 8 `FORMULA-*` rules, built in CI, sources tied to the formula records by a test, harness prints findings and writes JSON | [34-formula-check-findings.md](34-formula-check-findings.md) |
| CamCraftLabs#44 | Discord bot: `/helpwanted`, `/report`, `/ican-help` wired to the help asks of CamCraftLabs#40; links pre-fill pick-list values checked against the forms; no token, no new dependency; `/machinability` and `/audit` left | [44-discord-bot-help-commands.md](44-discord-bot-help-commands.md) |
| CamCraftLabs#22 | cl-check indexed completion: real OpenCAMLib lane for the tilt-head 3+2 catalog case, pinned clean-finding triage baseline, posted-axis/CL-axis finding in CLI and shared form, part-frame mapping for tilted findings, pure oracle-argument test, and wrong-angle plus rotated-gouge seeds; part-turning table-type 4th axis remains separate | [22-cl-check-indexed-oracle.md](22-cl-check-indexed-oracle.md) |
| CamCraftLabs#22 | cl-check lathe, second slice: separate pure-Rust 2D check (insert shape against the turned profile), insert offsets read off the posted data, per-operation windows with named unreachable points, refusal over guessing, own data in CI and the five turning catalog cases at 0 findings | [22-cl-check-lathe.md](22-cl-check-lathe.md) |
| CamCraftLabs#27 | nc-lint web: engine as WebAssembly with a hand-written C interface, plain HTML and JS, CSP plus a test for no upload, built and tested in CI, deployment steps written and not run | [27-nclint-web.md](27-nclint-web.md) |
| CamCraftLabs#9 | nc-lint Sinumerik 840D sl / 828D mill rule set: 9 rules from verified facts, rule-file `keywords` so `G41 NORM` blocks are read, lint only, 810M and Heidenhain left | [9-nc-lint-sinumerik.md](9-nc-lint-sinumerik.md) |
| CamCraftLabs#23 | cl-check multiaxis first slice: `.mch` kinematics and poses, control-style interpolation with a chord bound, parry3d gouge/holder/fixture checks, pose budget; catalog cases with meshes left | [23-cl-check-multiaxis.md](23-cl-check-multiaxis.md) |
| CamCraftLabs#22 | cl-check 3+2 and indexed 4th axis, first slice: each tool axis checked as 3-axis work in its tool frame, rotary axes and chain order from the project machine, posted axis compared with the CL axis; lathe, oracle run and report wiring left | [22-cl-check-indexed.md](22-cl-check-indexed.md) |
| CamCraftLabs#24 | offset-check pocket floors: `obj_floor` boundary from the catalog OBJ (upward faces at the floor Z, islands only where a wall rises), path compared per Z level; `2d/first-part` pocket agrees at 0.005 mm; contour-tabs, adaptive-pocket, edge-work left | [24-offset-check-pockets.md](24-offset-check-pockets.md) |
| CamCraftLabs#24 | offset-check first slice: Clipper2 (pure Rust port) and i_overlay as references, Hausdorff and loop checks, hard cases and seeded faults as data, slot case from the catalog; `geo` and C++ Clipper2 dropped | [24-offset-check.md](24-offset-check.md) |
| CamCraftLabs#8 | nc-lint rules generated from ncfacts, first slice: spec per control, three predicate kinds, `from_facts` kept in each rule, drift and staleness tests, partial lane over generated sets; 7 of 20 pilot rules covered, alarm_if left | [8-rules-from-ncfacts.md](8-rules-from-ncfacts.md) |
| CamCraftLabs#8 | nc-lint generated rules, second slice: `claims` rules (spec check plus cited, drift-watched claims) for free-text facts, `alarm_if` claims as negative tests, LinuxCNC set of 10 rules, 4 more Haas rules; 11 of 20 pilot rules covered | [8-rules-from-ncfacts-claims.md](8-rules-from-ncfacts-claims.md) |
| CamCraftLabs#10 | Fold-in crates `camcraft-nclint` and `camcraft-ncfacts`: JSON rules generated from TOML with a parity test, only CamCraft's workspace dependencies, a CI job that copies the crates into a CamCraft clone | [10-foldin-crates.md](10-foldin-crates.md) |
| CamCraftLabs#61 | Model ranking by swarm role published: matrix, CSV, method with a rerun path, review key and cleaned scripts; role case files and raw answers not published; information, not a trust rule | [61-model-ranking.md](61-model-ranking.md) |
| CamCraftLabs#19 | camcraft-audit MCP server: CamCraft passes arguments only (spike), hand-written stdio MCP, `audit_nc` on nc-lint, five `audit_project` rules from the project's own data, file access limits | [19-camcraft-audit.md](19-camcraft-audit.md) |
| CamCraftLabs#19 | camcraft-audit last slice: `audit_toolpath` over cl-check (local docker host only, the operator's harness, review fix), the posted-output checks and their guards (multi-`wcs` project, program the reader does not model exactly), the stock, cached-move and name rules, the dropped rules with the catalog evidence, the work-offset frame, the headless run driver and the recorded run | [19-audit-toolpath-posted-headless.md](19-audit-toolpath-posted-headless.md) |
| CamCraftLabs#19 | audit_project second set: stock and setup checks and finish-before-rough order from the project's own data, bounded request line reader | [19-audit-project-setup-order.md](19-audit-project-setup-order.md) |
| CamCraftLabs#19 | audit_project third set: tool rpm, feed and flute count checked against the published spindle-speed-feed relation, operation feeds above zero, stepover above the tool diameter; no value-range tables (none cited), no setting rules (absent post follows the document) | [19-audit-project-feeds-speeds.md](19-audit-project-feeds-speeds.md) |
| CamCraftLabs#40 | Support status and help asks: stored stage checked against the data, six ask types with four required fields, message script that only prints, offers kept in their own issue, generated pick-list forms with free text and candidates, machine capabilities mapped to features, materials on every tier row | [40-support-status.md](40-support-status.md) |
| CamCraftLabs#55 | mutation check: cargo-mutants `--in-diff` per touched crate in a scratch clone, safety crates first, findings in the shared form, skip rules and a replay on 11 merged PRs | [55-mutation-check.md](55-mutation-check.md) |
| CamCraftLabs#56 | Hygiene checks: one script per tool over a shared-object clone, shared findings form, semver against a fixed release type, polite cached lychee, proposed configs from a triaged baseline | [56-hygiene-checks.md](56-hygiene-checks.md) |
| CamCraftLabs#46 | nc-sim step 1 (Tormach 770MX): rules from ncfacts (unknown code = not simulated), machine values marked unconfirmed, rs274 comparison on goldens and seeded faults | [46-nc-sim-step1.md](46-nc-sim-step1.md) |
| CamCraftLabs#20 | refs and formulas part 1: 106 confirmed open-access citations, 5 formula facts with a property-tested crate, a harness against CamCraft's own functions | [20-refs-formulas.md](20-refs-formulas.md) |
| CamCraftLabs#28 | Velocity council 2026-12-06 published: answers as received apart from sanitization, ideas tracked in one checklist issue, raw data and scripts not published | [28-council-2026-12-06.md](28-council-2026-12-06.md) |
| CamCraftLabs#33 | machinability picture: own SVG from the mesh with severity colours and numbered dots, eight views, static local HTML page, MCP `render_findings` | [33-machinability-picture.md](33-machinability-picture.md) |
| CamCraftLabs#33 | machinability: STEP through an OpenCascade container, test parts from a script, own ray casting, first 13 rules as data, MCP tool `analyze_part` | [33-machinability.md](33-machinability.md) |
| CamCraftLabs#34 | cl-check emits the shared form: 5 `CLCHECK-*` rules, `--format`, seeded case per rule, README example kept equal by a test | [34-cl-check-findings.md](34-cl-check-findings.md) |
| CamCraftLabs#34 | Findings for users: one shared form (what, why, severity, suggestions, rule id), `findings` crate, renderers, nc-lint guidance for all 20 rules | [34-findings-form.md](34-findings-form.md) |
| CamCraftLabs#21 | cl-check pilot: OpenCAMLib drop-cutter path check (feed and rapids, stock to leave by grown-tool levels) as the gate; CAMotics stock check non-blocking | [21-cl-check.md](21-cl-check.md) |
| CamCraftLabs#44 | Discord bot: HTTP interactions endpoint with a signature check, commands only for merged tools, no download or deployment yet | [44-discord-bot.md](44-discord-bot.md) |
| CamCraftLabs#31 | review-card evidence cards (output diff, risk class A/B, checks, reviews) and a ratatui TUI whose sign, hold and ask are dry runs only | [31-review-tui.md](31-review-tui.md) |
| CamCraftLabs#31 | Block-character before/after toolpath plots in the card (XY feed moves, braille cells, shared scale) and the `v` view | [31-toolpath-plot.md](31-toolpath-plot.md) |
| CamCraftLabs#9 | nc-lint Mach4 mill rule set: 10 rules, one new check kind `only_g_code`, lint only (no rs274 read-back) | [9-nc-lint-mach4.md](9-nc-lint-mach4.md) |
| CamCraftLabs#58 | graphify import: node-link reader with a structural format check, name-based ncfacts-to-code linker, table pinned | [58-graphify-import.md](58-graphify-import.md) |
| CamCraftLabs#58 | graphify query: `emits` (which code names this fact) and `touches` (which facts a node names) on the linker table; `G02/G03` subjects link to both codes, dash and glued subjects stay skipped | [58-graphify-query.md](58-graphify-query.md) |
| CamCraftLabs#5 | Shift-left council 2026-12-06 published: answers as received apart from sanitization, operator's section 6 kept apart, raw data and scripts not published | [5-shift-left-council.md](5-shift-left-council.md) |
| CamCraftLabs#26 | Grbl 1.1 lint rules from verified facts (10, seeded faults); Grbl simulator read-back is a spike, not in the nightly lane because its response stream was unreliable | [26-grbl-readback.md](26-grbl-readback.md) |
| CamCraftLabs#7 | nc-lint lane over CamCraft goldens and catalog: family table and seeded faults as data, all 20 rules `error`, rs274 read-back non-blocking | [7-nclint-lane.md](7-nclint-lane.md) |
| CamCraftLabs#20 | refs tool part 2: BibTeX import (public identifier required), BibTeX export (roundtrip over all published refs), merge by DOI/arXiv/ISBN that keeps every claim and flags disagreements | [20-refs-tool.md](20-refs-tool.md) |
| CamCraftLabs#1 | nc-lint pilot: dialect rules as TOML data, rs274 read-back as a non-blocking lane | [1-nc-lint-pilot.md](1-nc-lint-pilot.md) |
| CamCraftLabs#9 | nc-lint: Tormach PathPilot and LinuxCNC rule sets (ncfacts and verified facts, small engine additions, warning when rs274 disagrees) | [9-nc-lint-pathpilot-linuxcnc.md](9-nc-lint-pathpilot-linuxcnc.md) |
| CamCraftLabs#6 | ncfacts-extract part 1: one adapter owns the fact format, stdlib Python + external tools, second-model verify, conservative audit | [6-ncfacts-extract-part1.md](6-ncfacts-extract-part1.md) |
| CamCraftLabs#26 | TinyG lint rules: 8 rules from verified facts for the tinyg post, seeded faults, no allowed-codes rule (TinyG runs M6 and G64); Carvera left, its facts name no required word | [26-tinyg-rules.md](26-tinyg-rules.md) |
| CamCraftLabs#26 | grblHAL lint rules: 13 rules from verified facts for the grblhal post, seeded faults, no allowed-codes rule | [26-grblhal-rules.md](26-grblhal-rules.md) |
| CamCraftLabs#32 | Rename kg-facts to ncfacts and kgf to ncfacts-extract; kb only for a document library | [32-ncfacts-rename.md](32-ncfacts-rename.md) |
| CamCraftLabs#25 | never-crash harness: own workspace over a read-only CamCraft clone, one target function for proptest, cargo-fuzz and corpus replay, slow jobs reported not hung | [25-never-crash.md](25-never-crash.md) |
| CamCraftLabs#2 | ncfacts v0: JSONL claims keyed by control/subject/qualifier/predicate, audited pilot export, serde loader | [2-ncfacts-schema.md](2-ncfacts-schema.md) |
| CamCraftLabs#91 | ncfacts v1: citation fields (url, printed_page, source_sha256), trust-level enum replaces verified, nc-lint citation form, CI source denylist, contributing guide | [91-ncfacts-v1.md](91-ncfacts-v1.md) |
| CamCraftLabs#39 | Support-tiers prototype: Python rules as tests, generated post list with the CamCraft commit, software checks apart from the tier, form plus intake script, local static page | [39-support-tiers.md](39-support-tiers.md) |
| CamCraftLabs#2 | ncfacts full export: 92 more controls in 7 batches, pilot audit rules, one decision file per batch | [2-ncfacts-batch-1.md](2-ncfacts-batch-1.md) |
| CamCraftLabs#2 | ncfacts merge CLI: claims unioned by key, disagreements flagged and kept, coverage per control | [2-ncfacts-merge.md](2-ncfacts-merge.md) |
| CamCraftLabs#107 | First two accepted support reports (Tormach PathPilot, CamCraftLabs#107 and CamCraftLabs#109, Silver), status row moved to measured part | [107-first-support-reports.md](107-first-support-reports.md) |
| CamCraftLabs#5 | Council 2026-12-06 outcome report for both councils (CamCraftLabs#5, CamCraftLabs#28): DONE, FILED or DROPPED for each idea, five new issues, process ideas left to the CamCraft maintainer | [5-council-outcome.md](5-council-outcome.md) |
