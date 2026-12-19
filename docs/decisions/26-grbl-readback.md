---
issue: 26
summary: "Grbl 1.1 lint rules from verified facts (10, seeded faults); Grbl simulator read-back is a spike, not in the nightly lane because its response stream was unreliable"
---

## CamCraftLabs#26 - Grbl-family lint rules and a Grbl simulator read-back spike

**Decided (1): the Grbl simulator is not a usable independent read-back yet.** `grbl-sim` (GPL, Grbl 1.1h) builds and runs headless in a container, but its output was not reliable enough to compare with the goldens. The read-back is not in the nightly workflow. The harness and the comparison code stay in the repository, marked experimental, so that the next attempt starts from them.

**Why (1).** What was tried, on a colima docker host, in a throwaway Debian container (`lane/grbl-sim-build.sh`, pinned commits):
- It needs two build-time edits to run at all on a current gcc: `-fcommon` (duplicate definitions), and a 64-bit integer sum in `platform_ns()` (the double-to-`uint32_t` cast is undefined and gives a constant, so simulated time never advances and nothing is ever answered). The edits are `sed` lines in the build script; the simulator source is not copied into this repository.
- The simulator ends on Ctrl-F or end of input as soon as the state is idle, which can be between two blocks, so part of the program never runs. A third edit makes it wait for an empty planner and input buffer.
- Grbl holds at `M0`; the harness removes `M0` from the text it sends.
- It runs the 16 MHz controller tick by tick, close to real time, and its clock factor (`-t`) overflows 32-bit arithmetic when large. With a small factor one golden took minutes and the run of a golden set was projected at hours; with a large factor, runs stalled at random.
- Worst, the response stream was not trustworthy: in the first two goldens of a full run (`carvera/contour_disc_hole.nc`, `contour_tangential_lead.nc`), valid lines got `error:1` or `error:33`, and responses were missing (45 and 0 responses for 60 lines). The same happened to the laser golden in the first spike. This looks like lost or garbled serial input in the simulator, not a post fault (the Grbl lint rules find nothing in the matching Grbl goldens, and the same arcs and moves are valid G-code). The cause is not proved.
Per the issue's rule (no headless simulator that works: stop after the spike), the full read-back was not run, and no noise list was written. `pilot/grbl-noise.toml` is empty on purpose.

**Decided (2): Grbl lint rules ship now, from verified facts.** `rules/grbl.toml` has 10 rules, all `error`, each from a verified fact in `data/ncfacts/grbl.jsonl` with its page of the Grbl v1.1 wiki export, and each with a seeded fault in `lane/seeded-faults.toml` (test `every_error_rule_has_a_seeded_fault`). They give zero findings on all 15 `grbl`, `grbl-laser` and `synth_grbl` programs of CamCraft `upstream/main`, and all 30 seeded faults are caught. A new check kind `allowed_codes` (a list of the G and M codes that a control runs) carries the unsupported-code fact (Grbl error 20).

**Why (2).** The rules are independent of the simulator and are the part of the issue that can be proved with the data at hand.

**Decided (3): the rules apply to the `grbl` and `grbl-laser` posts only.** grblHAL, FluidNC, Carvera and TinyG programs are mapped to a family with `grbl_sim = true` and no rule set. The goldens show why: TinyG writes `G64` and `M6`, grblHAL writes `G81`, `G82`, `G73`, `G99`, Carvera and grblHAL write `M6`; the Grbl 1.1 list rejects all of them. No verified facts exist for those controls in `data/ncfacts/`.

**Dropped.**
- A nightly workflow job for the simulator: it would be red or flaky from the first night.
- Scaling the F words and raising `$110`-`$122` to speed the run: tried; it did not fix the garbled responses and it distorts the program that is read back.
- Applying the Grbl rules to the other four posts: they would fire on valid code of those controls.
- `grbl-sim` patch files in the repository: they would be GPL-derived text; three `sed` lines in a script are used instead.

**Cost to change.** A working simulator run needs `lane/grbl-sim-run.sh` to give a clean response stream; then `pilot/grbl-noise.toml` gets its entries from the first full run, and a `grbl-readback` job is added to `nclint-lane.yml` (a copy of the rs274 `readback` job with `lane/grbl-readback.sh`). The Rust side (`grbl_sim.rs`, `nc-lint readback --grbl-blocks`) is tested with hand-written output and needs no change. Another candidate to try: the FluidNC simulator (not tried).
