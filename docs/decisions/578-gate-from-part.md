---
issue: 578
summary: "`mold make` chooses the edge gate from the part and replaces item 6 of 234 (one cavity): ranked by no cosmetic face, within the material's flow ratio, the thickest wall (within 5 %), an end of the long axis (more than 5 % longer), the shortest flow path; CLI `--gate -x|+x|-y|+y|X,Y` (point within 1 mm of a side's outermost edge) and `--cosmetic F1,F2`, refused with several cavities; plan `gate_place`, plugin reply `mold.gate`, MOLD-GATE notes with a weld-line estimate behind holes; the margins, tolerance, grid and order are our own"
---

## CamCraftLabs#578 - mold make: the gate goes where the part says

**Decided (by the change's author, in PR #603; not an owner decision).** This replaces item 6 of
[234-mold-make.md](234-mold-make.md) ("one edge gate at the part's -X extreme, vents at the +X
extreme") for a mold of one cavity. File 234 stays as it is.

- **Where.** `mold make` measures candidate gates on the four outermost sides of the part at the
  parting plane (the middle of each side's outermost edge, and points a sixth of that edge apart on
  a side longer than 6 mm) and takes the best one. The ranking, in this order:
  1. no gate on a face named by `--cosmetic`;
  2. within the material's flow ratio (`materials.json`, the value MOLD-FLOW uses);
  3. the thickest wall (within 5 % of the thickest candidate): gate into the thick section and fill
     thick to thin (Menges 5.7.1; Jones pp. 355-364);
  4. an end of the long axis, when one side is more than 5 % longer (Rees and Catoen pp. 46-47;
     Jones);
  5. the shortest longest flow path, in 0.1 mm steps (Dangel pp. 92-100); then -X, +X, -Y, +Y.
- **Inputs.** `--gate-at -x|+x|-y|+y|X,Y` (a side, or a point within 1 mm of a side's outermost
  edge) and `--cosmetic F1,F2` (face ids as `mold check` numbers them). `--gate` stays the gate
  type of CamCraftLabs#577, so that the two compose. Both are CLI inputs. The panel's
  **Make mold** keeps the automatic choice and has no field for them. Both are refused for a mold
  of more than one cavity, which keeps the gates of CamCraftLabs#579 (each on its side that faces
  the sprue), and for a silicone or gravity mold.
- **Outputs.** The plan has `gate_place` (the chosen place, why, the next two candidates with their
  numbers, the weld-line risks); the plugin reply has `mold.gate_place` (`mold.gate` is the type of CamCraftLabs#577); each choice and each weld-line
  risk is a MOLD-GATE note among the findings.
- **Layout.** The sprue, runner, well, vents and dowels are drawn the same way for every side,
  turned in 90 degree steps; the cavity vent goes on the side across from the gate. A gate on
  -X gives the layout of CamCraftLabs#234, so the stored scripts do not change.
- **Weld line.** A grid point inside the part's section at mid-wall with no part material, but
  with part material on all four axis rays, is a hole. The fronts meet behind it, on the far side
  from the gate, out to the part's edge. This is an estimate from straight flow paths, not a fill
  simulation.

**Our own picks (no book number).**
- The 5 % margins of rules 3 and 4, and the 0.1 mm steps of rule 5.
- The 1 mm tolerance of a `--gate-at` point.
- The candidate points a sixth of the edge apart.
- The section grid of the hole test: a fortieth of the part's smaller size, 0.25 to 2 mm.
- The weld-line estimate (hole test and run to the far edge).
- The order of the ranking: a book names each factor, none gives their order.

**Merge with #577 (author's pick, not an owner decision).** `--gate` keeps its merged meaning
(the type: edge, fan, tab, tunnel, pin). The place is `--gate-at`. The type's cuts are laid in the
turned frame, so a fan, tab or tunnel gate goes on the chosen side. The place is chosen by the edge
gate's depth; a fan, tab or tunnel gate that cannot stand there is refused as in #577.

**Dropped.** A fill simulation for the weld line and the flow path. A gate on a side that is not
one of the four outermost sides (a set-back thick section gets the nearest side). Gate and cosmetic
fields in the panel. A chosen gate for several cavities.

**Cost to change.** Local: `crates/mold/src/gate_place.rs` (ranking and candidates),
`gate_weld.rs` (weld line), `gate_side.rs` (the turned frame), `make.rs` (layout). A gate on
another side was listed as a layout change under "Cost to change" of 234: this is that change.

Sources: Menges, Michaeli and Mohren, How to Make Injection Molds, 3rd ed., Hanser 2001, 5.7.1;
Jones, The Mould Design Guide, Smithers Rapra 2008, pp. 355-364; Rees and Catoen, Selecting
Thermoplastics for Engineering Applications, pp. 46-47; Dangel, Injection Molds for Beginners,
2nd ed., Hanser 2020, pp. 92-100. All in our own words, from the research notes on
CamCraftLabs#578.
