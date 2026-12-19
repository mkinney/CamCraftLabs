---
issue: 7
summary: "nc-lint lane over CamCraft goldens and catalog: family table and seeded faults as data, all 20 rules `error`, rs274 read-back non-blocking"
---

## CamCraftLabs#7 - nc-lint lane over CamCraft goldens and catalog

Follows CamCraftLabs#1 and NeoTech/Camcraft#5884. Details and results: [`docs/nclint-lane.md`](../nclint-lane.md).

### The lane is a library module plus a CLI subcommand

**Decided.** The lane lives in the nc-lint crate as `lane.rs` (checkout walk, family lookup, lint, seeding), `lane_report.rs` (Markdown report) and `glob.rs` (path patterns). They use only `lint` and `RuleSet` from the rest of the crate. The CLI (`nc-lint lane <checkout>`) and the nightly workflow are thin wrappers around them. The harness takes a checkout path. The workflow (or `git clone` + `git checkout`) turns a git ref into a path.

**Why.** The fold-in target is a `cargo test` over the goldens. That test can call `lane::run` and `lane::seed` directly, with no CLI, no shell and no Python. The three modules carry no crate name, so they move unchanged with the rename in CamCraftLabs#10. Keeping git out of the harness means it never writes to a checkout. A path and a ref are the same input once the checkout exists.

**Dropped.** A Python or shell driver like the pilot's: it would be rewritten at fold-in. A separate `xtask` crate: one more crate for a few hundred lines. Cloning inside the harness by ref: it would need to spawn `git` from Rust, and the workflow clones anyway. A glob crate (`globset`, `glob`): one more dependency for about 20 lines of `*`/`**` matching.

**Cost to change.** Low. The lane depends on two functions of the crate. A different front end (a `cargo test`) replaces `main.rs`'s `run_lane` only.

### Post family per path is a data table; unmapped programs are reported, not failed

**Decided.** `lane/families.toml` maps path patterns to a rule set, with the first match winning. Each family also says whether its programs go into the rs274 read-back, and has a note. Every golden directory is listed by name; there is no catch-all for "other posts". A program that no family matches is listed as "not mapped" in the report. It does not fail the lane.

**Why.** CamCraft names the post by directory (`haas/`, `inch/haas/`), by file prefix (`inverted/haas_x.nc`) or not at all (top-level goldens, catalog = default Fanuc mill post). This mapping is a fact about CamCraft's test layout, not about controls, so it is data that sits next to the rule sets and moves with them. A catch-all would lint a new Haas-like directory with no rules, or a new lathe catalog case with mill rules, without anyone noticing. Listing it as "not mapped" makes it visible. Failing on it would turn every new post directory in CamCraft into a red nightly run in Labs.

**Dropped.** Reading the post from each program's header (`(VMC 3-AXIS)` is the same for Fanuc and Doosan). Reading `case.toml` / `build.camscript` in the catalog (it couples the lane to CamCraft's script format). Failing the lane on unmapped programs (see above). At fold-in this can change: there the PR that adds a post can add its family in the same change.

**Cost to change.** Low. One TOML file, read in one function (`Families::from_toml`). A JSON format (CamCraftLabs#10) changes only that reader.

### Seeded faults are data, one or more per rule, applied in memory to real goldens

**Decided.** `lane/seeded-faults.toml` holds 20 faults, one per rule. Each fault is a find/replace on a whole block (line ends included) of a real golden. The lane applies each fault to an in-memory copy and passes only if the named rule fires with severity `error`. A fault whose anchor is no longer in the golden counts as not caught and fails the lane. A unit test makes every `error` rule have a fault, and every fault name a rule of its file's rule set. The workflow also does the check through the exit code: it copies the goldens, seeds a fault with `sed`, and expects `nc-lint lane` to exit 1.

**Why.** The issue's level rule needs "a seeded-fault test" per error rule. A fault on a real golden shows that the rule fires in real post output, not only in a hand-written snippet (the unit tests already cover snippets). The pilot's fault list used line numbers, which break when a golden changes; whole-block anchors either match exactly or fail loudly. A stale anchor fails the lane on purpose: a seeded fault that silently does not apply would prove nothing.

**Dropped.** Line-number faults (pilot style). Faults on the catalog programs: they are regenerated more often than the goldens, so their anchors would go stale more often. Writing faulty copies to disk for every fault: in memory is enough to prove that the rule fires, and the one on-disk copy in the workflow proves the exit code.

**Cost to change.** Low. One TOML file and `seed`. If a CamCraft change moves an anchor, the fix is one line.

### All 20 rules stay `error`

**Decided.** No rule is demoted to `warning`. Each of the 20 rules was checked again in the knowledge graph (`kg --verified`, read-only) at its cited manual and page. Each one has a seeded fault that fires. Each one gives 0 findings on all 64 Fanuc/Haas programs of CamCraft `main` at `2c189627b`, which includes 6 goldens added since the pilot. Two rules need a second verified fact, recorded in the audit table: HAAS-NGC-MILL-05 (H0 cancels the length offset, so "non-zero H") and HAAS-NGC-MILL-09 (a "requires Z" fact for each cycle code).

**Why.** These are the three conditions of CamCraftLabs#1, and all three hold.

**Dropped.** Demoting HAAS-NGC-MILL-05 and -09 to `warning` because their cited page alone does not carry the whole rule. The added facts are verified and cited in the audit, so the rule is backed.

**Cost to change.** None. A later demotion is one `severity = "warning"` line.

### rs274 read-back: separate non-blocking job; `arc_planes` left out

**Decided.** The read-back is a separate job with `continue-on-error`. It runs `lane/readback.sh`, which copies the selected programs into a throwaway `debian:trixie` container with tar and runs `rs274` there with a D0 tool table. It then compares the result with `nc-lint readback` and the pilot's noise list. The job reads back the programs with `readback = true`. That excludes probing programs, 5-axis programs and the two `arc_planes` goldens; those are still linted. The open item from the pilot is closed: the text line before `%` in `arc_planes` comes from CamCraft's golden test (`with_synthetic_marker`), not from the post.

**Why.** The issue asks for this, and the pilot recommended it. Its result on `main` is 32,988 of 32,989 moves matched, 2 noise issues and 0 unexplained. If the two `arc_planes` goldens stayed in, the job would be red every night for a known non-bug. A noise entry for "Bad character '%'" would also hide a real post that writes text before `%`. Copying the programs in with tar, instead of cloning CamCraft inside the container, lets the job read exactly the checkout the lint job read, on a CI runner or on a remote docker host.

**Dropped.** A noise entry for the marker line (it is too broad, as above). Stripping the marker line before rs274 (it changes the input and shifts line numbers). Keeping `arc_planes` in the read-back with a red job.

**Cost to change.** Low. Taking a file out of or back into the read-back is one `readback` flag in `lane/families.toml`. If CamCraft drops the marker line, the two entries go away.
