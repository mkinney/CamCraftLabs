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

A PR that completes an issue has `Fixes #N` in its body, so the merge closes the issue. A PR that does only part of an issue has `Refs #N`, and its body says what remains.

Each PR records its decisions (what was chosen, why, what was dropped) in its own file `docs/decisions/<issue>-<slug>.md`. See [docs/decisions/README.md](docs/decisions/README.md).

## Fold-in to CamCraft

A piece moves into CamCraft through a normal CamCraft PR, under CamCraft's AGENTS.md. Its CamCraft issue links back here.
