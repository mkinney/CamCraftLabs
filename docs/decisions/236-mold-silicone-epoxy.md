---
issue: 236
summary: "`mold make --process resin-silicone|pewter-silicone` writes a silicone block with the RESIN-BOX 1/2 in wall round the part scaled by the material's plus the silicone's shrinkage, split at the parting plane, three half-sphere keys joined to the lower half and cut from the upper, a pour spout down to a gate on the parting plane and vents at the high points (spout, gate, vent and key sizes are our own, named); a metal goes into silicone only below the silicone's rating, so Zamak is refused until a silicone rated above its melting range is cited; `--process epoxy-tooling` writes the injection mold of CamCraftLabs#234 scaled by the plastic's plus the epoxy's cure shrinkage, with EPOXY-LIMITS findings for the service temperature against the mold and melt temperatures, the metal frame (not sized: no source) and the shot life (OPEN-EPOXY-LIFE)"
---

## CamCraftLabs#236 - mold: silicone and epoxy molds (resin casting, epoxy tooling)

**Decided.**

1. **`mold make --process resin-silicone`** (and `pewter-silicone`, the same mold for a low-melting metal) writes a silicone mold as a SolidCraft command script. It uses only commands of section 6.1 of [226-mold-research.md](226-mold-research.md): `solid.scale`, `solid.box`, `solid.combine`, `solid.cylinder`, `solid.sphere` and `solid.split_body`.
   - **Shrinkage (MOLD-SHRINK, CAST-SHRINK).** The part is scaled by the material's shrinkage plus the silicone's, each the middle of its range in materials.json. For example, Smooth-Cast 300 is 0.0065-0.01 in/in (0.825 %) and Mold Star is under 0.001 in/in (taken as 0.1 %), so the scale is 0.925 %. The silicone shrinks as it cures on the master, so the master must be larger by its shrinkage too. `--shrink` sets the whole value. The master is the part scaled this way (`--part-out`).
   - **Silicone block (RESIN-BOX).** 1/2 in (12.7 mm) of silicone round the scaled part on every side, above and below. The source is the Mold Star and Mold Max bulletins, PDF p. 2, now a `limits.wall_in` of RESIN-BOX in rules.json.
   - **Split.** At the parting plane. The default plane is the part's lowest point, as `mold check` puts it; `--parting` moves it.
   - **Pour spout and gate.** "Pour spout at the low point of the fill" (RESIN-BOX). A vertical spout in the middle of the -X wall runs from the top of the block down to the parting plane. A gate on the parting plane runs from the spout into the cavity at the part's -X edge, so with the default plane the fill starts at the cavity's lowest level. With `--parting` above the bottom the gate is at that height, and the RESIN-BOX note says how far above the cavity's lowest point it is.
   - **Vents.** "Vents at the high points" (RESIN-BOX). One vent rises to the top from each flat face that faces up and has nothing of the part above it. These are the same faces the injection mold puts its ejector pins on (CamCraftLabs#234). Every other high point above the parting plane also gets one vent at its top (`silicone_vents.rs`). A high point is a part of the surface mesh that no neighbouring point rises above, for example the crown of a dome, the tip of a peak, or a pad too small for a pin. A high point that has part above it gets no vent; a note names it, because air can be trapped there. When the whole part lies at or below the plane, one vent rises from its highest point.
   - **Keys.** "Keys on the parting face" (RESIN-BOX). Three half spheres sit in the middle of the wall at three corners of the block, so the halves close one way only (MOLD-ALIGN, Bryce vol. III p. 138). Each is joined to the lower half and cut from the upper half after the split.
     - SolidCraft 0.58.0 keeps the body's name for the piece on the side the plane's normal points to, and calls the other piece `<name> (1)`. So the upper half is `Mold` and the lower half is `Mold (1)`.
     - A test reads this from the stored injection halves (`solidcraft_names_the_lower_piece_of_a_split_with_the_suffix`).
     - The lane checks from the stored silicone halves that the lower half reaches the key radius above the plane.
2. **A metal goes into silicone only below the silicone's rating** (`data::silicone_for_metal`). If the metal's melting range reaches the rating of every silicone in materials.json that has a rating from a source, it is refused. The message names the highest rating and says that a silicone rated above the melting range must be cited first.
   - **Zamak.** Zamak 3 melts up to 387 C (Nyrstar data sheet PDF p. 1). The highest cited rating is Mold Max 60's 560 F (about 293 C, Smooth-On product page). So every Zamak and ZA alloy is refused, with OPEN-ZAMAK-GRAVITY, for `pewter-silicone` and `resin-silicone`.
   - **Other metals.** The pour check of CamCraftLabs#231 (`pour_check`) runs next on the process's silicones. The pour must come from a source and stay below the rating, and so must the top of the melting range. No margin is added (OPEN-PEWTER-MARGIN): the low-melting pewter passes 3.3 C under the rating. The pewter alloys, which melt up to 560 F (McCreight p. 89), are refused.
   - A test adds a cited silicone rated 450 C and a cited Zamak pour to copies of the tables: the same make then goes through. The refusal is the data, not a rule in the code.
3. **`mold make --process epoxy-tooling`** writes the two-plate injection mold of CamCraftLabs#234 for the chosen machine, cast in an epoxy: `--mold-material sika-ec415|sika-ec433|sika-ec439|epoxacast655`, by default the first of the process row (EC-415).
   - **Combined shrinkage.** The cavity is scaled by the plastic's shrinkage plus the epoxy's cure shrinkage, because the epoxy is cast on a master and shrinks as it cures. MOLD-SHRINK says "an epoxy tool adds its own cure shrink" (Bryce vol. II p. 27; research file section 3). The cure shrinkage is the sheet's `shrink`, or `shrink_filled` where the sheet gives only that (EC-439). For example, PP 1.75 % plus EC-415 0.75 % gives 2.5 %. A MOLD-SHRINK note gives both parts with their sources.
   - **Service temperature against the mold temperature (EPOXY-LIMITS).** The epoxy's rating is compared with the plastic's mold temperature range (Rees and Catoen pp. 217, 219):
     - at or below the low end: will fail;
     - inside the range: costly ("run the mold below it");
     - above the range: no finding.
   - **Service temperature against the melt.** If the top of the melt is above the rating, the finding is costly and unsure. The sources say only that the melt should not be much above the rating. No data sheet says how far, or for how many shots (OPEN-EPOXY-LIFE).
   - **Metal frame.** Always a costly finding with the size of the epoxy block. No source gives the frame's wall, so the tool does not size it, and MOLD-SIZE checked the block alone.
   - **Shot life.** A note: no pressure limit or shot life for cast epoxy in any data sheet (OPEN-EPOXY-LIFE, open for the owner). The makers' figure is given: Mini-Jector epoxy cavities, 1,000 parts or less, p. 39.
   - The fit of CamCraftLabs#233 runs as for injection.

**Our own choices, where no source gives a number.** Each is named in `silicone.rs` and printed as a note with each silicone mold:
- the pour spout 6 mm, the gate 3 mm, the vents 2 mm;
- the key radius, a quarter of the wall, so that a quarter of the wall is left on each side of the key;
- three keys at three corners;
- the gate reaching 0.5 mm into the cavity, as the gate of CamCraftLabs#234;
- a vent at a peak, a dome or a small pad starting 0.5 mm below its high point, so that it meets the cavity in more than one point (a vent on a flat face opens onto the face).

**Stored output and the lane.** Two new cases are made by [tools/mold-make/make.sh](../../tools/mold-make/make.sh) under SolidCraft 0.58.0 in the mold make lane, and stored in `data/mold/make/`:
- `epoxy-clean`: the clean plate in PP on the Morgan G-100T, in EC-415;
- `resin-boss`: the boss plate in Smooth-Cast 300 in Mold Star.

`cargo test` checks them as it checks the injection cases:
- the stored scripts equal what `mold make` writes now;
- SolidCraft's scaled part has the part's volume x factor^3;
- no face crosses the parting plane;
- the void test: the halves leave exactly the scaled part and the cuts as void. The keys are not cuts: a key joined to one half fills its seat in the other.
- For the silicone case, the key test above.

**Why.** The issue's done-means:
- `--process resin-silicone` writes a mold box with 12.7 mm walls, split at the parting plane, with keys, a pour spout and vents;
- `--process epoxy-tooling` writes the injection mold of the two-plate sub-issue, with the epoxy's limits as findings (service temperature against the material's melt and mold temperature, combined shrink, metal frame);
- Zamak into silicone is refused until a silicone rated above its melting point is cited.

**Dropped.**
- A part check for the silicone processes. The injection checks read a plastic's wall and stripping limits, and materials.json gives none for a casting resin. The research file says draft is optional in silicone, because the mold flexes.
- A frame as a body in the epoxy script: no source gives its size.
- A default silicone by rating: the first of the process row is used, as for the epoxy.
- `--add-draft` and `--machine` for a silicone mold: they are refused, by name.

**Cost to change.** The wall is a rule limit. The silicones, resins and epoxies are rows of materials.json. A silicone rated above Zamak's melting range, once cited, lifts the refusal with no code change. The own sizes are constants in `silicone.rs`, and changing them changes the stored case, which make.sh and the lane remake.
