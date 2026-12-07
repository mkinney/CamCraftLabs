# CamCraftLabs

Utilities and experiments for [CamCraft](https://github.com/NeoTech/Camcraft), a clean-room CAM (computer-aided manufacturing) system in Rust. CamCraft turns 3D models into NC programs (G-code) for CNC machines. Code here is proved first, then folded into CamCraft when it is useful.

## Utilities

| Utility | What it does | Status |
|---|---|---|
| [`nc-lint`](#nc-lint) | Checks a posted NC program against the rules of its control's G-code dialect, and compares it with an independent interpreter | Pilot merged ([report](docs/pilot-report.md)) |
| [`ncfacts`](#ncfacts) | Verified control facts as data files, with a Rust loader | In review ([PR #12](https://github.com/mkinney/CamCraftLabs/pull/12)) |
| [`ncfacts-extract`](#ncfacts-extract) | Turns a control manual (PDF or scan) into `ncfacts` on your own computer | In review ([PR #11](https://github.com/mkinney/CamCraftLabs/pull/11)) |
| `camcraft-audit` | An MCP server that audits posted programs (`audit_nc`) and saved projects (`audit_project`), in the shared findings form ([guide](docs/camcraft-audit.md)) | First version in review; `audit_toolpath` and most `audit_project` areas remain (CamCraftLabs#19) |
| [`nc-sim`](docs/nc-sim.md) | Data-driven simulator of an NC control (rules from `ncfacts`, machine as a file); first machine Tormach 770MX with PathPilot, checked against `rs274` and seeded faults | Step 1 in review (CamCraftLabs#46) |
| [`never-crash`](docs/never-crash.md) | Property and fuzz tests that check CamCraft's never-crash rule through its public crates | In review |
| [`support-tiers`](#support-tiers) | Support rating for each CamCraft post and feature (Native to Borked) from accepted reports, with software checks beside it | Prototype, local page only (CamCraftLabs#39) |
| [`discord-bot`](#discord-bot) | Slash commands on Discord for the Labs tools that are merged (local test endpoint only) | In review |
| [`support-status`](#support-status) | Where each post and machine stands, what is missing, and what a user with that machine can do to help; machines, capabilities and materials | Prototype, local page only (CamCraftLabs#40) |
| [`mutation-check`](docs/mutation-check.md) | Asks whether the tests of a CamCraft PR would notice a wrong changed line (`cargo-mutants` on the diff), and reports in the shared findings form | In review (replay on 11 merged PRs in the doc) |
| [`hygiene`](hygiene/README.md) | Links, spelling, dependency licences and advisories, and semver checks over a CamCraft ref, in the shared findings form | Baseline done ([report](docs/hygiene-baseline.md), CamCraftLabs#56) |
| [`machinability`](#machinability) | Rates how easy a part is to mill on a 3-axis mill (STEP in; score, findings, MCP tool `analyze_part`) | First check set, no web page yet (CamCraftLabs#33) |
| [Model ranking by swarm role](docs/models/2026-12-06/README.md) | Which model fits which CamCraft swarm role: score 0-100, cost and time per task for 16 models in 9 roles, a recommended model and a cheap alternative per role, local models, and a [method](docs/models/2026-12-06/method.md) with scripts to rerun it. Information for choosing models, not a trust rule | Published 2026-12-06 (CamCraftLabs#61) |
| [`review-card`, `review-tui`](docs/review-tui.md) | Evidence card of a CamCraft PR head (output diff, risk class, checks, reviews) and a terminal UI for the maintainer's merge decisions; sign, hold and ask are dry runs | In review (CamCraftLabs#31, part 1 and the dry-run TUI) |
| `cl-check` | Independent gouge check of 3-axis toolpaths | Pilot in review ([PR #21](https://github.com/mkinney/CamCraftLabs/pull/21), [report](docs/clcheck-report.md)) |
| [`refs`, `formulas`](docs/refs.md) | Open-access references and published formula facts as data; a crate of the formulas, and a harness that checks CamCraft's own functions against them | In review (CamCraftLabs#20, part 1; [results](harness/camcraft-oracle/results.md)) |

### nc-lint

Build it, then lint one or more programs with a rule set (one TOML file for each control, in [`rules/`](rules); `rules/grbl.toml` covers Grbl 1.1):

```sh
cargo build --release -p nc-lint
target/release/nc-lint lint --rules rules/haas-ngc-mill.toml program.nc
```

Each finding shows the file, the line, the rule, and the manual and page that the rule comes from. The command exits 1 when a rule of severity `error` fires.

Read-back (independent check): LinuxCNC's `rs274` interpreter reads the program, and `nc-lint readback` compares its canonical moves (a `.canon` file: the `rs274` output for one program) with the program:

```sh
target/release/nc-lint readback --noise pilot/rs274-noise.toml program.nc program.canon
```

For all of CamCraft's posted programs, the pilot does this in two steps:

```sh
pilot/rs274-readback.sh <docker-host|-> <camcraft-commit> > rs274-output.txt   # rs274 in a throwaway Docker container
python3 -I pilot/run-pilot.py <camcraft-checkout> rs274-output.txt               # same commit as above; splits the output per program, runs lint and readback
```

`run-pilot.py` writes the results to `pilot/results/`. The noise list holds the known dialect differences that are not faults.

### Findings (shared form)

Every tool reports a finding in one form (crate `findings`): what and where, why it matters (with the source and, when measured, the value against the limit), severity (`unsafe`, `will fail`, `costly`, `note`), suggestions with their trade-offs (or the reason that no safe fix exists), and a stable rule id. `nc-lint lint --format text|markdown|json` prints it. Example, for `G01 X5` with no feed rate set (Fanuc 0i-F rule set):

```
a.nc:1: will fail [FANUC-0IF-MC-03] G01 without a F word in this or an earlier block
    block: G01 X5
    why: A G01 cutting move needs a feed rate. F is modal, but the first G01 must have an F in it or earlier; otherwise the control stops with an alarm.
    source: D74F-0210-PB11-02.1-2018 p.99
    suggestion 1: Add an F word to this block or an earlier one.
        trade-off: The feed must suit the tool and the material; take it from your cutting data.
```

`cl-check` and the formula checks will emit the same form when their pull requests merge (CamCraftLabs#34 stays open for them).

### machinability

Reads a part (STEP, through an OpenCascade container) and reports a score, the number of setups and findings in the shared form. Build the reader once with `docker build -t camcraftlabs-step-reader tools/step-reader`, then:

```sh
cargo build --release -p machinability
target/release/machinability analyze data/machinability/parts/deep_hole.step
target/release/machinability mcp      # MCP server on stdio, tool analyze_part
```

Example (the part with a D4 hole, 24 mm deep):

```
deep_hole.step: score 90 (easy), 1 setup(s) +Z
deep_hole.step, hole D4.00 at (0.0, 0.0, 18.0): costly [MACH-HOLE-DEEP] Deep hole: D4.00 hole, 24.0 mm deep
    why: A twist drill gets harder to use as the depth grows: chips do not leave, coolant does not arrive and the drill wanders. Beyond about 5 diameters the drill must be pecked, and far beyond 10 a special drill is used.
    measured: depth 6.0 x diameter; limit: 5 x
    source: Machinery's Handbook (Industrial Press): drilling, depth to diameter ratio (page not yet checked)
    suggestion 1: Make the hole shorter or larger in diameter.
        trade-off: The shape changes.
```

Rules, settings, score and test parts: [`docs/machinability.md`](docs/machinability.md). Not done yet: the web page, `.solidcraft` input, small-feature checks.

### ncfacts

Facts are in `data/ncfacts/<control>.jsonl`, one fact for each line. Each fact has a key (control, subject, predicate), a value, a short note in our own words, the source document and page, and a `verified` mark. The format is in `docs/ncfacts.md`. The Rust crate `ncfacts` loads, validates and queries the files. (Available when PR #12 merges.)

### ncfacts-extract

`ncfacts-extract intake`, `ncfacts-extract extract`, `ncfacts-extract verify` and `ncfacts-extract audit` turn your own manual into `ncfacts`. The manual stays on your computer. You can use a hosted model API with your own key, or a local model server. Only facts are shared, never pages. Usage is in `tools/ncfacts-extract/README.md`. (Available when PR #11 merges.)

### support-tiers

A prototype of the support rating that NeoTech/Camcraft#5157 researches. The record is `data/support/support.toml` (accepted reports, none yet: every shipped post is Pending). `python3 -I support/build_page.py` builds a static page in `site-out/support/` on your computer; nothing is published. Rules, issue form, intake script and the software-checks column are in [`docs/support-tiers.md`](docs/support-tiers.md). Tests: `python3 -I -m unittest discover -s support -p 'test_*.py'`.

### discord-bot

An HTTP interactions endpoint for a Discord bot (no gateway connection). It checks Discord's request signature, answers only the caller (ephemeral) by default, limits each user and server, and holds no token. It is not deployed and no bot exists yet: it runs on this computer for tests.

| Command | Does | Waits for | State |
|---|---|---|---|
| `/support <post> [feature]` | Support tier by feature, the nc-lint check (not a tier) | #39 (merged); help asks: #40 is merged, not wired in yet | Ready |
| `/ncfact <control> <code>` | Cited facts for a G or M code (document and page) | ncfacts (#2, #32) | Ready |
| `/formula <name> ...` | Scallop height and stepover, chip thinning, rpm, feed, with the source | #20 | Ready |
| `/nclint <file> <control>` | Lints an attached program; findings in the #34 form; the file is not kept | nc-lint, #34 | Ready; the attachment download is not built yet |
| `/helpwanted`, `/report`, `/ican-help` | Help asks and pre-filled forms | #40 (merged; not wired in yet) | Not ready yet |
| `/machinability <file>` | Score and findings for an attached model | #33 (merged; not wired in yet) | Not ready yet |
| `/audit <file>` | Project review of an attached `.camproj` | #19 (merged; not wired in yet) | Not ready yet |

Commands that are not ready are not registered; if one is called anyway, the bot says "not ready yet".

```sh
cargo run -p discord-bot -- commands > commands.json            # the registration JSON (nothing is sent to Discord)
DISCORD_PUBLIC_KEY=<64 hex characters> cargo run -p discord-bot -- serve --root .   # 127.0.0.1:8787, POST /interactions
```

Decisions: [docs/decisions/44-discord-bot.md](docs/decisions/44-discord-bot.md).
### support-status

Next to the tiers: `data/support/status.toml` holds, for each shipped post, its stage, what is missing and the help asks (air cut, measured part, control check, machine data, manual pages, review), each with what we send, what we need, the time and a safety note. `python3 -I support/ask_message.py <ask id>` prints a ready-to-send message (it sends nothing). The report form and the "I can help" form use pick lists (vendor, model, control, machine type, capabilities, material) with "Other (type it)"; machines that users type become candidates in `data/support/candidates.toml`. The local page filters machines by type, capability, vendor, control, tier, stage and material. The public data names no person. See [`docs/support-status.md`](docs/support-status.md).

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
