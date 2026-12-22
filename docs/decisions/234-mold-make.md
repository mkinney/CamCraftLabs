---
issue: 234
summary: "`mold make`: a SolidCraft 0.58 command script (only section 6.1 commands of the research file) for the chosen machine: part scaled by the middle of the material's shrinkage about the parting plane (optional `solid.draft` first), block cut by the part and by sprue with nozzle seat, full-round runner, cold-slug well, edge gate, vents, ejector pins and two offset dowels, then split at the parting plane; sizes from `rules.json` and `machines.json` with book pages; an opt-in lane runs the scripts under SolidCraft 0.58.0 and its STEP output is stored in `data/mold/make/`, where a test checks that the halves leave exactly the scaled part and the feed as void"
---

## CamCraftLabs#234 - mold: make a two-plate injection mold with a flat parting plane

**Decided.** `mold make <part> --machine <id> --out mold.json` writes the mold as a SolidCraft command script (`{"note", "commands"}`, as `tools/solidcraft-parts/*.json`). The script runs on the part: `solidcraft-cli run mold.json --in part.step --out halves.step`. It holds only the commands of section 6.1 of [226-mold-research.md](226-mold-research.md): `solid.draft` (the optional draft step), `solid.scale`, `solid.box`, `solid.combine`, `solid.cylinder`, `solid.sphere`, `solid.extrude` (a tapered extrude from a cylinder's face) and `solid.split_body`. A test reads section 6.1 and fails on any other command, sketches included. The steps:

1. The part check of CamCraftLabs#232 runs first. With `--add-draft` its offered `solid.draft` steps come first in the script. The shot, clamp, flow and size check of CamCraftLabs#233 runs on the finished block and feed system. Their findings are printed with the plan.
2. **Shrinkage (MOLD-SHRINK, Bryce vol. II p. 27).** The part is scaled by 1 + s about the middle of its footprint on the parting plane, so it stays on the plane. s is the middle of the material's range in materials.json (PP 1.0-2.5 % gives 1.75 %); `--shrink PCT` sets it.
3. **Block (MOLD-BLOCK).** Steel round the cavity, on the sides and behind both halves: 1.5 x the cavity depth (Bryce vol. III pp. 51, 54), at least the machine's `metal_round_cavity` (Morgan G-100T 1 in, mHUB PDF p. 3). Behind the fixed half there is at least the seat depth plus 10 mm. At least 10 mm of steel separates the cavity from the sprue and the end of the feed from the block's edge (Jones p. 80, about 10 mm from the cavity insert to the sprue bush). The block is checked against the machine by MOLD-SIZE.
4. **Sprue and nozzle seat (MOLD-SPRUE and machines.json).**
   - Entry: the machine's own sprue size (Morgan 7/32 in, Tormach 0.200 in, PIM-Shooter 1/4 in). Otherwise the orifice + 1.5 mm (Menges).
   - Taper: 2.4 deg included (US bushings 1/2 in per foot), 1.2 deg a side.
   - Seat, by machine:
     - Morgan G-100T: a ball seat of the 1/2 in nozzle radius + 1 mm (Menges), 3/32 in deep, the shallow end of the manual's 3/32-1/8 in (Morgan p. 31), so that it can be cut deeper.
     - Tormach: a 90 deg countersink 0.300 in deep, the shallow end of 0.300-0.400 in (Tormach p. 23).
     - PIM-Shooter 150A: no seat, because the nozzle enters the sprue hole (PIM p. 6).
   - Three new machine values, `seat_depth`, `seat_angle` and `seat_none`, restate the numbers of the same row's `sprue_seat` and `sprue` text, with the same source and page.
   - Other machines are refused by name until machines.json gives their seat.
   - A note says when the sprue foot is smaller than the wall + 1 mm.
5. **Runner and cold-slug well.** A full-round runner on the parting plane from the sprue to the gate, cut half into each half. Its diameter is from Bryce vol. III Table V-1 p. 97 for the next run length at or above it (PP under 3 in: 0.062 in). It is straight, so the 20 % per right-angle turn is applied zero times. The runner runs past the sprue by one runner diameter as the cold-slug well (Jones p. 349). An ejector pin as large as the runner sits over the well.
6. **Gate (MOLD-GATE).** One edge gate at the part's -X extreme at the parting plane. Where several points share that extreme, it goes at the middle of them if that middle is on the part. Sizes:
   - Depth: 0.4 x the nominal wall for an easy-flowing plastic (flow-length ratio of 200 or more in materials.json), 0.9 x for a stiff one (Bryce vol. III pp. 107-108: 40-90 %, the thin end for easy flow).
   - Width: the runner diameter, kept within 2-10 x the depth.
   - Land: 1.0 mm, inside Bryce's 0.5-1.5 mm for an edge gate (p. 108).
7. **Vents (MOLD-VENT).**
   - Where: one at the part's +X extreme at the parting plane, as the far end from the gate, and one at the runner end.
   - Depth: the material's cavity and runner vent depths (Bryce vol. III p. 117).
   - Land 0.040 in and relief 0.022 in deep (Campo pp. 676-678). Width 0.125 in, Bryce's minimum and inside Campo's 0.093-0.187 in. The relief runs out through the block's side.
8. **Ejector pins (MOLD-EJECT).** One pin per flat face of the part that faces the moving half and has nothing of the part above it. The pin goes at the point of the face farthest from its edges, as large as the face allows less 0.5 mm (pins as large as possible, Bryce vol. III pp. 30, 83), and within the 1.5-25 mm of straight ejector pins (Menges p. 426). The hole runs through the moving half.
9. **Dowels (MOLD-ALIGN).** Two dowel holes through both halves at opposite corners: the machine's dowel (Tormach 0.250 in), otherwise the same 0.250 in for a small hand mold. Each sits one diameter from the edges ("as close to the mold edge as possible", Bryce vol. III p. 138). The second is moved one diameter along X so the halves close one way only (Bryce p. 138, Menges p. 476). `mold make` refuses a layout where a dowel meets the cavity or the feed.
10. **Halves.** `solid.split_body` at the parting plane splits the block into the fixed half (below, with the sprue and seat) and the moving half (above, with the cavity, gate, vents and ejector holes).

**Our own choices, where no source gives a number.** Each is named in the code where it is made:
- the dowel's distance from the edges (one diameter) and the side wall of at least three dowel diameters;
- the 0.5 mm of steel between an ejector pin and its face's edge;
- the gate reaching 0.5 mm into the cavity so that it meets it;
- the middle of the shrinkage range;
- the shallow ends of the seat depths.

**Stored output and the lane.**
- [tools/mold-make/make.sh](../../tools/mold-make/make.sh) makes three cases: the `clean` plate in PP on the Morgan G-100T (ball seat), the `draft` box in ABS on the Tormach with the draft step (countersink), and the `boss` plate in PS on the PIM-Shooter (no seat). For each it runs `mold make`, then SolidCraft 0.58.0 on the part's STEP, then the STEP reader. The output is stored in `data/mold/make/`.
- The workflow `mold make lane` installs SolidCraft 0.58.0 by its digest ([install-solidcraft.sh](../../tools/mold-make/install-solidcraft.sh)), makes the cases fresh, compares them with the stored output and keeps them as an artifact. It runs by hand and on pull requests that touch the mold tool.
- `cargo test` checks the stored output without SolidCraft:
  - the stored scripts must equal what `mold make` writes now;
  - SolidCraft's scaled part must have the part's volume x (1 + s)^3;
  - no face of the halves crosses the parting plane;
  - **the void test**: on a 1.2 mm grid through the block, a point lies in a half exactly when it lies in neither the scaled part nor a cut of the plan. Points within 0.35 mm of a surface are left out.

**Why.** The issue's done-means: two halves with the cavity scaled by the material's shrinkage, an optional draft step, the sprue and seat for the chosen machine, runner, gate, cold-slug well, vents, dowels, ejector holes and a block sized to the machine; SolidCraft 0.58 in an opt-in lane with its STEP stored for CI; a test that the halves leave exactly the scaled part as void; only section 6 commands. Every number comes from the rule table, the material table or the machine table with its source and page. The few layout choices that no source gives are listed above.

**Dropped.**
- Sketch commands for the sprue profile, the runner path and the gate: section 6.1 lists no sketch command. A tapered extrude from the face of a 1 mm cylinder gives the same tapered sprue and countersink.
- A pull other than +Z: the part must be turned first. `solid.move` is in section 6.1, but turning the part also turns the stored test cases, and no part here needs it.
- Leader pins and bushings as bodies: they are bought parts. The holes are cut.
- Placing ejectors "near corners, under bosses, at rib crossings": one pin per flat face at its deepest point is what the face geometry gives without a model of where the part grips. The note in the findings says to move the gate and vents if the last place to fill is elsewhere.
- A default machine: machines.json has none (the owner's decision, OPEN-DEFAULT-MACHINE in rules.json), so `--machine` is needed.

**Cost to change.** Each number is a `limits` value of rules.json or a value of machines.json or materials.json. A new machine needs its seat values. A new layout (gate at another side, more vents) changes `make.rs` and the stored cases, which make.sh and the lane remake.
