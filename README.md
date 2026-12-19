# CamCraftLabs

Utilities and experiments for [CamCraft](https://github.com/NeoTech/Camcraft), a clean-room CAM (computer-aided manufacturing) system in Rust that turns 3D models into NC programs (G-code) for CNC machines. Each tool is tried out here first, and moves into CamCraft once it proves useful. The tools that run in the browser are on the [Labs site](https://labs.craftydevs.org/).

## Utilities

Status: **works** (merged and usable), **pilot** (usable, with open work or a known limit) or **planned** (not built yet). The tool name links to its install steps, usage and examples.

| Tool | What it does | Status | Try it |
|---|---|---|---|
| [`nc-lint`](docs/tools/nc-lint.md) | Checks a posted NC program against the rules of its control, with the manual page of each rule. | works | |
| [`nclint-web`](docs/nclint-web.md) | nc-lint in the browser: paste a program, pick the control, read the findings; nothing is uploaded. | works | [labs.craftydevs.org/nclint-web/](https://labs.craftydevs.org/nclint-web/) |
| [`findings`](docs/tools/findings.md) | The one report form that all tools share: what, where, why, and what to do. | works | |
| [`ncfacts`](docs/tools/ncfacts.md) | Cited facts about NC controls as data files, with a Rust loader. | works | |
| [`ncfacts-extract`](docs/tools/ncfacts-extract.md) | Turns your own control manual into `ncfacts` on your own computer. | works | |
| [`camcraft-audit`](docs/tools/camcraft-audit.md) | An MCP server that audits posted programs, saved projects and toolpaths. | pilot | |
| [`nc-sim`](docs/tools/nc-sim.md) | Simulates an NC control from data: what it accepts, the path, the machine limits and the cycle time. | pilot | |
| [`gcode-sim`](docs/tools/gcode-sim.md) | Simulates a posted program on a stock block, writes the machined part, and compares it with the model: over-cut, material left, pass or fail. Rebuilds a 2.5D part as an editable SolidCraft model. | pilot | |
| [`cl-check`](docs/tools/cl-check.md) | An independent gouge and collision check of 3-axis, indexed, 5-axis and lathe toolpaths. | works | |
| [`offset-check`](docs/tools/offset-check.md) | Checks CamCraft's 2D offsets against two independent offset libraries. | works | |
| [`schema-fingerprint`](docs/tools/schema-fingerprint.md) | Flags a changed saved project type that has no version bump or migration fixture. | works | |
| [`never-crash`](docs/tools/never-crash.md) | Property and fuzz tests for CamCraft's never-crash rule. | works | |
| [`mutation-check`](docs/tools/mutation-check.md) | Asks whether the tests of a CamCraft PR would notice a wrong changed line. | works | |
| [`pin-check`](docs/tools/pin-check.md) | Asks whether a fix PR's new tests fail on the commit before the fix. | works | |
| [`hygiene`](docs/tools/hygiene.md) | Link, spelling, licence, advisory and semver checks over a CamCraft ref. | works | |
| [`pr-lint`](docs/tools/pr-lint.md) | Mechanical checks of a pull request before review: body, decision file, file sizes, forbidden Rust calls. | works | |
| [`flow-telemetry`](docs/tools/flow-telemetry.md) | Read-only flow numbers of a repository's pull requests for a date range. | works | |
| [`refs`, `formulas`](docs/tools/refs-formulas.md) | Open-access references and published machining formulas as data, with a crate and a check of CamCraft's functions. | works | |
| [`formulas-web`](docs/evaluation-site.md#pages) | The published formulas as a calculator in the browser, each with its source and page; it suggests no cutting value. | works | [labs.craftydevs.org/formulas-web/](https://labs.craftydevs.org/formulas-web/) |
| [`machinability`](docs/tools/machinability.md) | Rates how easy a part is to mill on a 3-axis mill and marks the problem faces in 3D. | works | [labs.craftydevs.org/machinability/](https://labs.craftydevs.org/machinability/) |
| [`mold`](docs/tools/mold.md) | Checks a part for injection molding along a pull direction: draft, undercuts, walls, corners, ribs and bosses. | works | |
| [`moldability`](docs/mold.md#in-the-browser) | The mold checks in the browser: drop a STEP or STL file or a SolidCraft design and see the problem faces in 3D, with the reason and the fixes; nothing is uploaded. | works | [labs.craftydevs.org/moldability/](https://labs.craftydevs.org/moldability/) |
| [`review-card`, `review-tui`](docs/tools/review-card.md) | An evidence card of a CamCraft PR and a terminal UI for merge decisions. | works | |
| [`patch-id-check`](docs/tools/patch-id-check.md) | Tells whether a review still applies after the PR's head moved. | works | |
| [`support-tiers`](docs/tools/support-tiers.md) | A support rating for each CamCraft post and feature, from measured test parts. | works | [labs.craftydevs.org/support/](https://labs.craftydevs.org/support/) |
| [`support-status`](docs/tools/support-status.md) | Where each post and machine stands, and how a user can help. | works | |
| [`discord-bot`](docs/tools/discord-bot.md) | Slash commands on Discord for the Labs tools; deployed through CamCraft Bot, not yet tried from Discord. | pilot | |
| [`graphify-import`](docs/tools/graphify-import.md) | Links a local graphify code graph to `ncfacts` and to the documents of a local library. | works | |
| [`camcraft-postcheck`](docs/tools/postcheck.md) | Checks a posted program against its control's cited facts: modal groups, canned cycles, state before motion, tool change, spindle, arcs, feed and soft limits; with an rs274 cross-check. Ready to fold into CamCraft. | works | |
| [`postcheck-web`](docs/tools/postcheck.md#in-the-browser) | The post checker in the browser: drop a whole mill program, pick the control, read what the control would refuse, with the manual page; nothing is uploaded. | works | [labs.craftydevs.org/postcheck-web/](https://labs.craftydevs.org/postcheck-web/) |
| [`camcraft-nclint`, `camcraft-ncfacts`](docs/fold-in.md) | nc-lint and ncfacts as libraries ready to copy into CamCraft, with a CI job that tries the copy. | works | |
| [Model ranking by swarm role](docs/models/2026-12-06/README.md) | Which model fits which CamCraft swarm role, with score, cost and time per task. | works | |

Open limits: the Discord bot waits for its test-server run through the CamCraft Bot ([#167](https://github.com/mkinney/CamCraftLabs/issues/167)); nc-sim waits for real-machine runs ([#121](https://github.com/mkinney/CamCraftLabs/issues/121)); support-tiers has one accepted post so far ([#171](https://github.com/mkinney/CamCraftLabs/issues/171)); camcraft-audit waits for a recorded run inside CamCraft ([#162](https://github.com/mkinney/CamCraftLabs/issues/162)).

**Labs site.** `scripts/site/build.sh` builds the site; CI checks it on every pull request and deploys it from `main`. See [docs/evaluation-site.md](docs/evaluation-site.md).

**Other folders.** Data (facts, formulas, references, support, test parts, the schema) and the council reports: [docs/tools/data.md](docs/tools/data.md).

**Job results.** The pinned [results feed](https://github.com/mkinney/CamCraftLabs/issues/686) collects finished, failed and blocked jobs. [Report a job](docs/job-results.md).

## Words and acronyms

| Term | Meaning |
|---|---|
| CAM | Computer-aided manufacturing: software that makes the toolpaths and the machine program from a part model |
| Catalog | CamCraft's example projects (`examples/catalog/`) with their posted programs |
| Clean room | Building from public documentation and our own work only, never from another product's code, posts or output |
| CNC | Computer numerical control: a machine tool that a program drives |
| Control | The computer of the machine that reads the NC program (for example Haas NGC, Fanuc 0i, LinuxCNC, Tormach PathPilot) |
| Counted review | The independent review of a CamCraft PR that counts toward its merge; a pre-review is advisory |
| Dialect | The rules and codes of one control family, where they differ from the standard |
| Fold-in | Moving a proved utility from this repository into CamCraft, through a normal CamCraft pull request |
| Golden | A stored, reviewed output file that a test compares with new output |
| Gouge | A cut into the finished part that should not happen |
| GPL, LGPL | Copyleft licences: code under them that is copied or linked brings their terms with it. We only run such tools as separate programs |
| graphify | A tool that builds a graph of a code repository in a local `graphify-out/` folder; the graph is never published |
| kb | A library of manuals and other documents with search, from which ncfacts are taken; it stays on the user's computer |
| MCP | Model Context Protocol: the interface that agents use to drive CamCraft without its window |
| MSRV | Minimum supported Rust version (1.95, the same as CamCraft) |
| Mutation | A deliberate small change to the code, to show whether a test notices it |
| NC program, G-code | The program that the machine's control runs (`.nc` files). The standard is RS-274 / ISO 6983; each control has its own dialect |
| ncfacts | Cited facts about NC controls (control, subject, predicate, object, document, page), in `data/ncfacts/` |
| OCR | Optical character recognition: turns a scan into text |
| Post, post processor | The part of CamCraft that writes the NC program for one control (see "Provenance") |
| Read-back | Reading a posted program with a different interpreter and comparing the moves with what we meant |
| `rs274` | LinuxCNC's standalone G-code interpreter, run as a separate program to read a posted program independently |
| Seeded fault | A deliberate error put into a test program, to prove that a check catches it |
| Swarm, swarm role | CamCraft's group of agent sessions that work on its issues and PRs, and the job one session does there |
| Tier | The support rating of one feature of one post: Native, Platinum, Gold, Silver, Bronze, Borked, or Pending. It is not a safety certificate |
| Toolpath, CL | The path of the tool. CL (cutter location) data is the toolpath before the post turns it into an NC program |

## Provenance

Everything in this repository comes from CamCraft or from public, citable sources. Nothing comes from other CAM software.

- **Posted programs and post scripts** named or tested here are CamCraft's own: the post scripts in its [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts) (written clean-room; `.cps` is only the file extension CamCraft uses) and the programs CamCraft posts from its own test cases. No output of Autodesk Fusion, HSMWorks or any other CAM product is read, used or tested here.
- **Control facts** come from the controls' published manuals (for behaviour only), in our own words with the document and page. No manual is committed, and each note is checked so that it copies no long phrase.
- **External tools** under GPL or LGPL (for example LinuxCNC `rs274`) run only as separate programs in test harnesses, inside their own containers; their code is not copied or linked.
- **Vendor names** appear only to say what is excluded, or as the name of a control that a fact describes.

## Rules

Read [AGENTS.md](AGENTS.md) before you contribute. In short: the CamCraft clean-room rules apply, code follows CamCraft's conventions so that it can move across as is, and nothing private is committed.

## Licence

Apache License 2.0, the same as CamCraft. See [LICENSE](LICENSE).
