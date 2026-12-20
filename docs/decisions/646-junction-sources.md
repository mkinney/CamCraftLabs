---
issue: 646
summary: "CAST-JUNCTION's two cited pages were read against the rule text (US Navy Foundry Manual 1958, NAVSHIPS 250-0334, PDF p. 19 'Wall Junctions'; Campbell, Castings Practice 2004, printed pp. 132-133 under Rule 6), so source_checked is true and OPEN-JUNCTION-PAGES is removed; the staggered-R2 example of the issue still needs the owner, and the manual's own staggering sentence does not settle it"
---

## CamCraftLabs#646 - The two cited pages of CAST-JUNCTION, read

**Decided.** `CAST-JUNCTION` in `data/mold/rules/CAST-JUNCTION.json` is now `source_checked:
true`, and the open question `OPEN-JUNCTION-PAGES` is removed from the data, so its findings no
longer say "page not yet checked". The pages are the ones the issue gives: the US Navy, Foundry
Manual (1958), NAVSHIPS 250-0334, PDF p. 19, and Campbell, Castings Practice: The 10 Rules of
Castings (Elsevier, 2004), printed pp. 132-133.

**Why.** Both pages were read against the rule text, in the owner's own library copies. Each claim
of the issue and of the rule holds on the page:

- Navy manual, PDF p. 19, "WALL JUNCTIONS": L and T junctions are heavier than the sections they
  join and cool more slowly; the method of inscribed circles (figure 23) predicts the hot spots;
  the circle at a T junction is larger than at an L; an X section tends more still toward hot
  spots, and the ways out it gives are a cored hole in the junction (figure 25b) or staggering the
  sections into T junctions, which "can be more easily controlled with chills" (figure 25c); the
  treatments of a T are a cored hole, section thickness or chills (figure 26); radii should keep
  the junction the thickness of the adjoining walls, and a junction can be made thinner than them.
- Campbell, printed p. 132 (Rule 6, "Avoid shrinkage damage"): placing a feeder on a casting
  creates a junction, and an inappropriate one makes a hot spot that can carry a shrinkage cavity
  into the casting; feeders and ingates should not be planted so as to create a T or L junction
  (L the lesser), but added as extensions of a section, moving the junction off the casting.
- Campbell, printed p. 133: the Heuvers circles, circles inscribed inside the casting sections,
  size the check: if the circle diameters increase progressively towards the feeder, the feed
  path is met (figure 6.7).

The manual gives no ratio between the junction circle and the wall circle, and neither page gives
the 1.2; the rule already says that 1.2 is our own choice, so the text stands as it is. The rule's
page cites ("PDF p. 19" for the Navy copy, "132-133" for Campbell) match what was read; the Navy
copy in the library is the one whose PDF page 19 carries the "Wall Junctions" section. The source
registry entry `navy.json` keeps its cite, as the other rules of that copy cite it.

**Dropped.** Adding the numbers that CamCraftLabs#647 lists as leads for this issue (Campbell
pp. 50-51 and 132 on a gate or leg at a T, Campbell p. 133 on the ten per cent freezing order,
the staggering and coring pages of Navy Molder 1&C and ASM-CDP): those pages belong to a third
helper pass that #647 says was not re-read, and #647 asks for them to be read before use. That is
work of its own, not part of closing this issue's open question. Also dropped: re-citing the Navy
manual with its NAVSHIPS number, which would change the finding text of every rule that cites the
copy.

**What the reading adds to the open owner question.** The issue asks for no finding on staggered
ribs with R 2 on a 4 mm wall; the inscribed-circle method cannot pass that example (PR #683). The
page does not settle it either way: the manual presents staggering as making the T junctions
easier to control with chills, not as removing the hot spot, which is what the rule does. The
owner still decides whether the example or the method stands.

**Cost to change.** Turning the flag back on needs the `open` list and an open question of
`needs: "source"` again, as `crates/mold/tests/sources.rs` requires. A later rule that cites the
same pages can cite them as checked, with the pages above.
