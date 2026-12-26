---
issue: 1406
summary: "casting practice, part A, points 1 to 4: new rule `CAST-CORE-FLOAT` (sand only; lift = core volume x (metal less rammed sand, 105 lb/ft3), costly for a long core with one opening or none, else a note, silent under 10 g); the way of the feed, the dimple behind a lug and the grip of an inside face are sentences in the findings of `CAST-RISER`, `CAST-JUNCTION` and `CAST-DRAFT`, with no new finding and no changed limit; the public pages read for them, and what they do not say"
---

## CamCraftLabs#1406 - What a foundry teaches: floating cores, the way of the feed, lugs, inside faces

**Decided.** Points 1 to 4 of part A.

1. **A new rule, `CAST-CORE-FLOAT`, for `gravity-sand` only.** The lift is the volume of the core inside the metal times the density of the metal less that of the sand. The metal's density is the one that the feed sums already use (the liquid one where a source gives it). The sand is taken as rammed sand, 105 lb/ft3.
   - Costly: a core with no opening, or with one opening when it reaches further in than that opening is wide.
   - Note: a core with two or more openings, and a shallow one with one opening.
   - Silent: a lift under 10 g.
2. **The way of the feed is a sentence in the finding of `CAST-RISER`** for a thick section that no open riser can stand on. It names the narrowest place on the widest way from the best place for a feeder, or says that the way never gets thinner. The finding stays costly in both cases.
3. **The dimple behind a lug is a sentence in the finding of `CAST-JUNCTION`** for a T. It is one founder's practice, and the text says so, with the place in the video.
4. **The grip of an inside face is a sentence in the finding of `CAST-DRAFT`**, when the table asks for 5 deg or less. The limits stay the same for inside and outside faces.

**Why.** The issue asks for few and sure findings. Only the first point is something that no rule reported, so only it is a rule. The other three explain a finding that is already there, so a common part gets no new finding from them.

**Sources, read on 2026-12-26.**
- [Machinery's Handbook, 31st ed., p. 1500](https://online.flippingbook.com/view/954046886/16): the lifting force is the weight of the displaced metal less the weight of the core.
- [Wikipedia, Core (manufacturing)](https://en.wikipedia.org/wiki/Core_(manufacturing)), Chaplets: a core tends to float up; one with a single print needs another support at its free end; the upper supports have to be the stronger ones. It gives no length.
- [Engineering ToolBox, density of materials](https://www.engineeringtoolbox.com/density-materials-d_1652.html): rammed sand 105 lb/ft3. Its sands run from 80 to 130 lb/ft3, so the lift in aluminium can be off by more than half; in bronze it is off by little. No page that gives the density of a bonded core was found, so the texts say "about".
- [Wikipedia, Riser (casting)](https://en.wikipedia.org/wiki/Riser_(casting)), Theory: a casting has to freeze from its ends towards the riser. The page does not say that a thin place on the way cuts the feed off. That is our own conclusion from it: a thinner place freezes earlier.
- [eFunda, Permanent Mold Casting](https://www.efunda.com/processes/metal_processing/permanent_mold.cfm): draft of 1 to 3 deg outside and 2 to 5 deg inside.
- [Video by olfoundryman](https://youtu.be/KUJDB1jnomg?t=437): lugs as thick as the plate left dimples, and bigger feeders hardly helped. No second source was found for the part about the feeders. The video was not played for this change, so its content is not checked here; the link gives the place for a reader.

**Our own choices.** What counts as a core (metal on both sides in two of three directions, and more than half of the space with metal above and below); "long" as deeper than the square root of the opening's area; 10 g; an opening smaller than a tenth of the largest one holds nothing; and that a way counts as narrower only when it is so by more than one voxel. Each is a constant or a limit with this reason beside it.

**Dropped.**
- **A higher draft limit for inside faces.** Of the two sources of `CAST-DRAFT`, one asks for a little more outside and the other for more inside, and the table already takes the larger figure for both. A lower limit for outside faces would have lost findings.
- **The life of an aluminium die.** One person's figure, with no second source.
- **A finding for every core.** A space open to the side, such as between two flanges, is held by the mold itself, and a small cross hole is drilled.

**Left of part A.** Point 5: the relief pocket has no second source and is advice, and the thin sand between two metal faces has no source for a size. Part B is not begun.

**Cost to change.** The density and the 10 g are in `data/mold/rules/CAST-CORE-FLOAT.json`. A source for the density of a bonded core changes one number and the text of `numbers` there. The parts in `crates/mold/tests/cast_practice.rs` hold the behaviour.
