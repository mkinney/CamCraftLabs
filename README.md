# CamCraftLabs

Utilities and experiments for [CamCraft](https://github.com/NeoTech/Camcraft), a clean-room CAM (computer-aided manufacturing) system in Rust. CamCraft turns 3D models into NC programs (G-code) for CNC machines. Code here is proved first, then folded into CamCraft when it is useful.

## Utilities

| Utility | What it does | State |
|---|---|---|
| [`nc-lint`](#nc-lint) | Checks a posted NC program against the rules of its control, and compares it with an independent interpreter | Pilot, nightly lane and generated rule sets for 15 controls: Fanuc, Haas mill, Haas lathe, PathPilot, LinuxCNC, Grbl, grblHAL, Mach3, Mach4, Centroid CNC12, Brother SPEEDIO, TinyG, Sinumerik 840D sl / 828D, Sinumerik 810M and Heidenhain TNC ISO (CamCraftLabs#1, #7, #9, #125, #363). The Grbl read-back stopped after the spike; CamCraftLabs#26 stays open |
| [`nclint-web`](docs/nclint-web.md) | nc-lint as a static web page (WebAssembly): paste or drop a program, pick the control, get findings with document and page; nothing is uploaded | Live: [labs.craftydevs.org/nclint-web/](https://labs.craftydevs.org/nclint-web/) (evaluation build; CamCraftLabs#27, CamCraftLabs#96) |
| [`findings`](#findings-shared-form) | The one report form that all tools share | nc-lint, cl-check, machinability and the formula checks emit it. CamCraftLabs#34 (closed): every generated nc-lint rule has a `why` in its spec; whether `impact` and suggestions are complete for all 140 rules remains open and no issue tracks that yet; the review-tui and web pages read the JSON form (CamCraftLabs#31, #27) |
| [`ncfacts`](#ncfacts) | Verified control facts as data files, with a Rust loader | Merged: 96 controls. More controls and the merge tools remain (CamCraftLabs#2) |
| [`ncfacts-extract`](#ncfacts-extract) | Turns a control manual (PDF or scan) into `ncfacts` on your own computer | In review ([PR #106](https://github.com/mkinney/CamCraftLabs/pull/106); CamCraftLabs#6) |
| [`camcraft-audit`](#camcraft-audit) | An MCP server that audits posted programs, saved projects and toolpaths | `audit_nc`, `audit_project` (28 rules) and `audit_toolpath` built and on main; headless run against a build and the toolpath run over the pilot containers recorded (CamCraftLabs#19). A recorded run inside a real CamCraft waits for CamCraft's external-server wiring (CamCraft #3813) |
| [`nc-sim`](#nc-sim) | Data-driven simulator of an NC control; first machine Tormach 770MX, second control LinuxCNC from data only | Step 1, the motion model with cycle time, and a second control (LinuxCNC, `--machine linuxcnc-3axis`) merged. Real-machine runs and collision remain (CamCraftLabs#99, CamCraftLabs#121) |
| [`cl-check`](#cl-check) | Independent gouge check of 3-axis toolpaths | Pilot merged ([report](docs/clcheck-report.md)). Tilt-head 3+2 indexed OpenCAMLib lane and lathe (`cl-check lathe`) merged (CamCraftLabs#22). Simultaneous 4/5-axis (`cl-check multiaxis`, parry3d): first slice, catalog cases, project shapes, triage, table-table proof, seeded faults (with a spindle-body touch) and the fold-in crate `camcraft-clcheck` merged (CamCraftLabs#23, CamCraftLabs#95); the catalog lane's Actions triggers wait for the maintainer's approval (CamCraftLabs#95) |
| [`offset-check`](#offset-check) | Independent check of CamCraft's 2D offsets against Clipper2 and i_overlay | Slot case, hard cases, seeded faults and first-part pocket merged; all `2d/*` catalog cases, sketch fixtures and the shared findings form in review (CamCraftLabs#24) |
| [`schema-fingerprint`](#schema-fingerprint) | Hashes the shape of CamCraft's saved project types and flags a change with no version bump or migration fixture | Command, manifest, shared findings and 20-merge replay recorded; CI lane added (CamCraftLabs#116) |
| [`never-crash`](#never-crash) | Property and fuzz tests for CamCraft's never-crash rule | Merged, runs nightly (CamCraftLabs#25) |
| [`mutation-check`](#mutation-check) | Asks whether the tests of a CamCraft PR would notice a wrong changed line | Merged (CamCraftLabs#55) |
| [`pin-check`](#pin-check) | Asks whether a fix PR's new tests fail on the PR's base commit: a test that passes before the fix does not pin it | In review ([PR #145](https://github.com/mkinney/CamCraftLabs/pull/145); CamCraftLabs#115), with a replay on 10 merged fix PRs |
| [`hygiene`](#hygiene) | Links, spelling, licences, advisories and semver checks over a CamCraft ref | Merged, with a [baseline report](docs/hygiene-baseline.md) (CamCraftLabs#56) |
| [`pr-lint`](#pr-lint) | Mechanical pre-review checks of a pull request: body, decision file, file sizes, forbidden Rust APIs | New (CamCraftLabs#114) |
| [`flow-telemetry`](#flow-telemetry) | Read-only flow numbers of a repository's pull requests for a date range, as Markdown: time in each state, the merge-ready queue, reviews per PR, red-main minutes; two ranges side by side; roles, never names | New (CamCraftLabs#118), with a [sample week of NeoTech/Camcraft](docs/velocity/flow-telemetry/2026-11-30-week.md) |
| [`refs`, `formulas`](#refs-and-formulas) | Open-access references and published formulas as data, with a crate and a harness against CamCraft's functions | Done for references (BibTeX, RIS, PDF and CSL-JSON import; BibTeX and CSL-JSON export; merge; audit in CI) and the bring-your-own-library guide (CamCraftLabs#20, CamCraftLabs#94) |
| [`formulas-web`](docs/evaluation-site.md#pages) | The published formulas as a calculator in the browser (WebAssembly): cusp height, engagement angle, mean chip thickness, chord error, spindle speed and table feed, each with its relation, valid range, source and page; it suggests no cutting value, and nothing is uploaded | Live: [labs.craftydevs.org/formulas-web/](https://labs.craftydevs.org/formulas-web/) (evaluation build, millimetre or inch entry; CamCraftLabs#20, CamCraftLabs#88) |
| [`machinability`](#machinability) | Rates how easy a part is to mill on a 3-axis mill; in the browser, drop a STEP file and see the score, the findings and the marked faces in 3D; nothing is uploaded | First check set, picture, local page and SolidCraft input. Live: [labs.craftydevs.org/machinability/](https://labs.craftydevs.org/machinability/) (evaluation build; CamCraftLabs#33, CamCraftLabs#97) |
| [`mold`](#mold) | Checks a part for injection molding along a pull direction: draft, texture draft, undercuts and strippable undercuts, wall, uniform wall, thick sections, inside corners, ribs and bosses; offers added draft as a SolidCraft `solid.draft` step | First check set, CLI and MCP tool `check_part`; static page with the findings marked and the mold pieces, `mold render --page` (CamCraftLabs#237); the nine test parts' SolidCraft output stored and checked in CI, the offered draft steps run through SolidCraft with no MOLD-DRAFT left (CamCraftLabs#232) |
| [`review-card`, `review-tui`](#review-card-and-review-tui) | Evidence card of a CamCraft PR and a terminal UI for merge decisions | Part 1 and the dry-run TUI merged; the code items of CamCraftLabs#135 are merged and CamCraftLabs#184 recorded the first real-run card; the look in the three terminals stays a human step |
| [`patch-id-check`](#patch-id-check) | Does a review still apply after the head moved? The PR's own diff between its two heads, by git patch-id and range-diff only: unchanged, changed or cannot-tell, as a label suggestion in a file | In review ([PR #150](https://github.com/mkinney/CamCraftLabs/pull/150); CamCraftLabs#117); shadow mode, nothing posted on CamCraft PRs; replay over 220 re-review transitions of merged CamCraft PRs: 1 unchanged, 114 changed, 105 cannot-tell (101 of them a merge of main with a hand-resolved conflict) |
| [`support-tiers`](#support-tiers) | Support rating for each CamCraft post and feature (Native to Borked), the standard test part and the four-number report | Live: [labs.craftydevs.org/support/](https://labs.craftydevs.org/support/) (evaluation build; CamCraftLabs#39, CamCraftLabs#88, CamCraftLabs#105) |
| [`support-status`](#support-status) | Where each post and machine stands, and how a user can help | Merged, part of the support page (CamCraftLabs#40) |
| [`discord-bot`](#discord-bot) | Slash commands on Discord for the merged tools | All nine commands built, with the attachment download and a job queue; tested on this computer, not deployed: no Discord application exists yet (CamCraftLabs#44) |
| [`graphify-import`](#graphify-import) | Reads a local graphify code graph and links ncfacts, and the documents of a local kb, to the code that names them | Reader, linker, queries (`emits`, `touches`) and kb links (CamCraftLabs#58) |
| [`camcraft-nclint`, `camcraft-ncfacts`](docs/fold-in.md) | The fold-in form of `nc-lint` and `ncfacts`: two libraries that are copied into CamCraft's `crates/`, and a CI job that does the copy into a CamCraft clone and runs check, clippy and tests there | Merged when PR for CamCraftLabs#10 lands; see the [fold-in guide](docs/fold-in.md) |
| [Model ranking by swarm role](docs/models/2026-12-06/README.md) | Which model fits which CamCraft swarm role: score 0-100, cost and time per task for 16 models in 9 roles, a recommended model and a cheap alternative per role, local models, and a [method](docs/models/2026-12-06/method.md) with scripts to rerun it. Information for choosing models, not a trust rule | Published 2026-12-06 (CamCraftLabs#61) |

**Evaluation site.** `scripts/site/build.sh` builds a static site with an index of the tools that run in the browser (status computed from the issues and merged pull requests) and their pages (nc-lint web, formulas web, machinability and the support page). CI builds and checks it on every pull request; the workflow `labs-site` deploys it from `main` (CamCraftLabs#89). See [docs/evaluation-site.md](docs/evaluation-site.md) (CamCraftLabs#88).

Other folders: [`data/`](#data) (facts, formulas, references, support, test parts and the schema) and [`docs/council/`, `docs/velocity/`](#council-reports).

### nc-lint

**Install.** Download the archive for your system from the [releases page](https://github.com/mkinney/CamCraftLabs/releases) (tags `nc-lint-v*`): `aarch64-apple-darwin` (Mac with Apple silicon), `x86_64-apple-darwin` (Intel Mac), `x86_64-unknown-linux-musl` (Linux, static) or `x86_64-pc-windows-msvc` (Windows, a `.zip`). Check it against `SHA256SUMS` (`shasum -a 256 -c SHA256SUMS --ignore-missing`; on Windows, `certutil -hashfile <file> SHA256`). The rule sets of all 15 controls are inside the program; `nc-lint --list-controls` lists them.

```sh
tar -xzf nc-lint-aarch64-apple-darwin.tar.gz
chmod +x nc-lint-aarch64-apple-darwin/nc-lint
nc-lint-aarch64-apple-darwin/nc-lint lint --control fanuc-0if-mc --format text part.nc
```

On macOS, a downloaded program may be blocked the first time; run `xattr -d com.apple.quarantine nc-lint-aarch64-apple-darwin/nc-lint` once. `--control` takes `brother-speedio`, `centroid-cnc12`, `fanuc-0if-mc`, `grbl`, `grblhal`, `haas-ngc-lathe`, `haas-ngc-mill`, `heidenhain-tnc640`, `linuxcnc`, `mach3`, `mach4`, `sinumerik-810m`, `sinumerik-840d`, `tinyg` or `tormach-pathpilot`. For `part.nc` with the lines `G21 G90`, `G01 X5.` and `M30`, the output is (exit code 1, because a rule of severity `will fail` fired):

```
part.nc:2: will fail [FANUC-0IF-MC-03] G01 without a F word in this or an earlier block
    block: G01 X5.
    why: A G01 cutting move needs a feed rate. F is modal, but the first G01 must have an F in it or earlier; otherwise the control stops with an alarm.
    source: D74F-0210-PB11-02.1-2018 p.99
    suggestion 1: Add an F word to this block or an earlier one.
        trade-off: The feed must suit the tool and the material; take it from your cutting data.
```

The workflow [`nclint-release.yml`](.github/workflows/nclint-release.yml) builds these on a tag `nc-lint-v*`; a manual run is a dry run that uploads nothing to a release (CamCraftLabs#27). It publishes only a tag on a commit of `main`, from the `release` environment (CamCraftLabs#376).

**Build from source.** Build it, then lint one or more programs with a rule set. Generated rule sets are TOML files, one for each of 15 controls, in [`rules/generated/`](rules/generated). The files in [`rules/`](rules) remain as empty pointers that keep the family table stable.

```sh
cargo build --release -p nc-lint
target/release/nc-lint lint --rules rules/generated/haas-ngc-mill.toml program.nc
```

Each finding shows the file, the line, the rule, and the manual and page that the rule comes from. The command exits 1 when a rule of severity `error` fires.

**Regenerate the rule sets after a new ncfacts batch.** Each set is written from its spec in [`rules/generated/spec/`](rules/generated/spec) and the verified claims in `data/ncfacts/<control>.jsonl`. After a batch changes the data, one command rewrites every set and the fold-in JSON copies, then runs the generated-set tests (good and bad program of every rule, drift, parity):

```sh
sh scripts/nclint-regen.sh
```

It stops with the rule id when a claim that a spec names is gone, changed or no longer verified; fix the spec and run it again, then commit `rules/generated/` and `crates/camcraft-nclint/rules/`. A new control needs a spec file (its rules cite claims; see [docs/decisions/363-nclint-ten-more-controls.md](docs/decisions/363-nclint-ten-more-controls.md)); run the command once to write its rule and JSON files (the parity test then fails until the next step), then add its id in `crates/nc-lint/src/builtin.rs` and in `BUILTIN` of `crates/camcraft-nclint/src/rules.rs` (with the set count in `crates/nc-lint/tests/foldin_parity.rs`); the tests pick up every spec in the folder by themselves.

Read-back (independent check): LinuxCNC's `rs274` interpreter reads the program, and `nc-lint readback` compares its canonical moves (a `.canon` file: the `rs274` output for one program) with the program:

```sh
target/release/nc-lint readback --noise pilot/rs274-noise.toml program.nc program.canon
```

For all of CamCraft's posted programs, the pilot does this in two steps:

```sh
pilot/rs274-readback.sh <docker-host|-> <camcraft-commit> > rs274-output.txt   # rs274 in a throwaway Docker container
python3 -I pilot/run-pilot.py <camcraft-checkout> rs274-output.txt               # same commit as above; splits the output per program, runs lint and readback
```

`run-pilot.py` writes the results to `pilot/results/`. The noise list holds the known dialect differences that are not faults. Results: [docs/pilot-report.md](docs/pilot-report.md).

**Lane.** `nc-lint lane <camcraft-checkout> --partial --rules-dir rules/generated` lints every posted program and catalog example of a CamCraft checkout with the generated rule set of its post family (`lane/families.toml`). It fails on an `error` finding; every generated rule also has a clean and faulty program in its spec, and tests check that the rule fires only on the faulty program. The workflow [`nclint-lane.yml`](.github/workflows/nclint-lane.yml) runs it every night. When a rule may be an `error`, and how to run the lane locally: [docs/nclint-lane.md](docs/nclint-lane.md).

```sh
target/release/nc-lint lane <camcraft-checkout> --partial --rules-dir rules/generated --report lane-report.md
```

**Grbl read-back.** The Grbl, grblHAL and TinyG rule sets are merged ([decision](docs/decisions/26-tinyg-rules.md)). FluidNC and Carvera have none: their facts name no required word and no exhaustive code list. The nightly lane has a non-blocking `grbl-readback` job: Grbl's own parser (the validator of `grbl-sim`, GPL, in a throwaway container) reads the 70 Grbl-family goldens, with 0 untriaged findings and a reviewed noise list ([decision](docs/decisions/26-grbl-readback-lane.md), CamCraftLabs#26). An earlier streamed simulator run was stopped because its output was not reliable ([decision](docs/decisions/26-grbl-readback.md)).

### Findings (shared form)

Every tool reports a finding in one form (crate `findings`): what and where, why it matters (with the source and, when measured, the value against the limit), severity (`unsafe`, `will fail`, `costly`, `note`), suggestions with their trade-offs (or the reason that no safe fix exists), and a stable rule id. `nc-lint lint --format text|markdown|json` prints it. Example, for `G01 X5.` with no feed rate set (Fanuc 0i-F rule set):

```
a.nc:1: will fail [FANUC-0IF-MC-03] G01 without a F word in this or an earlier block
    block: G01 X5.
    why: A G01 cutting move needs a feed rate. F is modal, but the first G01 must have an F in it or earlier; otherwise the control stops with an alarm.
    source: D74F-0210-PB11-02.1-2018 p.99
    suggestion 1: Add an F word to this block or an earlier one.
        trade-off: The feed must suit the tool and the material; take it from your cutting data.
```

`cl-check run ... --format text|markdown|json` prints its findings in this form too (6 rules, `CLCHECK-*`). Example, for a rapid move that goes through the part (a test keeps this text equal to the real output):

```
part.nc:42, operation Rough, deepest at X12.500 Y3.000 Z-1.200, 3 point(s): unsafe [CLCHECK-RAPID-GOUGE] A rapid move goes through the part surface
    why: A rapid runs at full machine speed with no chance to stop; a tool that meets the part there crashes, which can break the tool, the part and the spindle.
    measured: 0.800 mm below the surface; limit: 0.010 mm
    source: docs/clcheck-report.md
    suggestion 1: Raise the retract plane, or the clearance height of this operation, above the part
        trade-off: A little more air-cutting time on every retract
    suggestion 2: Change the move to a feed move down to the start of the cut (not sure: check it for your job)
        trade-off: Slower approach, but the tool then meets the part at feed, which is safer than at rapid
```

The formula checks report in this form too (`formulas::check`, 8 rules, `FORMULA-*`). The harness `harness/camcraft-oracle` turns each CamCraft function that differs from its published formula into a finding, and writes the JSON when `FORMULA_FINDINGS_JSON=<file>` is set. Example, from the first real result (the scallop stepover; a test keeps this text equal to the real output):

```
CamCraft function motion::finishing3d::scallop_stepover, worst input r=4.491, tol/r=0.4999: costly [FORMULA-SCALLOP-STEPOVER] The stepover for a cusp tolerance is larger than the exact formula gives
    why: A ball-end cutter leaves ridges (cusps) between passes. The exact stepover for a cusp of height h is 2 sqrt(2 R h - h^2). A shorter form, sqrt(8 R h), is close for small h but always gives a larger stepover, so the finished floor is rougher than the user asked for.
    measured: relative difference 1.547e-1 (worst of 2604 inputs); limit: 1e-9
    source: Qu and Stucker 2001, STL-based Finish Machining of Rapid Manufacturing Parts and Tools (refs qu2001stlbased) (pdf page) p.4
    suggestion 1: Use the exact inverse, 2 sqrt(2 R h - h^2), for the stepover.
        trade-off: Slightly smaller stepover, so a few more passes; the cusp then equals the tolerance.
    suggestion 2: Keep the short form and state in the setup that the cusp can be above the tolerance (up to about 0.5% for h/R below 0.01). (not sure: check it for your job)
        trade-off: No change to existing programs, but the tolerance is not a guarantee.
```

Print a saved JSON report with `cargo run -p findings -- text report.json` (or `markdown`).

### machinability

Reads a part (STEP through an OpenCascade container, or a SolidCraft design through SolidCraft headless) and reports a score, the number of setups and findings in the shared form. Build the reader once with `docker build -t camcraftlabs-step-reader tools/step-reader`, then:

```sh
cargo build --release -p machinability
target/release/machinability analyze data/machinability/parts/deep_hole.step
target/release/machinability mcp      # MCP server on stdio, tool analyze_part
```

Example (the part with a D4 hole, 24 mm deep; the score table, then one card per problem; `--all` lists every place and `--sources` prints the sources):

```
deep_hole.step  -  score 90 of 100 (easy)
1 setup (from top) | 40.0 x 40.0 x 30.0 mm | 8 faces | aluminum-6061 | tool radius 3 mm

  Rule                                              Findings  Points off
  ● Deep hole                     HOLE-DEEP                1           8
  ● Blind hole with a flat bottom HOLE-FLAT-BOTTOM         1           2
                                                    ────────  ──────────
  Total                                                    2          10

COSTLY  Deep hole  D4.00 hole, 24.0 mm deep                           [1]
  Measured: depth 6.0 x diameter   Limit: 3 x
  Where:    hole D4.00 at (0.0, 0.0, 18.0)
  Why:      A twist drill gets harder to use as the depth grows: chips do not leave, coolant
            does not arrive and the drill wanders. Beyond about 3 diameters the drill must be
            pecked, and beyond about 8 a gun drill or another deep-hole method is used.
  Fix:      1. Make the hole shorter or larger in diameter.
               - The shape changes.
            2. Drill from both sides if the hole goes through.
               - Two setups and a small step where the holes meet.
            3. Use a gun drill or a deep-hole drill.
               - A special machine or a sub-contractor.
  Sources:  [1] [2] [3] [4]   (--sources to print them)

NOTE  Blind hole with a flat bottom  D4.00 hole, 24.0 mm deep         [2]
  Where:    hole D4.00 at (0.0, 0.0, 18.0)
  Why:      A drill leaves a cone at the bottom of a blind hole. A flat bottom needs a second
            operation with an end mill.
  Fix:      1. Allow a drill-point (cone) bottom on the drawing.
               - The hole must be a little deeper for the same usable depth.
            2. Keep the flat bottom and add an end-mill pass.
               - An extra tool and an extra operation.
  Sources:  [5] [6] [7]   (--sources to print them)
```

In the browser: `sh crates/machinability-web/build.sh` builds a static page (WebAssembly, no container) where you drop a STEP file and get the same findings with a 3D view; the file stays on your computer ([docs/machinability.md](docs/machinability.md#in-the-browser), CamCraftLabs#97).

Rules, settings, score and test parts: [`docs/machinability.md`](docs/machinability.md).

The SolidCraft plugin (CamCraftLabs#220) is released from its own repository, `mkinney/solidcraft-machinability`, so that SolidCraft offers its updates on the plugin card (CamCraftLabs#222). `crates/plugin-release` makes the release zip and checks the published release the way SolidCraft reads it; `release/solidcraft-machinability/` holds that repository's files and the dry run. Steps: [docs/machinability-plugin-release.md](docs/machinability-plugin-release.md).

### mold

Checks a part (STEP, SolidCraft design or reader `.json`, read as machinability reads it) for injection molding along a pull direction with a flat parting plane, and reports findings in the shared form (CamCraftLabs#232). The rules and materials come from the mold data tables of CamCraftLabs#231 (`data/mold/`):

```sh
cargo build --release -p mold
target/release/mold check data/mold/parts/strip.step --material pp
target/release/mold check data/mold/parts/draft.step --draft-script draft.json   # the offered draft as SolidCraft steps
target/release/mold mcp      # MCP server on stdio, tool check_part
target/release/mold render data/mold/parts/boss.brep.json --page --machine pim-150a --material ps > boss.html
                             # one static page: findings marked on the part, the mold pieces (CamCraftLabs#237)
```

Example (a square tube with a bead round it, 1.5 % undercut; first finding):

```
data/mold/parts/strip.step: pull +Z, parting plane at 0.00 mm, material pp, nominal wall 1.50 mm, 6 finding(s)
data/mold/parts/strip.step, faces F1, F2, F3, F4, F5 near (0.0, -0.0, 7.8): costly [MOLD-STRIP] Undercut that must be stripped off: faces F1, F2, F3, F4, F5 hold the part by 1.49 % undercut
    measured: 1.49 % undercut; limit: under 2 % for pp to strip off
```

Rules, options, the thickness measure, test parts and lanes: [`docs/mold.md`](docs/mold.md). The SolidCraft features the tool needs, and where each is filed: [`docs/mold-solidcraft-features.md`](docs/mold-solidcraft-features.md).

The same checks run inside SolidCraft as the **Moldability** plugin (`crates/moldability-plugin`, CamCraftLabs#371): it checks the open design and lists the findings in a docked panel, where a click selects a finding's faces. It is released from its own repository, `mkinney/solidcraft-moldability`, whose files are kept and reviewed in `release/solidcraft-moldability/`; the first release is [v0.1.0](https://github.com/mkinney/solidcraft-moldability/releases/tag/v0.1.0) (install: **Preferences > Plugins > Install from GitHub**, `mkinney/solidcraft-moldability`). Guide and release steps: [`docs/moldability-plugin.md`](docs/moldability-plugin.md).

Rules can also be generated from verified `ncfacts` claims (CamCraftLabs#8, #125): `nc-lint gen rules/generated/spec/<control>.toml > rules/generated/<control>.toml` writes them, each rule keeps the claims it comes from, and `nc-lint drift --rules rules/generated/<control>.toml` fails when a claim is gone or changed. The generated sets now cover all 140 rules of the 11 controls; the former hand-written files remain as empty pointers. See `docs/decisions/8-rules-from-ncfacts*.md` and `docs/decisions/125-generated-sets-beyond-pilot.md`.

### ncfacts

Facts are in `data/ncfacts/<control>.jsonl`, one fact for each line, for 96 controls. Each fact has a key (control, subject, qualifier, predicate), a value, a short note in our own words, the source document and page, and a `trust` level (`page-checked`, `independent-extraction-agrees` or `machine-confirmed`). The format is in [`docs/ncfacts.md`](docs/ncfacts.md), the schema in [`schema/ncfacts-v1.schema.json`](schema/ncfacts-v1.schema.json), and the audit of the batches in [`docs/ncfacts-audit.md`](docs/ncfacts-audit.md). The Rust crate `ncfacts` loads, validates, merges and queries the files (`cargo test -p ncfacts`). A machine owner adds a `machine-confirmed` result as described in [`docs/ncfacts-contributing.md`](docs/ncfacts-contributing.md). Remains: more controls (CamCraftLabs#2).

### ncfacts-extract

`ncfacts-extract intake`, `extract`, `verify` and `audit` turn your own manual into `ncfacts`. The manual stays on your computer. You can use a hosted model API with your own key, or a local model server. Only facts are shared, never pages. It needs Python 3.10 and `pdftotext`. Run it from `tools/ncfacts-extract` with `python3 -m ncfacts_extract <command>`; usage is in [`tools/ncfacts-extract/README.md`](tools/ncfacts-extract/README.md). State: part 1 (the pipeline and the CLI) is merged; part 2 (CamCraftLabs#6) makes the output `ncfacts` v0, which `crates/ncfacts` loads and merges with `data/ncfacts`, and records a run on the public GRBL v1.1 wiki.

### camcraft-audit

An MCP server (stdio) that audits a posted program (`audit_nc`), a saved `.camproj` with its posted program (`audit_project`, 28 rules: tools, operations, setup, feeds and speeds, documentation, posted output) or a toolpath (`audit_toolpath`, over cl-check), and answers in the shared findings form (rule list in the guide). Setup in CamCraft, the headless run and the recorded toolpath run: [docs/camcraft-audit.md](docs/camcraft-audit.md).

```sh
cargo build --release -p camcraft-audit
target/release/camcraft-audit mcp --root <dir with your files>
```

The headless run against a CamCraft build (`pilot/camcraft-audit/run_pr_build.py`) is recorded in `pilot/camcraft-audit/results/`. A recorded run inside a real CamCraft window waits for CamCraft's external-server wiring (CamCraftLabs#19).

### nc-sim

Reads an NC program the way a control does. It says whether the control accepts it, what path it moves, and which machine limits it touches. The rules come from `ncfacts`; the machine is a file in [`machines/`](machines) (first: `tormach-770mx`, PathPilot; second: `linuxcnc-3axis`, LinuxCNC). Step 1 is merged: the interpreter, the limits, a comparison with `rs274`, and seeded faults. The motion model is merged too: `--format json` gives the path and a cycle time (or "not simulated" with the missing value, and a lower bound), CamCraftLabs#175. The second control runs from its fact file and machine file only, with no engine change for it (CamCraftLabs#177). The collision check is merged, but the 770MX still needs sourced machine geometry and a tool envelope; the cycle-time comparison harness waits for the owner's real air-cut records (CamCraftLabs#121, #173, #176, #178). Details: [docs/nc-sim.md](docs/nc-sim.md).

```sh
cargo run --release -p nc-sim -- program.nc --machine tormach-770mx
cargo run --release -p nc-sim -- program.nc --machine tormach-770mx --format json   # path, cycle time, findings
cargo run --release -p nc-sim -- rules --machine tormach-770mx    # the codes that the facts refuse
cargo run --release -p nc-sim -- program.nc --machine linuxcnc-3axis   # the second control
```

The scripts `lane/nc-sim.sh` and `lane/nc-sim-rs274.sh` (with `nc-sim-lane.toml` and `nc-sim-faults.toml`) run it over CamCraft's goldens in Docker. The workflow is [`nc-sim-lane.yml`](.github/workflows/nc-sim-lane.yml).

### cl-check

An independent check that a posted 3-axis toolpath does not gouge the part. It uses OpenCAMLib (drop-cutter) and CAMotics (cut stock) as separate programs in containers. The pilot found no CamCraft bug in the 3D catalog cases and caught all 5 seeded faults ([report](docs/clcheck-report.md)). You need the containers first (`pilot/clcheck/containers.sh`):

```sh
cargo run --release -p cl-check -- run --cases pilot/clcheck/cases.toml --camcraft <checkout> --host local
```

Indexed work (tilt-head 3+2): each tool axis is checked as 3-axis work in its own frame, with the rotary axes read from the machine in the project (case flag `indexed = true`, [decisions](docs/decisions/22-cl-check-indexed.md)). The public `multiaxis/indexed` case now runs through the external OpenCAMLib oracle in CI. Its clean NC and CL runs have 34 and 36 reviewed contact findings in the [pinned baseline](pilot/clcheck/indexed-known-findings.json), with 0 untriaged; the wrong-index and rotated-frame gouge seeds are caught at NC lines 14 and 45 ([result](pilot/clcheck/results/indexed-catalog.txt), [decision](docs/decisions/22-cl-check-indexed-oracle.md)). The part-turning 4th axis (a rotary table, CamCraftLabs#129) runs in the same lane on the public `multiaxis/wrapped` case. The case file states the frame (`rtcp = false`, `table_pivot`), which is proved against the posted program and CamCraft's CL poses. Feed blocks that hold A still are drop-cutter checked; blocks that turn A are counted and named in a `cl-check: note:` line. Every posted feed pose is compared with the CL. The clean run has 0 findings ([pinned baseline](pilot/clcheck/table-known-findings.json)), and the wrong-index and rotated-gouge seeds are caught at NC lines 3241 and 3268 ([result](pilot/clcheck/results/table-catalog.txt), [decision](docs/decisions/129-cl-check-table-axis.md)). The catalog cases of simultaneous 4/5-axis are merged ([multi-axis check](docs/clcheck-multiaxis.md), CamCraftLabs#23, CamCraftLabs#95).

Lathe (second slice of CamCraftLabs#22): `cl-check lathe --case pilot/clcheck/lathe/stub.toml` moves the insert shape (round nose, form tool or blade) along the posted G00/G01 moves and compares it with the part's turned profile: gouge, rapid gouge and leftover, in Rust with no container. The five turning catalog cases of CamCraft run with 0 findings, and seeded faults are caught at their NC line. Threading, arcs and canned cycles are not checked (refused or skipped with a note). Method and limits: [docs/clcheck-lathe.md](docs/clcheck-lathe.md); results: [pilot/clcheck/results/lathe-catalog.txt](pilot/clcheck/results/lathe-catalog.txt); decisions: [22-cl-check-lathe.md](docs/decisions/22-cl-check-lathe.md).

Simultaneous 4/5-axis: `cl-check multiaxis --case crates/camcraft-clcheck/cases/case.toml` reads the machine (`.mch`), turns the posted rotary moves into tool poses, and tests the flutes against the part mesh (gouge) and the shank, holder, spindle body and tool against the part, stock and fixtures, in Rust with parry3d and no container. The engine is the fold-in crate `camcraft-clcheck`. `cl-check multiaxis-catalog --cases pilot/clcheck/multiaxis/catalog.toml --checkout <camcraft-checkout> --triage pilot/clcheck/multiaxis/triage.toml` runs CamCraft's own catalog cases with their part meshes and project shapes, and records every expected finding. Method, limits, run times and the bounded lane: [docs/clcheck-multiaxis.md](docs/clcheck-multiaxis.md); decisions: [23-cl-check-multiaxis.md](docs/decisions/23-cl-check-multiaxis.md) and [23-multiaxis-catalog-foldin.md](docs/decisions/23-multiaxis-catalog-foldin.md).

### offset-check

Offsets a region by the tool radius plus the stock to leave with two references, Clipper2 (`clipper2-rust`) and `i_overlay`, and compares the result with a candidate path: Hausdorff distance, missing or extra loops, wrong loop direction. Arcs are sampled on the true arc. It runs ten generated hard cases (thin slots, islands near walls, a self-touching loop, very small arcs, an offset larger than the feature), every operation of the seven `2d/*` catalog cases of CamCraft (read only), the two sketch fixtures `sketch_chamfer_c274_*`, and three seeded faults that must be caught. An operation that makes no offset path (a drill, a facing pass, a thread helix) is listed as "not an offset", with the reason. Each case is compared in one of four ways: closed loops per Z level, every cutting move on the reference (contour tabs), moves on the rings of an offset-ring finish, or every move inside the offset region (adaptive and trochoidal passes). A difference gets numbers and an SVG picture; it is a finding for review and is not filed on CamCraft without the owner's OK. The result is also written in the shared `findings` form (`findings.json`, `findings.md` in the output directory).

```sh
cargo run --release -p offset-check -- run --cases lane/offset-check.toml --catalog <camcraft>/examples/catalog --out offset-check-out
```

Nothing of CamCraftLabs#24 remains. Limits: a sketch is read for lines only (an arc is an error), and the rough passes of an adaptive pocket are checked to stay inside the offset region, not to touch it. The workflow is [`offset-check-lane.yml`](.github/workflows/offset-check-lane.yml). Decisions: [docs/decisions/24-offset-check.md](docs/decisions/24-offset-check.md), [docs/decisions/24-offset-check-pockets.md](docs/decisions/24-offset-check-pockets.md), [docs/decisions/24-offset-check-catalog.md](docs/decisions/24-offset-check-catalog.md).

### schema-fingerprint

Reads a CamCraft clone read-only, hashes the normalised shape of every saved project type that derives `Serialize` or `Deserialize`, and reports a shape change with no version bump or no migration fixture. The contract is `lane/schema-fingerprint.toml`; findings use the shared form of CamCraftLabs#34. The 20-merge replay is recorded in [docs/schema-fingerprint-replay.md](docs/schema-fingerprint-replay.md); method and limits are in [docs/schema-fingerprint.md](docs/schema-fingerprint.md).

```sh
cargo run --release -p schema-fingerprint -- replay --checkout <camcraft> --ref upstream/main --count 20 --format markdown
```

### never-crash

Property tests (`proptest`) and fuzz targets (`cargo-fuzz`) that feed degenerate input to CamCraft's public crates (mesh and STEP readers, regions, pocket and contour, post). The rule: a clean error or a valid result, never a panic or a hang. It is its own workspace in [`harness/never-crash`](harness/never-crash), and the nightly workflow runs it. Merged (CamCraftLabs#25). Targets and properties: [docs/never-crash.md](docs/never-crash.md).

```sh
sh harness/never-crash/run.sh clone   # read-only clone of CamCraft main
sh harness/never-crash/run.sh short   # corpus replay and the short property run
```

### mutation-check

Asks, for each line a CamCraft PR changed, whether a test would fail if the line were wrong. It runs `cargo-mutants` on the diff and reports each survivor in the shared form. Merged, with a replay on 11 merged PRs (CamCraftLabs#55). It needs `cargo install cargo-mutants --locked`. Full steps: [docs/mutation-check.md](docs/mutation-check.md).

```sh
python3 -I mutation/mutation_check.py --scratch-clone scratch/cc --head <merge sha> --out scratch/out/<pr>
python3 -I -m unittest discover -s mutation -p 'test_*.py'   # its own tests
```

### pin-check

Asks, for a CamCraft `fix` PR, whether its new tests fail on the PR's base commit: a test that passes before the fix does not pin it. It copies only the PR's test changes onto the base commit in a throwaway clone (the CamCraft clone is only read), runs the named tests there, and reports one of: fails on the parent (good), passes on the parent (does not pin), does not compile on the parent (needs a human look) — each as a finding in the shared form. It posts nothing on CamCraft PRs. In review ([PR #145](https://github.com/mkinney/CamCraftLabs/pull/145); CamCraftLabs#115), with a replay on 10 merged fix PRs. Full steps, limits and the table: [docs/pin-check.md](docs/pin-check.md).

```sh
cargo run -p pin-check -- run --camcraft <camcraft-clone> --pr <N> --out scratch/pin-check
cargo run -p pin-check -- replay --camcraft <camcraft-clone> --list pin-check/replay-prs.txt --out scratch/pin-replay
```

### hygiene

Five mechanical checks over a CamCraft ref, one script each: links (`lychee`), spelling (`typos`), licences and bans (`cargo-deny`), advisories (`cargo-audit`) and semver (`cargo-semver-checks`). Nothing is filed on CamCraft. Merged, with a [baseline run](docs/hygiene-baseline.md) (CamCraftLabs#56). See [hygiene/README.md](hygiene/README.md).

```sh
hygiene/run-all.sh <camcraft-clone> <ref> <out>
```

### pr-lint

Five mechanical checks of one pull request, before a review starts: the body names an issue (`Fixes`/`Refs`), a decision file when the diff changes a critical area, no source file over 400 lines, no new unwrap, expect, panic or allow attribute outside tests. Findings come in the shared form; the tool only reads and never posts. New (CamCraftLabs#114). See [docs/pr-lint.md](docs/pr-lint.md), with a replay on ten merged pull requests.

```sh
target/release/pr-lint pr <N> --repo mkinney/CamCraftLabs   # or: pr-lint diff <patch> --root .
```

### flow-telemetry

The flow of a repository's pull requests for a date range, from public GitHub data: PRs opened and merged, hours in each state (draft, ready, merge-ready), the merge-ready queue weighted by time, reviews per merged PR by reviewer role, and red-main minutes; `compare` puts two ranges side by side. It only reads, and it never asks GitHub for a login, so no person is named. New (CamCraftLabs#118, velocity council idea 10). See [docs/flow-telemetry.md](docs/flow-telemetry.md) and the [sample week](docs/velocity/flow-telemetry/2026-11-30-week.md).

```sh
target/release/flow-telemetry report --repo NeoTech/Camcraft --from 2026-11-30 --to 2026-12-07 --workflow post-merge.yml
```

### refs and formulas

[`data/refs/refs.jsonl`](data/refs/refs.jsonl) holds 106 open-access references (citations only). [`data/formulas/formulas.jsonl`](data/formulas/formulas.jsonl) holds 5 published machining formulas with variables, units, range and source. The crate `formulas` implements them (`cargo test -p formulas`). The harness [`harness/camcraft-oracle`](harness/camcraft-oracle) checks CamCraft's own functions against them: 4 of 5 formulas agree, and the scallop stepover differs ([results](harness/camcraft-oracle/results.md)). Run it with `harness/run.sh` (it clones CamCraft main read-only). The crate `refs` (`cargo build --release -p refs`) imports and exports your own references:

```sh
target/release/refs import-bib mine.bib > mine.jsonl     # BibTeX to refs; entries with no DOI, arXiv id or ISBN are named and skipped (exit 1)
target/release/refs import-ris mine.ris > mine.jsonl     # RIS to refs; records with no DOI, arXiv id or ISBN are named and skipped (exit 1)
target/release/refs import-csl mine.csl.json > mine.jsonl # CSL-JSON to refs; items with no public citation are named and skipped (exit 1)
target/release/refs import-pdf papers/ > mine.jsonl      # a folder of PDFs to refs; metadata only; files left out are named (exit 1)
target/release/refs export-bib data/refs/refs.jsonl      # refs to BibTeX
target/release/refs export-csl data/refs/refs.jsonl      # refs to CSL-JSON
target/release/refs merge a.jsonl b.jsonl > merged.jsonl # by DOI, arXiv id or ISBN; keeps all claims, prints DISAGREE lines (exit 1)
target/release/refs audit data/refs/refs.jsonl           # clean room, private data, citations, copied text (exit 1 on a finding)
```

Use your own library with [docs/bring-your-own-library.md](docs/bring-your-own-library.md). Fields and rules: [docs/refs.md](docs/refs.md). Formula extraction with page citations: [tools/formulas-extract](tools/formulas-extract/README.md) writes a local draft, has a second model verify it and audits the result; checked records that `crates/formulas` does not implement go to `data/formulas/candidates.jsonl` (CamCraftLabs#134).

### review-card and review-tui

`review-card` makes an evidence card for one CamCraft PR head: which machine outputs changed, a risk class, the checks and the reviews. `review-tui` is a terminal UI over the cards, for the maintainer's merge decisions. Sign, hold and ask are dry runs: nothing is sent. Toolpath view: before/after plots of the changed programs, as inline PNG images in kitty, WezTerm and iTerm2 (CamCraftLabs#182) and as block characters elsewhere; CamCraft's own render pairs are in the card (CamCraftLabs#183) and placed inline in the `v` view (CamCraftLabs#135). The queue reads the maintainer digest rules (CamCraftLabs#180) and the card runs cl-check (CamCraftLabs#181). The real-run set holds its first recorded card (CamCraftLabs#184). What remains is the look in kitty, WezTerm and iTerm2 by a person; the escape bytes are pinned by tests. Steps to build a card: [docs/review-tui.md](docs/review-tui.md).

```sh
cargo run --release -p review-card -- show <card dir>
cargo run --release -p review-tui -- cards      # cards/ holds the built cards
```

### patch-id-check

Does a review still apply after the head moved? A review is for a diff, not a commit hash: patch-id-check takes a PR with its two heads — the head a review was posted on and the current head — and answers unchanged, changed or cannot-tell with git's own `patch-id` and `range-diff` and nothing else, writing a label suggestion to a file. Shadow mode: nothing is posted on CamCraft PRs; the maintainer decides (CamCraftLabs#117). The replay over 220 re-review transitions of merged CamCraft PRs: 1 unchanged (a plain merge of main — class SAME), 114 changed, 105 cannot-tell, and no rebase between re-reviews at all. 101 of the cannot-tell hold a new merge of main that is not the merge git builds by itself (each one sampled is a hand-resolved conflict), which range-diff cannot see, so a person reads it. Full steps, limits, the label file and the replay table: [docs/patch-id-check.md](docs/patch-id-check.md).

```sh
cargo run -p patch-id-check -- check --repo <camcraft-clone> --old <reviewed-head> --new <current-head> --base <base-branch-commit> --out scratch/patch-id-check/suggestion.json
cargo run -p patch-id-check -- replay --repo <camcraft-clone> --cases patch-id-check/replay-cases.jsonl --out scratch/patch-id-replay
```

### support-tiers

A prototype of the support rating that NeoTech/Camcraft#5157 researches. The record is `data/support/support.toml` (accepted reports: two so far, both for Tormach PathPilot; every other shipped post is Pending). `python3 -I support/build_page.py` builds a static page in `site-out/support/` on your computer; the evaluation site's build publishes it at https://labs.craftydevs.org/support/. Rules, issue form, intake script and the software-checks column are in [`docs/support-tiers.md`](docs/support-tiers.md). The standard support test part (LABS-TP1, CamCraftLabs#105) is `support/testpart/part.toml`; `python3 -I support/testpart/make.py <camcraft-cli>` makes its project and posted program for any shipped post, and `support/testpart/reference/` commits the run of 2026-12-08, including the Tormach PathPilot program the owner's 770MX cut. The four measured numbers (length, width, bore diameter, bore depth) give the report's tier from the bands in `data/support/testpart.toml`, through `/report` in Discord or the four-field form on the page. When a person accepts the report issue (label `support-accepted`, or a run of the `support-intake` workflow), `support/intake_pr.py` opens its row pull request. Tests: `python3 -I -m unittest discover -s support -p 'test_*.py'`.

### discord-bot

An HTTP interactions endpoint for a Discord bot (no gateway connection). It checks Discord's request signature, answers only the caller (ephemeral) by default, limits each user and server, and holds no bot token. It is not deployed and no bot exists yet: it runs on this computer for tests. The steps for a test server (they need a Discord application and the server owner's OK) are in [docs/discord-test-server.md](docs/discord-test-server.md).

| Command | Does | Waits for | State |
|---|---|---|---|
| `/support <vendor> <model> [feature]` or `/support <post> [feature]` | For a machine (autocomplete from `data/support/machines.toml`): its type and post, each capability with the tier of its feature on that post (the line names the post: the reports may come from any machine of it), what the machine file cannot show, the stage and the open help asks of the machine and its post. For a post: the tier by feature, the nc-lint check (not a tier), the stage and the open help asks | CamCraftLabs#39 (closed), CamCraftLabs#40 (closed) | Ready |
| `/ncfact <control> <code>` | Cited facts for a G or M code (document and page) | ncfacts (CamCraftLabs#32, closed) | Ready |
| `/formula <name> ...` | Scallop height and stepover, chip thinning, rpm, feed, with the source | CamCraftLabs#20 (formulas crate merged, closed) | Ready |
| `/nclint <file> <control>` | Lints an attached program; findings in the CamCraftLabs#34 form; the file is not kept | nc-lint, CamCraftLabs#34 (form merged, closed) | Ready |
| `/helpwanted [type] [capability] [control]` | Open help asks that match, with the time each takes | CamCraftLabs#40 (closed) | Ready |
| `/report <post> <machine> <x> <y> <bore> <depth> [notes] [units]` | The four-number support test report: the tier the bands give, the four numbers, and the pre-filled report link | CamCraftLabs#105 (built; the owner's real 770MX report waits for the owner) | Ready |
| `/ican-help [control]` | A link to the "I can help" form, with the pick lists filled in | CamCraftLabs#40 (closed) | Ready |
| `/machinability <file>` | Score and findings for an attached STEP part (`.solidcraft` is not read yet); answers "working", then the result | CamCraftLabs#33 (closed) | Ready; needs the STEP reader container on the host |
| `/audit <file>` | Project review of an attached `.camproj`; answers "working", then the result | CamCraftLabs#19 (project checks merged, issue open) | Ready |

Attachments are downloaded only from Discord's own hosts (`cdn.discordapp.com`, `media.discordapp.net`, HTTPS, no redirects), held in memory, and dropped after the answer; the bot writes no file. Limits: 200 kB for `/nclint`, 10 MB for `/machinability`, 8 MiB for `/audit`. Heavy commands run on a queue of two workers with at most eight waiting jobs; a full queue answers "busy", and a job that waited more than 5 minutes is answered "try again" and not run. A STEP part is checked in a process of its own with 120 seconds for the reader and the analysis together; at the limit that process and the reader's container are killed, the user is told, and the worker takes the next job. A request whose signed timestamp is more than 5 minutes from the host's clock is refused with 401, so a captured request cannot be replayed later (keep the host's clock right). A command whose tool is not merged is not registered; if one is called anyway, the bot says "not ready yet" (the list is empty now).

```sh
cargo run -p discord-bot -- commands > commands.json            # the registration JSON, checked against Discord's limits (nothing is sent to Discord)
DISCORD_PUBLIC_KEY=<64 hex characters> cargo run -p discord-bot -- serve --root .   # 127.0.0.1:8787, POST /interactions
cargo run -p discord-bot -- preflight https://<host>/interactions   # the endpoint refuses unsigned and wrongly signed pings (401)
cargo run -p discord-bot -- rehearse --root .                       # every command over HTTP on 127.0.0.1, fake Discord servers, prints the run record
```

`commands` refuses to print a list that Discord would reject (name, description and choice lengths, at most 25 options and choices, required options first). `preflight` sends two pings that must be refused, as Discord does before it accepts an endpoint URL; it needs no key. `rehearse` runs the test-server steps on the host without Discord: the real endpoint, downloader, queue and follow-up, with a fake Discord CDN and API on 127.0.0.1 and a signing key that exists only in that process. It runs the preflight, a signed ping, one request per registered command (both forms of `/support`) and the three refusals, then prints the record in the form of the guide's step 7, with links shown as `<link>`. It stops with an error if a registered command has no request in it. It is a rehearsal, not the test-server run.

The `serve` command makes two kinds of outgoing HTTPS call: the attachment download and the follow-up edit of a "working" answer (`discord.com`, with the interaction token of that request, valid 15 minutes). It reads no other secret. `/machinability` runs the STEP reader as `docker run camcraftlabs-step-reader` (or the program named in `MACHINABILITY_READER`); see the [machinability](#machinability) section.

Decisions: [docs/decisions/44-discord-bot.md](docs/decisions/44-discord-bot.md), [44-discord-bot-help-commands.md](docs/decisions/44-discord-bot-help-commands.md), [44-discord-bot-heavy-commands.md](docs/decisions/44-discord-bot-heavy-commands.md), [378-bot-replay-and-time-limit.md](docs/decisions/378-bot-replay-and-time-limit.md).

### support-status

Next to the tiers: `data/support/status.toml` holds, for each shipped post, its stage, what is missing and the help asks (air cut, measured part, control check, machine data, manual pages, review), each with what we send, what we need, the time and a safety note. `python3 -I support/ask_message.py <ask id>` prints a ready-to-send message (it sends nothing). The report form and the "I can help" form use pick lists (vendor, model, control, machine type, capabilities, material) with "Other (type it)"; machines that users type become candidates in `data/support/candidates.toml`. The local page filters machines by type, capability, vendor, control, tier, stage and material. The public data names no person. See [`docs/support-status.md`](docs/support-status.md).

### data

| Folder | Holds |
|---|---|
| `data/ncfacts/` | Control facts, one `.jsonl` file for each control ([ncfacts](#ncfacts)) |
| `data/refs/`, `data/formulas/` | References and formulas ([refs and formulas](#refs-and-formulas)) |
| `data/machinability/` | Test parts (STEP and boundary form), expected scores and the rule list ([machinability](#machinability)) |
| `data/mold/` | Mold check rules and materials, test parts (STEP and boundary form) and their expected findings ([mold](#mold)) |
| `data/support/` | Posts, machines, capabilities, materials, tiers, status and software checks ([support-tiers](#support-tiers)) |
| `schema/ncfacts-v1.schema.json` | JSON Schema of one fact (v0 lines still load; the v0 schema is kept for old files) |

### Council reports

Two rounds in which many AI models answered one brief about CamCraft work: [`docs/council/2026-12-06/`](docs/council/2026-12-06/council-report.md) (shift-left ideas, CamCraftLabs#5) and [`docs/velocity/2026-12-06/`](docs/velocity/2026-12-06/council-report.md) (velocity, CamCraftLabs#28). Each has the brief, every answer and the data. They are notes, not decisions; decisions are in [`docs/decisions/`](docs/decisions/README.md).

### graphify-import

Reads the `graph.json` of a local `graphify-out/` folder (refuses a bad one with a clear error) and links ncfacts to code nodes that name the same G or M code. The graph is local input only and is never committed. Usage and limits are in `docs/graphify-import.md`.

```sh
cargo run -p graphify-import -- check <graphify-out>
cargo run -p graphify-import -- link --graph <graphify-out> --facts data/ncfacts [--control haas-ngc-mill]
cargo run -p graphify-import -- emits G83 --graph <graphify-out> --facts data/ncfacts   # which code names this fact
cargo run -p graphify-import -- touches <node-id|label> --graph <graphify-out> --facts data/ncfacts   # which facts this node names
cargo run -p graphify-import -- kb --graph <graphify-out> --kb <kb-dir>   # which code nodes the documents of a local kb name
```

## Words and acronyms

| Term | Meaning |
|---|---|
| CAM | Computer-aided manufacturing: software that makes the toolpaths and the machine program from a part model |
| Catalog | CamCraft's example projects (`examples/catalog/`) with their posted programs |
| Clean room | Building from public documentation and our own work only, never from another product's code, posts or output |
| CNC | Computer numerical control: a machine tool that a program drives |
| Control | The computer of the machine that reads the NC program (for example Haas NGC, Fanuc 0i, LinuxCNC, Tormach PathPilot) |
| Counted review | The independent review of a CamCraft PR that counts toward its merge, with its evidence (commands, results, mutations). A pre-review is advisory and does not count |
| Dialect | The rules and codes of one control family, where they differ from the standard |
| False alarm | A review finding that is wrong or that the diff does not support |
| Fold-in | Moving a proved utility from this repository into CamCraft, through a normal CamCraft pull request |
| Golden | A stored, reviewed output file that a test compares with new output |
| Gouge | A cut into the finished part that should not happen |
| GPL, LGPL | Copyleft open-source licences: code under them that is copied or linked brings their terms with it. We only run such tools as separate programs |
| graphify | A tool that builds a graph of a code repository (files, functions, calls, concepts) in a local `graphify-out/` folder. `graphify-import` reads that graph and links it to ncfacts and to the documents of a local kb. The graph is local input, never published |
| kb | A library of manuals and other documents with search, from which ncfacts are taken. A user's own kb stays on the user's computer |
| MCP | Model Context Protocol: the interface that agents use to drive CamCraft without its window |
| MSRV | Minimum supported Rust version (1.95, the same as CamCraft) |
| Mutation | A deliberate small change to the code (for example a removed line) to show whether a test notices it; a test that stays green misses that defect |
| NC program, G-code | The program that the machine's control runs (`.nc` files). The standard is RS-274 / ISO 6983; each control has its own dialect |
| ncfacts | Cited facts about NC controls (control, subject, predicate, object, document, page), as published data in `data/ncfacts/` |
| OCR | Optical character recognition: turns a scan into text |
| Post, post processor | The part of CamCraft that writes the NC program for one control. CamCraft's post scripts are in its `assets/posts/` (see "Provenance") |
| Read-back | Reading a posted program with a different interpreter and comparing the moves with what we meant |
| Recall, precision | Of the known findings, the share that a reviewer found (recall); of the reviewer's findings, the share that are right (precision) |
| `rs274` | LinuxCNC's standalone G-code interpreter. We run it as a separate program to read a posted program independently |
| Seeded fault | A deliberate error put into a test program, to prove that a check catches it |
| Swarm, swarm role | CamCraft's group of agent sessions that work on its issues and PRs, and the job one session does there (coordinator, worker, scout, reviewer, merger, gate-runner, second session, relay) |
| Tier | The support rating of one feature of one post: Native, Platinum, Gold, Silver, Bronze or Borked, or Pending when no accepted report exists. It is not a safety certificate |
| Toolpath, CL | The path of the tool. CL (cutter location) data is the toolpath before the post turns it into an NC program |

## Provenance

Everything in this repository comes from CamCraft or from public, citable sources. Nothing comes from other CAM software.

- **Posted programs and post scripts.** Every posted program (`.nc`) and every post script (`.cps`) named or tested here is CamCraft's own: the post scripts in [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts) and the programs that CamCraft posts from its own test cases and examples. CamCraft writes its post scripts clean-room; `.cps` is only the file extension that CamCraft uses. No post processor, posted program or other output of Autodesk Fusion, HSMWorks or any other CAM product is read, used or tested here.
- **Control facts.** Control facts come from the controls' published manuals and documentation (for behaviour only), written in our own words with the document and the page. No manual is committed, and each note is checked so that it copies no long phrase from a manual.
- **External tools.** Copyleft tools, under GPL or LGPL (for example LinuxCNC `rs274`), run only as separate programs in test harnesses, inside their own containers. Their code is not copied into this repository or linked into our crates.
- **Vendor names.** A product name appears here only to say what is excluded (for example in a clean-room filter that rejects such sources), or as the name of a control that a fact describes.

## Rules

Read [AGENTS.md](AGENTS.md) before you contribute. In short: the CamCraft clean-room rules apply, code follows CamCraft's conventions so that it can move across as is, and nothing private is committed.

## Licence

Apache License 2.0, the same as CamCraft. See [LICENSE](LICENSE).
