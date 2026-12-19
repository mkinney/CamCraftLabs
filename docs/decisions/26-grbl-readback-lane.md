---
issue: 26
summary: "Grbl-family read-back in the lane: validator of grbl-sim (Grbl's own parser in check mode) replaces the streamed simulator, M0 stripped, comparison lets a move to the reached place use no row, 9-entry noise list (error 20), non-blocking `grbl-readback` job, 70 goldens at 0 untriaged; no FluidNC or Carvera rules (no verified facts)"
---

## CamCraftLabs#26 - Grbl-family read-back in the nightly lane

**Decided (1): the independent read-back is Grbl's own parser, run through the validator of `grbl-sim`.** The `grbl-sim` project (GPL) builds a second program, `gvalidate.exe`, that links Grbl 1.1h's G-code parser and answers each line as Grbl does (`ok` or `error:N`). It needs no serial port, no clock and no stepper. `lane/grbl-sim-build.sh` builds it from pinned commits in a throwaway Debian container, with three `sed` edits and `-fcommon`; `lane/grbl-validate-run.sh` runs it on each program; `lane/grbl-readback.sh` collects the output and calls `nc-lint readback --grbl-blocks`. This replaces the streamed simulator run of `26-grbl-readback.md` (Decided 1), whose response stream was not reliable.

**Why (1).** The streamed run lost or garbled input and took minutes for one program. The validator gives one exact answer for each line and runs in milliseconds. The first CI run found two faults of the harness (below). The run after the fixes read all 70 programs and gave 100 findings that the noise list explains and 0 that it does not. The three `sed` edits:
- It stopped at the first error. The edit lets it go on, so each line gets its answer.
- It sets no machine state, and a program end, a dwell or a spindle change then waits forever for a planner that never runs (the first CI run hung on every file). The edit starts the parser in Grbl's own check mode (`$C`), which parses every line and plans no motion.
- After each answer it prints the parser position (mm) to stderr. The run script turns these into rows of steps (1/250 mm), one for each line that moved the position, which is the layout that `grbl_sim.rs` already read. The positions are the parser's end points; arcs end at their end point, and the parser checks arc radius (error 33), so arc faults still show.

**Decided (2): two harness edits to the text that is sent.** `M0` is removed (Grbl holds at a program pause until a person presses cycle start, and the validator never returns); the line keeps its place, so the answer count stays one for each line. A final newline is added only when the file has none (an extra empty line got an extra `ok`).

**Decided (3): a position-only run lets a move that goes to the place already reached match without using a row.** The validator prints a row only where the position changes, and the program's start position is not known to the comparison. `G0 Z5`, `G0 X0 Y0`, `G0 X0 Y0 Z2` on the slot goldens made the second line use the row of the third, and every later move was reported missing. The shortcut applies to position-only runs (`CanonKind::Unknown`), not to rs274. Two tests pin it, one of them that a move to another place is still reported (`grbl_sim_tests.rs`).

**Decided (4): the noise list has 9 entries, all Grbl error 20, one for each code of another control.** `M6`, `M7`, `G64`, `G98`, `G99`, `G73`, `G81`, `G82`, `G83`. Each reason names the facts file (`data/ncfacts/grbl.jsonl`, `grblhal.jsonl`, `carvera.jsonl`, `tinyg.jsonl`) that shows the control runs the code or Grbl does not. The key is the code, not the post, so the list cannot tell which post wrote it; the lint rule sets (`grbl` has `allowed_codes`) still catch these codes on a post that must not write them. A test loads the shipped list, requires `error:20` in every entry, and shows that another error number on an `M6` line and error 20 on a plain move stay findings.

**Decided (5): a non-blocking `grbl-readback` job in `nclint-lane.yml`.** It is a copy of the rs274 `readback` job (continue-on-error, 30 minute limit) that runs `lane/grbl-readback.sh` and uploads the report and the raw output. The `pilot/grbl-noise.toml` path is added to the pull request trigger. It stays non-blocking as the rs274 job is, because it reads CamCraft `main`, which can change. Lint is still the gate.

**Decided (6): no rule set for FluidNC or Carvera, and no catalog programs.** FluidNC has no `data/ncfacts/fluidnc.jsonl` (no verified facts, no rules). `carvera.jsonl` has about 70 code facts from the Makera "Supported Codes" page, but all words are optional (`takes_word`), the page is not an exhaustive list (the Carvera post writes `G94` and `M2`, which the facts do not list), and so neither a required-word rule nor an `allowed_codes` rule would be true. Both posts are still read back (their goldens give moves that match and only noise). No CamCraft catalog program is written for a Grbl-family post (the catalog posts are Haas-style and others), so the lane has none to cover.

**Dropped.**
- The streamed `grbl_sim.exe` run (`grbl-sim-run.sh`, removed): time-dependent, unreliable, minutes for each program.
- A FluidNC simulator: not needed now that the Grbl parser gives a clean stream; it would also read a different dialect.
- Compare feed and arc centre: the validator reports positions only, so these stay with the lint rules and the rs274 read-back. The summary line says "matched" for end points.
- Making the job blocking: see Decided (5).
- Patch files of `grbl-sim`: they would be GPL-derived text; three `sed` lines in a script are used.

**Not exercised.** No local run: the container build and run happen in CI only (the author's session had no docker). The comparison and the noise list are unit tested.

**Cost to change.** Another Grbl version needs new pinned commits in `lane/grbl-sim-build.sh` and a new run of the noise list. A rule set for FluidNC or Carvera needs verified facts first (`ncfacts-extract`), then the usual rules, seeded faults and a `rules` key in `lane/families.toml`.
