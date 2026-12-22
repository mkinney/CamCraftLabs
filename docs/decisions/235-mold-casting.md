---
issue: 235
summary: "mold gravity casting: `mold check --process` runs the ten CAST-* part rules of the process row (draft by length of draw, sand draft, cored holes, wall, fillets, feeders on thick sections, notes on shrink, machining stock, coating and the dry preheated mold); `mold make --process gravity-permanent` or `zamak-gravity` cuts basin, tapered sprue, well, square runner 2/3 above the parting plane, ingates at 1:2:5, runner extensions, open risers at 1.2 x the modulus and parting-plane vents, with the choke from Chastain's formula for aluminium and the 1/2 in small-foundry sprue where no pour rate is known; the feed rules and CAST-MELT (crew lift, new `crucibles.json` or a given volume) are checked on the mold; the Zamak pour temperature and preheat are reported as not known (OPEN-ZAMAK-GRAVITY); two lane cases"
---

## CamCraftLabs#235 - mold: gravity casting molds (permanent mold, Zamak from a kiln; sand and plaster as reference)

**Decided.** The CAST-* rules of [rules.json](../../data/mold/rules.json) run as checks, and `mold make --process gravity-permanent|zamak-gravity` writes a permanent mold for gravity pouring as a SolidCraft command script, with the same commands, block, shrink scaling, dowels and split as the injection mold of [234-mold-make.md](234-mold-make.md). Every number is a `limits` value of its rule (source and page in the rule) or a value of materials.json or crucibles.json. The few numbers that no source gives are named below and in the plan's notes.

### 1. The part check for casting

`mold check --process P --material METAL` (and the MCP tool's `process`) runs the rules that the process row of processes.json lists:

- **CAST-DRAFT** (permanent mold, Zamak): the draft by length of draw from the Batesville table (p. 4: 10, 7, 5, 3, 2 deg for 1/8, 1/2, 1, 5, 12 in of draw), at least the 3 deg that ASM 15 calls workable (PDF p. 606). The larger figure is taken for inside and outside faces alike. The offered `solid.draft` steps are written as for injection.
- **CAST-DRAFT-SAND** (sand, reference): 1/8 in per foot (US Navy PDF p. 28).
- **CAST-CORED-HOLE**: holes under 1/4 in are not cored; larger ones need the Batesville core draft (p. 5). Cored holes are left out of CAST-DRAFT.
- **CAST-WALL**: the least wall of the metal for the process from materials.json (aluminium permanent mold 0.180 in, Batesville p. 2, as costly, and 0.093 in, ASM Casting Design and Performance p. 121, as will-fail; sand and plaster from the same table). Bronze and the Zamak alloys by gravity have no figure (OPEN-ZAMAK-GRAVITY), so the finding is a note that says "not known" and gives the thinnest wall.
- **CAST-FILLET** (permanent, Zamak): an inside radius of at least 0.03 in (Batesville p. 3). Sand and plaster keep MOLD-CORNER.
- **CAST-RISER**: each thick section of MOLD-THICK needs a feeder. Where a face looks up the pull with nothing of the part above it, the finding is a note and `mold make` stands an open riser there. Otherwise it is costly: no open riser can stand on that section.
- **CAST-SHRINK, CAST-MACHINING, CAST-COAT, CAST-DRY**: notes with the metal's shrinkage, the machining stock for the part's size (ASM 15 PDF p. 607), the coating, and the dry and preheated mold with the metal's pour temperature.

Test parts with expected findings: six `cast-*` entries in [expected.json](../../data/mold/expected.json) borrow the existing test parts, so that each of the ten CAST-* part rules fires on at least one of them.

### 2. The gravity mold (`mold make`)

The part frame is the injection mold's: pull +Z, the parting plane at the part's foot, the cavity above it. The metal is poured from the top of the block. The part is scaled by the metal's shrinkage (the middle of its range, as for injection). Then:

1. **Choke (CAST-SPRUE).** For aluminium, Chastain's A = W / (d t c sqrt(2 g H)) (p. 88):
   - c = 0.88 for a round tapered sprue, d = 0.079 lb/in3 liquid aluminium, g = 386 in/s2 (p. 89);
   - t = W / pour rate, with the rate from the thinnest section (p. 91): 1.48 sqrt(W) under 1/4 in, 1.25 sqrt(W) from 1/4 to 7/16 in, 0.698 sqrt(W) above;
   - W is the scaled casting's weight. H is the head from the surface of the full basin down to the choke.

   The middle rate is printed ".125" on p. 91. Graph 2 (p. 94) reads about 12.5 lb/s at 100 lb, which is 1.25 sqrt(W), so 1.25 is taken. The worked example of p. 89 (35 lb at 4 lb/s through 7 in: 0.783 in2) is a test.

   For a metal with no pour rate in the sources (bronze, the Zamak alloys), the choke is the 1/2 in sprue at the low end of Chastain's "between 1/2-inch and 3/4-inch" for small-foundry castings (p. 88), and the note says the pour rate is not known. This answers the old open point OPEN-SPRUE-SIZE, which is removed.
2. **Sprue (CAST-SPRUE).** Tapered narrow end down (Chastain p. 80), from the choke up into the basin, growing 0.008 per unit of length (DOE p. 5). The taper is taken on the radius, so that it holds whether the source means the radius or the diameter.
3. **Basin (CAST-BASIN).** 2.5 in deep (Chastain p. 79), at the top of the block, with the sprue at its +X side. Chastain asks for a basin only over 90 in3, so the check fires only there; `mold make` cuts one for every mold.
4. **Well (CAST-WELL).** Under the sprue: 5 x the choke in area and 2 x the runner depth (Chastain pp. 81, 92).
5. **Runner and ingates (CAST-GATING).** The ratio is 1 : 2 : 5 for an aluminium permanent mold (DOE p. 13):
   - The runner is square, with 2 x the choke in area. Two thirds of it is above the parting plane, one third below (Chastain p. 84). It runs from the well to a cross runner one runner depth off the part's -X side.
   - The ingates leave the top of the runner at the parting plane and enter the part's -X side, together 5 x the choke. There are two at the quarter points of the part's width when each fits in a third of it. Otherwise there is one in the middle, up to 0.9 of the width.
   - Each ingate is no thicker than the part's -X side under all its width (the height of the part straight up from the side's foot), and ends 0.5 mm into that side. So it enters the side and is not cut over the part's top. A side lower than 0.5 mm stops `mold make` with an error.
   - A side too small for 5 x the choke gives a CAST-GATING finding on the mold itself.
6. **Runner extensions (CAST-RUNNER-END).** 2 in past the outer ingates at both ends of the cross runner ("a few inches", Chastain p. 82), each vented.
7. **Risers (CAST-RISER).** An open cylinder from each thick-section feeder point up through the top of the block, with 1.2 x the modulus of the section it feeds (Campbell pp. 663-664). The modulus of an open riser of diameter D and height h is D h / (4 h + D), so D = 4 m h / (h - m). The section's modulus is the larger of the casting's (volume over surface area) and half the section, the modulus of a plate of that thickness.
8. **Vents (CAST-VENT).** On the parting plane: one from the cavity's +X side to the block's edge, and one from each runner end (Chastain p. 82). CAST-VENT says no vent size was found.
9. **Dowels and block.** As for injection: MOLD-ALIGN dowels, and steel of MOLD-BLOCK round every cut. There are no ejector pins; the casting is taken out by hand.

### 3. The melt (CAST-MELT)

The pour is the scaled casting plus sprue, well, runners, extensions, ingates, risers and the full basin. The basin is counted: the open risers stand up to the block's top and are joined to the basin through the sprue and the casting, so the metal stands at one level in all of them, and a full riser means a full basin.

- **Lift.** Over 100 lb, the most two people can safely lift (Thomas p. 100), the pour fails.
- **Crucible.** With `--crucible ID`, the pour is checked against a row of the new [crucibles.json](../../data/mold/crucibles.json). Its one row is the No. 20 crucible: one pour of 60 lb of bronze or 20 lb of aluminium (Ammen p. 173). With `--crucible-cm3 N`, it is checked against the crucible's own volume.
  - Aluminium and bronze use the crucible's own figure for that metal.
  - Any other metal uses the smaller volume of those figures, each divided by its metal's density (our arithmetic).
- **No crucible.** The note gives the pour in cm3, lb and kg.

crucibles.json is a separate table because machines.json must hold exactly the rows of section 4 of [226-mold-research.md](226-mold-research.md).

### 4. The Zamak gaps of section 10

No source here gives a gravity pour temperature or a mold preheat for Zamak 2, 3 or 5 or ZA-8 (section 10, point 6). We checked:
- the Nyrstar data sheet (PDF p. 1): density, solidification range and shrinkage only;
- the zinc pages of ASM Handbook vol. 15 (PDF pp. 1749-1753): die casting, no gravity pour or preheat.

So the check and `mold make` report them as **not known (OPEN-ZAMAK-GRAVITY)** in the CAST-DRY note, with the alloy's solidification range. The issue allows that. The Zamak pour rate and least wall are reported as not known in the same way. A plaster mold's pour temperature is reported as not known too: the permanent-mold and sand figures are not taken for it.

### 5. Our own choices, where no source gives a number

Each is named in the code and in the plan's notes:
- the basin's plan size, the larger of its depth and 4 x the sprue's top radius;
- each ingate as long as the runner is deep, and the one- or two-ingate layout;
- vents 0.1 mm deep and as wide as the MOLD-VENT width;
- the half-section reading of a thick section's modulus;
- the crucible's capacity by volume for a metal it has no figure for.

**Why.** The issue's done-means list asks for exactly these pieces: the rules as checks, the feed sized by the rules and the metal's shrinkage, the melt against the crucible, test parts with expected findings, and the Zamak gaps filled from a source or reported as not known. The feed sizes follow the one source that gives a formula with a worked example (Chastain). The ratios follow the one source for aluminium permanent molds (DOE). A value no source gives is reported as not known, never guessed: the house rule for safety numbers.

**Dropped.**
- **Sand and plaster molds from `mold make`.** They are reference rows: their molds are rammed or poured round a pattern, not cut. `mold make` refuses them by name; `mold check` runs their rules.
- **Ejector pins in the gravity mold.** No source here sizes them for a hand-poured permanent mold.
- **A pour rate for zinc or bronze from Chastain's bronze formula on p. 92.** It reads ambiguously in the copy, so it is not used.
- **Campbell's critical ingate velocity.** Its page was not opened (section 10, point 6).

**Cost to change.**
- A source for the Zamak pour temperature, preheat, pour rate or least wall goes into materials.json in place of the open value. The notes and the choke then use it with no code change.
- A pour rate for another metal needs one branch in `cast_feed::choke`.
- Another crucible is one row in crucibles.json.
- A change to the layout changes the stored lane output, which the lane makes again.

### 6. Stored output and the lane

[tools/mold-make/make.sh](../../tools/mold-make/make.sh) makes two more cases, `thick-permanent` (the `thick` part in A356 by `gravity-permanent`, with a riser on its thick section) and `thick-zamak` (the same part in Zamak 3 by `zamak-gravity`). The mold make lane runs them under SolidCraft 0.58.0. Its output is stored in `data/mold/make/`, and the void test checks that the halves leave exactly the scaled part and the feed system as void.
