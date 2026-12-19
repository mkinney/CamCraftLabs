---
issue: 608
summary: "`mold make --gate pin` (and the panel's gate field) makes a three-plate mold for 1, 2 or 4 cavities: runner between a sprue plate and a floating plate, a pin gate by MOLD-GATE-PIN where the flow path is shortest, split at the runner plane and then the parting plane; the parting plane opens first; the clamp is checked against the larger of the cavity and runner areas; drop taper, its steel and the stroke clearance are our own picks (OPEN-PIN-DROP); no latch, stop bolts or puller pins are drawn"
---

## CamCraftLabs#608 - mold make: three-plate mold and pin gate

**Decided.** `mold make --gate pin` (and the Moldability panel's gate field) no longer refuses. It
plans a three-plate injection or epoxy-tooling mold with one, two or four cavities.

- **Plates.** From the nozzle up: the sprue plate, the floating plate and the moving half. The
  runner lies on the plane between the first two. The floating plate has 1.5 x the part depth under
  the cavity (MOLD-BLOCK), and at least 10 mm of steel over the sprue's cold-slug well.
- **Gate** (MOLD-GATE-PIN; Gastrow, Injection Molds, 4th ed., pp. 2-6, as the research on
  CamCraftLabs#577 read it): orifice 0.5 x the wall within 0.8-2.0 mm, land 0.5 mm, the long end
  of Gastrow's 0.2-0.5 mm. The pages were not read again for this issue.
- **Place.** A flat face that faces the floating plate, at or below the parting plane: the shortest
  longest flow path, not on a cosmetic face, and not into a section under 0.95 x the wall if
  another place is free. `--gate-at X,Y` names the point; a side is refused. A place is refused
  with its reason when the orifice has no room, the part is under 0.55 mm thick, or the drop comes
  within 2 mm of the cavity beside it (tested on rings of 16 points every 0.5 mm of the drop's
  height; a feature smaller than that spacing can be missed).
- **Runner.** One straight full-round runner from the sprue to each drop, all of one length, so the
  mold is naturally balanced with no turn. Campo's size (wall + 1.0 mm, at least 2.0 mm), and at
  least as wide as the drop's foot. It runs one diameter past the drop as a cold-slug well. One
  cavity also has a runner: a sprue straight over the drop would send its cold slug into the gate.
- **Opening order.** The parting plane first, with the other two plates held together. The runner
  cannot follow the part, because the drop widens away from it, so the gate breaks. Then the runner
  plane opens and the runner is taken out by hand.
- **Strokes.** Each is the height of what must come out (the part; the runner from the sprue's
  entry to the tip of the drop) plus 10 mm.
- **Clamp.** MOLD-CLAMP takes the larger of the cavities' area and the runner's area, not the sum.
  The melt pushes on two planes of one stack, and the clamp force passes through both.
- **Script.** The block is split at the runner plane, then at the parting plane. SolidCraft keeps a
  split body's name on its upper piece (the stored output shows it), so the second split can name
  `Mold` and no generated name is used.
- **Schema.** The plan gains `three_plate` (runner plane, plate thicknesses, gate place, gates and
  strokes), left out for a two-plate mold, and `gate_sizes` gains the type `pin`. `gate_place` stays
  the edge gate's and is left out for a pin gate. Every two-plate plan and script is unchanged.

**Our own picks.** The drop's taper (the sprue's, 2.4 deg included), the 2 mm of steel beside it and
the 10 mm of clearance have no page: the open question OPEN-PIN-DROP says so, and the plan's notes
name it.

**Why.** The refusal of CamCraftLabs#577 stood only until a three-plate layout existed. Opening the
parting plane first needs no puller pins, which suits the small presses of machines.json, where the
mold is opened by hand.

**Dropped.** Puller pins, stop bolts and a latch: no page read gives their sizes, so the notes say
that they are not drawn. A stripper plate for the runner (a fourth plate). The H runner of
CamCraftLabs#579: on its own plane the runner can pass under the cavities, so a straight one is
shorter. A one-half runner section with a pin gate: refused, as for the fan, tab and tunnel gates.

**Cost to change.** Local: `crates/mold/src/make_pin.rs`, `make_three_parts.rs` and
`make_three_plate.rs`, and the limits of MOLD-GATE-PIN. A book page for the drop or the strokes
closes OPEN-PIN-DROP.
