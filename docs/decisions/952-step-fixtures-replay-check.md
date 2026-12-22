---
issue: 952
summary: "STEP fixtures for recon: the 12 prismatic coverage cases carry their solidcraft-cli STEP export; the replay-and-compare check replays a script, imports the STEP and passes only what inspect.compare calls identical within the kernel's own 0.01 mm tolerance; the pairs file lives in ci/, not coverage/"
---

## CamCraftLabs#952 - STEP fixtures and a replay-and-compare check for recon

Critical because the fixture pair format (`{step, script}`) and the pass criterion are the
contract a STEP-reconstruction tool builds against (tangency-labs/solidcraft#11151), and a check
that can pass a wrong rebuild would certify bad output.

**Decided.**

- **Fixtures.** The 12 prismatic coverage cases named in the issue (01-box, 07-extrude,
  08-extrude-cut, 13-hole-simple, 14-hole-drilled, 15-hole-counterbore,
  16-hole-countersink, 18-fillet, 19-chamfer, 24-pattern-rectangular, 25-pattern-circular,
  26-mirror) each carry their STEP export committed next to the script
  (`coverage/<case>.step`). The exports were made with `solidcraft-cli run <case>.json --out
  <case>.step` (SolidCraft headless 0.67.0), which answers the issue's first gate: the CLI
  exports STEP (ISO 10303-21 text, AP242 schema). All files stay synthetic: each is the export
  of a case this repository already builds from commands.
- **The check.** `ci/step_replay_check.py` takes one `--step`/`--script` pair or a pairs file
  (`ci/step-fixtures.json`, paths relative to the file). For each pair it replays the script on a
  fresh design (as the package builds its designs), renames the replayed bodies with the
  `replay__` prefix, imports the STEP with `file.insert_step` and runs `inspect.compare` once per
  body, replayed against imported, matched by name. A script is `{"commands": ...}` or a coverage
  case with the same list under `"design"`.
- **Coverage before compare.** After the import and before comparing, the check measures the
  design again to inventory the imported bodies and requires a complete one-to-one
  correspondence with the replayed bodies. A STEP carrying a body the script does not rebuild, or
  missing a body the script rebuilds, fails the pair; compare-by-name alone would pass such a
  partial reconstruction (review of this PR, P1).
- **Pass criterion.** A part passes only when the kernel's own reply says `identical` within the
  kernel's fixed 0.01 mm tolerance. The check reports each part's volume and bounding-box
  difference from the compare reply; it does not apply a tolerance of its own.
- **Pairs file in `ci/`.** `coverage_check.py` reads every `*.json` in the coverage folder as a
  case, so the pairs file lives in `ci/` and points at `../coverage/` by relative path.

**Why.** The rename-then-import order is forced by SolidCraft's naming: an imported body keeps
the name from the STEP, and a repeated body name is renamed without an error, so comparing by
name only works once the replayed bodies are out of the way. The kernel's tolerance is not
configurable (`inspect.compare` ignores a `tolerance_mm` parameter, measured on 0.67.0), and it
is the same comparison the recon issue names, so one number serves both sides. Name mismatches
between replay and STEP surface as a coverage failure that names the missing or extra bodies.

**Dropped.** Comparing STEP against STEP with build123d's `compare_step.py` (the checking skill's
tool): it verifies the STEP file, not the script that rebuilds it, and it pulls an external
Python stack into CI for what the kernel already measures. Exporting the replayed design to a
second STEP and diffing the two files: one more tessellation between the check and the claim.

**Cost to change.** The pair format is one JSON list of `{step, script}`; adding cases means one
STEP export and one line in `ci/step-fixtures.json`. If SolidCraft ever makes the compare
tolerance configurable or changes the `identical` reply, `summarize()` in the check is the only
place that reads it.
