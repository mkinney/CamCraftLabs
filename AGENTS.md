# AGENTS.md

Rules for each contributor, human or agent. The goal: code that can move into [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft) without a rewrite.

## Clean room (the same as CamCraft)

- Do not read, decompile or trace HSMWorks or Fusion 360 binaries, posts (`.cps` from Autodesk) or their G-code output. Copy none of their text.
- Do not use Renishaw or Fanuc probing macro code.
- Allowed sources: public G-code standards (RS-274, ISO 6983), machine-tool handbooks, control manuals (for behaviour only), published technical literature, and our own notes.
- Control facts are written in our own words, with the manual and the page. Never commit manual text or the manuals themselves.
- GPL and LGPL tools (for example LinuxCNC `rs274`, CAMotics, OpenCAMLib) are called as external programs in tests and harnesses only, inside their own containers. Do not vendor GPL or LGPL code, and do not link it into our crates.
- Each module has a one-line provenance comment: what it implements, and from which public source.

## Code (CamCraft conventions)

- Rust edition 2024, MSRV 1.95. `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass.
- No `unwrap()`, `expect()` or `panic!()` outside tests. Errors are returned, with a clear message.
- Few dependencies. Each new dependency is named and justified in its PR (CamCraft's maintainer decides each one at fold-in).
- Files stay under 400 lines.

## Private data

Commit no secrets, keys, hostnames, private paths, personal data or the maintainer's private project files.

## Work

Work goes through issues and pull requests. Each PR gets a review by someone who did not write it. `main` stays green.

Each new issue gets exactly one kind label (`bug`, `enhancement` or `documentation`), so agents pick it up.

A PR that completes an issue has `Fixes #N` in its body, so the merge closes the issue. A PR that does only part of an issue has `Refs #N`, and its body says what remains.

Each loop run and one-off job reports its final result to the pinned [Job results](https://github.com/mkinney/CamCraftLabs/issues/686) feed using [the reporting command](docs/job-results.md). Report once, with public output links and a `needs-owner` category when blocked. Keep local logs private.

**Produce, then report.** A tool is done when a person can use it: a page on the evaluation site, a downloadable build, a Discord command that answers, or code folded into CamCraft. Work one tool through to usable before the next. A job reports the link to what it made, not an audit. No audit comments on issues; a PR body says what it adds and what remains.

**No shared lists.** A PR adds files of its own, and no line to a list that other PRs also edit ([docs/layout.md](docs/layout.md)): the index line of a decision is in the front matter of its file, a changelog entry is a file `crates/<plugin>/changelog.d/<issue>-<slug>.md`, and each rule, sketch and check is a file.

**Decisions: critical ones only.** A PR writes `docs/decisions/<issue>-<slug>.md` (see [docs/decisions/README.md](docs/decisions/README.md)) only when it decides something critical:
- safety of machine output (what G-code is accepted, refused or emitted; a check that can pass a bad program),
- clean room or licence (a source, a GPL boundary, a dependency),
- private data or publishing (what goes public, where, deploy and secrets),
- a data format or schema that others depend on (ncfacts, findings, support records),
- anything the owner or CamCraft's maintainer decided.

Everything else needs no decision file. If unsure whether it is critical, write the file.

## Fold-in to CamCraft

A piece moves into CamCraft through a normal CamCraft PR, under CamCraft's AGENTS.md. Its CamCraft issue links back here.
