---
issue: 649
summary: "MOLD-WALL-VAR: each plastic has a family; the main walls may vary by 25 % of the nominal wall (amorphous, filled; Bayer p. 20 as the issue read it) or 12.5 % (semicrystalline, our own reading, open question); ribs, bosses, thick sections, pads under 5 % of the wall area and marked flow leaders are left out"
---

## CamCraftLabs#649 - Moldability: wall-thickness variation per resin family (MOLD-WALL-VAR)

**Decided.** Each plastic row of `data/mold/materials.json` gets a `family`: `amorphous` (ps, abs, pc), `semicrystalline` (pp, hdpe, ldpe, pom, pa66, pa6, tpu) or `filled` (pa66-gf, pa6-gf). A plastic without one is refused, and so is a metal with one. The new costly rule `MOLD-WALL-VAR` compares (thickest - thinnest main wall) / nominal wall with the family's limit: 25 % for amorphous and filled, 12.5 % for semicrystalline.

- A main wall is a region of neighbouring samples of like thickness whose skins are within about 14 degrees of parallel, and which holds at least 5 % of the wall samples. Ribs, bosses and sections that `MOLD-THICK` reports are left out, so one fault is not reported by two rules. A gentle taper is one region and its ends count.
- The taper of the required draft does not count. On a wall whose two skins are within about 14 degrees of the pull, the taper that the wall has, up to the draft that `MOLD-DRAFT` asks of its two faces together (texture and the material's own least draft included), is explained: the wall counts with the thickness in its height that is nearest to the other walls. A taper beyond that need, and one across the pull, count as before. Without this, adding the 0.5 and 1 degrees that `MOLD-DRAFT` asks for made a 2 mm box 20 mm deep fail this rule, and the plugin's draft fix (`fix-draft`) refused its own change.
- `--flow-leader` (MCP `flow_leaders`, and a field of the plugin's dialog) marks faces of an intended flow leader. They are left out. A marked leader more than 25 % thicker than the wall is a note. A marked face that measures no wall is refused, because the mark would do nothing.
- The finding names a gate, set or suggested, that sits in the thinner wall.

**Why.** `MOLD-WALL-UNIFORM` limits how fast a wall changes and `MOLD-THICK` limits one lump; a PP box with 2.0 mm sides and a 2.6 mm floor passes both and still warps. The findings of both rules are unchanged: the only change in `data/mold/expected.json` is the new finding on `wall_uniform` (3 mm to 2 mm, 50 % in PP), whose score goes from 76 to 68.

**What the numbers rest on.**

- 25 % and "thin to thick is to be avoided" (Bayer p. 20) and 25 % for a flow leader in a low-shrink resin (p. 22) are taken from the issue as its author read them. This PR did not open the guide again. The rule table refuses a book citation marked not checked, so the rule carries `source_checked: true` on the issue's reading.
- 12.5 % is **not** from a source. Bayer says only that unfilled crystalline resins take less. Half is our own reading; the finding says so, and `OPEN-WALL-VAR-CRYSTALLINE` holds the question with the unread lead (Beaumont p. 391).
- The families are the general classification of these resins, not a number from a page. TPU is a block copolymer that fits neither class well; it gets the stricter limit, our own choice.
- The 5 % area, the 14 degrees, the likeness of neighbours and leaving out the required draft are our own choices.

**Open points.** The web page has no field for face ids, so a flow leader cannot be marked there. A part made only of small panels, each under 5 % of the wall area, gets no finding. A deep wall can taper far by its required draft alone, and a side wall that is thicker than the floor at its root and as thin as the floor at its rim passes: the rule gives no finding for either.

**Dropped.** The thinnest and thickest single sample as the range: one stray measure at an edge would be a finding. Percentiles over the whole part: four small pads together would count as a main wall. A source and page on `family`: no page was read for it, and a made-up citation is worse than none.

**Cost to change.** The limits are in `data/mold/rules.json`; when a page gives the semicrystalline number, change `crystalline_ratio` and close the open question. A resin's family is one word in its row.
