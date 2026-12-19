---
issue: 24
summary: "offset-check catalog cases, last slice: four comparison modes (loops, on, rings, inside), boundary kinds `circle`, `sketch` and open sides, direction left free for edge work, drills and threads listed as not an offset, shared findings form; observations for CamCraft's owner recorded, not filed"
---

## CamCraftLabs#24 - offset-check: all 2D catalog cases, sketch fixtures, findings form

**Decided.**
- Every operation of the seven `2d/*` catalog cases of CamCraft is a case in `lane/offset-check.toml`, plus the two sketch fixtures `sketch_chamfer_c274_whole` and `_picked`. 34 rows now (10 hard cases, 21 catalog and fixture cases, 3 seeded faults). Of the 21, 15 agree with both references and 6 make no offset path and say why. None is a difference. Worst Hausdorff distance on a real case: 0.0078 mm.
- Four ways to compare, chosen in the case file with `mode`:
  - `loops` (default): the closed loops of each Z level against the reference loops. Slots, the first-part pocket, bores, circular pockets, edge work and the sketch chamfers.
  - `on`: every cutting move lies on a reference loop; at most two lead moves at each end are cut off, and a lead that gouges is not cut off (a lead point on the model's side of the boundary, or nearer to it than the tool reach, keeps the move in the comparison, where it fails; not for `side = "edge"`); `min_coverage` asks that the best Z level covers the loop. For `2d/contour-tabs`: the tab gaps are at the lower levels, the top level runs all around.
  - `rings`: the same against the rings of the region at a fixed spacing (`step_param`); a short move from one ring to the next (up to two spacings) is a link. Each ring must also be cut at each Z level on its own: at least 90% of its length (`min_coverage` sets another share) lies on kept moves, reference points in the air left out, so a ring that is missing at any one Z level is a difference. `step_param` is a fraction of the tool diameter; a value above 1 is refused as probably mm. For the `Pocket finish` of `2d/adaptive-pocket`.
  - `inside`: no cutting move leaves the offset region (even-odd rule, island holes count as outside); `reach` is the largest distance from the boundary to the nearest move, reported, and a limit only when the case file sets one. For the adaptive and trochoidal passes, and for all passes of the first-part pocket (clearing passes).
- New boundary kinds: `circle` (a hole of the operation, or its `center` and `radius`), `sketch` (one region for each closed chain of lines of a sketch entity; overlapping chains are not merged, because the operation cuts each chain on its own), and `open_side` for `obj_floor` (a pocket that runs out through the model's side: that side of the boundary moves out by `open_extend`; moves that have a point beyond the model there are "in the air" and not compared).
- Offset side: `inside` (default), `outside` (contours), `edge` (the path is on the boundary: chamfer, deburr, engrave, trace). Loop direction is judged by default; edge work sets `direction_free`.
- A move that changes Z (a helix or a ramp) is an entry, not a cut: it breaks the chain, as a plunge does.
- Operations with no offset path (drills, a facing pass, a thread helix) are cases with `boundary = "none"` and a reason. The project and the operation are still read: a renamed operation is an error row. They get the status "not an offset", which is not a failure and is counted in the report.
- The run also writes `findings.json` and `findings.md` in the shared form (`findings` crate, rules `OFFSET-CATALOG-DIFFER`, `OFFSET-REFERENCES-DISAGREE`, `OFFSET-TRIAGED`, `OFFSET-FAULT-MISSED`, `OFFSET-CASE-ERROR`). The nightly lane uploads them.

**Why.** The contour with tabs, the adaptive passes and the trochoidal slot are not one closed loop, so the loop comparison does not fit them; each of the three one-sided checks asks the question that matters for that operation (is the cut on the line, is the pass on the ring, does the tool stay out of the wall). Each mode has a test on a small project written in the test, with a correct path that agrees and a path that is off by 0.5 mm that does not (`crates/offset-check/tests/catalog_modes.rs`), so a check that passes everything would fail the tests. The three seeded faults of the first slice still run and are caught.

**Observations for CamCraft's owner.** Not filed on CamCraft (the issue says: only with the owner's OK).
- `2d/adaptive-pocket` `Pocket finish` (`offset_rings`) spaces its rings 0.879 mm apart, which is `optimal_load` (0.1464) times the 6 mm tool, and not the parameter `stepover` (the value is not given: it changed on CamCraft `main` between the commits `57976a0` and `ad95f05`). The case file says `step_param = "optimal_load"`. If `stepover` should rule, the rings are too close.
- The same operation closes the open end of the pocket 4.5 mm beyond the model edge (1.5 mm past the tool radius), read off the outermost ring. That number is in the case file as `open_extend`; the model does not tell it. The moves at that end are in the air and are not compared. `open_extend` and `step_param` are both read off CamCraft's own output, so this case cannot find a wrong ring spacing or a wrong open-end extension; the case file says so.
- `Chamfer` of `2d/edge-work` runs clockwise, `Deburr`, `Engrave` and `Trace` run counterclockwise on the same outline. The cone has no cutting side, so the direction is not judged (`direction_free`); the difference is written here only.
- The `Adaptive rough` passes of the same case were checked to stay inside the offset region (3.5 mm from the wall: tool radius plus the 0.5 mm to leave). Their reach to the three closed walls is measured and reported (0.661 mm on CamCraft `main` at `7352432`; the boundary in the air beyond the open end, and the strip within one tool reach of it, is left out, because the passes stop there), with no limit; the README of the case reports up to 0.71 mm of corner scallop.

**Dropped.**
- *Merging the overlapping chains of a sketch before the offset.* An operation on a sketch cuts each chain; a merge would hide a chain.
- *Reading arcs and circles of a sketch.* No catalog fixture has them. An arc is an error that names the kind, not a guess.
- *A reference for the thread helix and the chamfer cone geometry.* The thread radius depends on the thread form and the cone depth is not an offset; the XY outline of the chamfer is checked.
- *Checking the drill positions against the holes.* It is not an offset. The rows say so.
- *A reach limit for the adaptive pass.* It would need the scallop of the corners, which comes from CamCraft, not from a public source.
- *Moving the sketch fixtures to a second `--catalog` argument.* The case file reaches them with `../../crates/app/tests/fixtures/...` from `examples/catalog`; the lane clones those two files only (sparse).

**Cost to change.** Small. A new comparison is one more arm of `run_catalog` in `catalog.rs` and one name in `CatalogCase::check`. A new boundary is one more arm of `regions`. The case file holds all numbers.
