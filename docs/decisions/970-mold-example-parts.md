---
issue: 970
summary: "Mold example parts as their own tools/mold-examples set with the issue's volumes as known answers; the volume check is a gated SolidCraft build; the moldability findings and pictures await the STEP reader output"
---

## CamCraftLabs#970 - Mold example parts with known answers

**Decided.** The example parts are their own set: the SolidCraft command scripts live in
`tools/mold-examples/<name>.json` (the `{note, commands}` form of `tools/mold-parts`), the built STEP
and design go to `data/mold/examples/` and `tools/mold-examples/designs/`, and the known volumes of
the issue's table are the expected answers in `data/mold/examples/expected.json`.
`crates/mold/tests/examples_970.rs` checks the scripts are well formed in every CI and, gated on
`MOLD_SOLIDCRAFT_TESTS=1`, builds each part with the SolidCraft headless CLI and checks its volume
against the known answer. The NAVTRA pipe spool is a self-contained worked example under
`tools/mold-examples/pipe-spool/` (builder, casting, mold, core box), its casting 983.6 cm3. The
moldability findings, the process choices and the pictures are not stored yet: they need the STEP
reader output, and the process mapping needs a person to compare it with the table.

**Why.** The example parts (one per kind of mold, for tests, docs and users) are a different set from
the CamCraftLabs#232 part-check test parts, so they get their own folder and their own expected file
rather than rows in the shared `data/mold/expected.json` (AGENTS.md, no shared lists; the same
self-contained shape as CamCraftLabs#972). The volumes are the issue's published known answers, and
building each part to check its volume is the repo's established lane for SolidCraft-dependent tests
(gated, because CI does not have SolidCraft). The pipe spool is a full sand-casting mold (casting,
split pattern, core, core box, sand halves, flask), not a single part, so it is a worked example of
its own rather than a row of the single-part table.

**Dropped.** Recomputing the volume in CI without SolidCraft: that needs the committed reader output
(`.brep.json`), which needs the OpenCascade STEP reader (docker or OCP); it is not available here, so
the volume check is the gated build lane and the CI check is script well-formedness plus the stored
known answers. Storing the moldability findings and the pictures now: they read the same reader
output, so they follow once `make.sh` has a reader. Replacing `flanged-pipe` with the pipe spool: the
issue allows either, so both are kept (flanged-pipe in the table, the pipe spool beside it).

**Cost to change.** Folding the parts into the CamCraftLabs#232 framework would mean adding them to
`data/mold/expected.json` and the mold-parts tests, the shared files the no-shared-lists rule avoids.
Once the reader output exists, the findings and picture tests and the site pages
(`scripts/site/moldability_examples.py`) follow, and a person confirms the process mapping before the
findings are stored as expected output.
