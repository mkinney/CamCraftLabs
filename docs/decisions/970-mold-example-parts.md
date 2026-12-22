---
issue: 970
summary: "Mold example parts as their own tools/mold-examples set with the issue's volumes as known answers; the mold check findings and the pictures are stored from the reader output; the process mapping awaits the human comparison of CamCraftLabs#970"
---

## CamCraftLabs#970 - Mold example parts with known answers

**Decided.** The example parts are their own set: the SolidCraft command scripts live in
`tools/mold-examples/<name>.json` (the `{note, commands}` form of `tools/mold-parts`), the built STEP,
the reader output and the known volumes go to `data/mold/examples/` (the designs to
`tools/mold-examples/designs/`), and the known volumes of the issue's table are the expected answers
in `data/mold/examples/expected.json`. Each part that fits a check process today is checked with it
and its expected findings are stored with the part (settings and rules); `crates/mold/tests/examples_970.rs`
checks the scripts are well formed and, in every CI, that the stored reader output gives each part's
expected findings and its known volume. A part with more than one known answer lists its further
checks under `also`, each with its own settings and rules (bottle-shape: the splits through the axis
along X and Y, with no undercut; housing-side-hole: the side action). A check with an undercut
also stores where it is (`held`: the faces and the range of Z), because the count alone passed on
the wrong undercut: the housing's whole cavity, and the bottle's belly over its base. A finding that
is wrong for its part is not stored as a known answer: it goes under `known_wrong` with the issue that holds the fault (float: CamCraftLabs#1064),
and the test then accepts the finding up to its stored count, or its absence, so the fix of the
fault does not turn CI red. The three silicone parts (fluted-cup, grooved-ring,
blind-pocket) carry `check: CamCraftLabs#961`: their rheology checks are not in the tool yet. The
NAVTRA pipe spool is a self-contained worked example under `tools/mold-examples/pipe-spool/`
(builder, casting, mold, core box), its casting 983.6 cm3. The pictures are `mold render` output,
committed under `docs/images/mold-examples/`. The process mapping is a proposal: a person or a second
reviewer must compare the findings with the issue's table before they are taken as the expected
output (the issue's own gate), so the comparison done here is written under each part of
`docs/mold-examples.md` and left for the owner to confirm.

**Why.** The example parts (one per kind of mold, for tests, docs and users) are a different set from
the CamCraftLabs#232 part-check test parts, so they get their own folder and their own expected file
rather than rows in the shared `data/mold/expected.json` (AGENTS.md, no shared lists; the same
self-contained shape as CamCraftLabs#972). The volumes are the issue's published known answers. The
reader output is stored because the mold check and the pictures read it, and the CI can then check
the findings without SolidCraft or docker (the reader JSON is a plain file); the SolidCraft build
lane (volume from a fresh build) and the reader lane (stored output against a fresh read) stay gated,
the first on `MOLD_SOLIDCRAFT_TESTS=1`, the second on `MOLD_DOCKER_TESTS=1`, the repo's established
shape for lanes CI cannot run. The findings are stored as expected output because the issue asks for
it, with the human comparison gate flagged for the owner rather than skipped: every part's findings
are written next to the issue's expectation, so the review is a comparison, not a search.

**Dropped.** Recomputing the volume in CI from a fresh SolidCraft build: CI has no SolidCraft, so the
volume check runs off the stored reader output (within half a per cent of the known answer, the
reader's tessellation) and the build lane runs where SolidCraft is. Wiring the reader lane into the
CI's `machinability-step` job: that needs a line in the shared `.github/workflows/ci.yml` (AGENTS.md,
no shared lists), so the lane runs where a reader is available and the CI checks the stored output.
Replacing `flanged-pipe` with the pipe spool: the issue allows either, so both are kept
(flanged-pipe in the table, the pipe spool beside it); the material table has no cast iron, so the
spool stays a worked example of the build, not a checked part. Checking the three silicone parts with
the rubber process: the issue ties their stretch and trapped-air checks to CamCraftLabs#961, whose
rheology is not in the tool, and the default injection findings on them are noise, so they carry the
#961 marker instead.

**Cost to change.** Folding the parts into the CamCraftLabs#232 framework would mean adding them to
`data/mold/expected.json` and the mold-parts tests, the shared files the no-shared-lists rule avoids.
When CamCraftLabs#961 adds the silicone checks, the three parts lose their `check` marker and gain
settings and rules the same way the other five have. Wiring the reader lane into CI is one step in
the `machinability-step` job when the owner wants it. When the material table gains cast iron, the
pipe spool can be checked as a sand casting part.
