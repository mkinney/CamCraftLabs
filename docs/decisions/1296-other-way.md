---
issue: 1296
summary: "Another way to make the part, above the findings: bent, turned, cut from plate, made in pieces, printed first, or mostly chips; no finding and no points; numbers for bending, cutting and welding only from pages that were opened; closed frames, slices of a ring and plain rectangles stay silent"
---

<!-- provenance: decision record for CamCraftLabs#1296; our own text. -->
## CamCraftLabs#1296 - Another way to make it

**Decided.**

- *Advice, not a finding.* `Analysis.other_ways` (`src/other_ways/`) is a list of ways, the best first. It has no rule
  id and no severity, takes no points, and is not in the JSON at all when milling is right. Every report puts it above
  the findings. The findings and the scores of the stored parts do not change.
- *One shape, one way.* The analysis asks in this order and takes the first that fits: bent strip or sheet, round about
  one axis, one flat outline, simple pieces. Two things can stand beside it: **print it first** (a plastic, or the
  setting `prototype`; at least half of the block becomes chips; no finish finer than the standard one), and **how much
  becomes chips** from 80 % on.
- *The data format.* Each way has `id` (`bend`, `turn`, `plate`, `pieces`, `print`, `waste`), `what`, `detail`, `cost`,
  `tools`, `have`, `faces`, `size` and `sources`. The reply of the plugin's `rate` has `id`, `text`, `tools`, `have` and
  `size` (`docs/schemas/machinability-plugin/rate.schema.json`); a new field does not raise `reply_format`.
- *The machines that are there* are words of one list: mill, lathe, press, vise, saw, waterjet, laser, printer. With
  `own` given, the ways that these can do come first, and each way says whether the machine is there. No way is hidden: a
  shop can do it.
- *Two sources for bending, in `data/machinability/other-ways.json`.* The length of a bend is counted at 0.445 of the
  thickness from its inside (Aero Guide, *Making Straight Line Bends*, aircraftsystemstech.com, 2017). The least inside
  radius is the material's own `bend_k` in `materials.json` where it has one; for aluminium 6061, 2024 and 7075 it is
  the table of United Aluminum, *Technical Manual* (2022), p. 9. For any other metal the text gives no number and says
  to ask the seller of the sheet.
- *The aluminium radii serve the advice only.* Their page is for a press brake with air bend dies and does not name the
  grain, so MACH-SHEET-PART still says that it does not check the radius of these alloys.
- *"Do not mill it" only with a radius from a table.* Above the last row of the table the text says that the shape could
  perhaps be bent, and warns when the radius is under what the last row asks for: a thicker sheet needs at least as
  many thicknesses. For a metal with no table it says to ask the seller.
- *A tool that cuts plate is named only up to a thickness from a page*, and only for a material that the page covers:
  laser 20 mm for carbon manganese steel, 12 mm for stainless steel and 10 mm for aluminium (TWI, Job Knowledge 52);
  plasma torch 50 mm (TWI, *Principal cutting process advantages and disadvantages*); waterjet 100 mm, not for wood and
  composites (Yale University, *Abrasive Water Jet Cutting*); band saw 305 mm, the capacity of one machine (DoALL
  2012-VH). The pages are on twi-global.com, research.yale.edu and doallsaws.com. The texts name the publisher and the
  title only, because the site's check lets no host name onto a page. No page was opened that says which plastics a laser may cut without harm, so none is named for them.
- *A weld is offered only for metals of the families that TWI, Job Knowledge 19, 20 and 21 call weldable.* The
  aluminium page advises against fusion welding of high strength 7xxx and most 2xxx alloys, so 7075 and 2024 are to be
  screwed, pinned or riveted, and so is each metal that no opened page covers.
- *Three shapes that stay silent.* A frame or a tube, because a ring needs a joined seam; a slice of a ring, because the
  bar would be many times the part; a plain rectangle with broken edges or countersinks, because its outline is still a
  piece of bar.
- *Our own limits* (the bounds of the shapes) are constants with a comment in the code, each marked as our own. They
  were set on 29 made-up parts, six cases with their look-alikes, and then checked on every stored part.

**Why.** For a bent strip or a round pin the findings are true and useless: they tell a person how to mill a thing that
nobody should mill. Standing above them, with the size of the piece to start from, the advice can be acted on at once.
A wrong "do not mill this" costs more trust than a missing one, so every case has a look-alike that must stay silent.

**Dropped.** A rule `MACH-OTHER-WAY`: it would take points for a part with nothing wrong. A fixed neutral axis of half
the thickness: the page that we have gives 0.445, and SolidCraft's own unfolding gives the same lengths with that value.
Spring-back in degrees: no page was opened that gives it for these materials, so the text says to bend a trial strip. The
bend radii as `bend_k` of the aluminium alloys: that would change findings and scores, on a page that names no grain.

**Cost to change.** Another case is one file in `src/other_ways/` with its texts in each language, a part and a
look-alike. Another material is one row in `other-ways.json` with its page. A new word for `own` goes into `OWN` and
as a box on the page.
