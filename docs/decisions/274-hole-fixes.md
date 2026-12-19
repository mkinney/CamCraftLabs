---
issue: 274
summary: "machinability MACH-HOLE-FLAT-BOTTOM: fixes \"use a flat-bottom drill\" (always) and \"make it a through hole\" (only when the floor is under `max_through_floor_ratio`, default 3, diameters and a drill would come out square on an outside face); per-fix `cites` and `when` in `rules.json`, checked by the source check; Bralla 2nd ed. pp. 4.49-4.50 and Fitzpatrick 3rd ed. p. 279 added"
---

## CamCraftLabs#274 - MACH-HOLE-FLAT-BOTTOM: "make it a through hole" and "use a flat-bottom drill"

**Decided.**

1. MACH-HOLE-FLAT-BOTTOM has two more fixes. "Use a flat-bottom drill" is always offered. "Make it a through hole, if nothing below needs the material" is offered only when the check finds that it fits (point 2). Its trade-off names what the issue asks for: no bottom to clean up and better chip clearance, against a part that changes (no seal, a hole in the back face, less strength there), and a drill that breaks through, so a backing or a clearance under the part.
2. **When a through hole fits.** Thirteen rays start on the hole's flat floor (one on the axis, twelve at 0.95 of the radius) and run along the axis, away from the opening. The fix is offered when all of them leave the part through one face, that face is a plane square to the axis (within 0.81 degree, `|cos| > 0.9999`, the same tolerance the hole finder uses for a flat bottom) and on the part's bounding box (`Brep::is_stock_face`), and the material under the floor is less than `max_through_floor_ratio` x the diameter. Otherwise the fix is left out: a ray that finds nothing, rays that leave through different faces (the exit is on another feature), a slanted or curved exit, or an exit face inside the part (a pocket floor, a step).
3. `max_through_floor_ratio` is a new setting, default 3. The 3 is the issue's own example ("the remaining floor is less than 3 x the diameter"), not a number from a book. The material does not change it.
4. **Per-fix sources and conditions in `rules.json`.** A fix may carry `cites` (each the start of one entry of the rule's `source`) and `when` (a condition the check must report; the only one is `through_hole`). `check_sources` fails on a `cites` entry that names no source or more than one, and on an unknown condition. The shared findings form is unchanged: a fix that does not apply is left out of the finding.
5. **Sources added to the rule**, read from the library copies, with printed pages:
   - Bralla (ed.), *Design for Manufacturability Handbook*, 2nd ed., McGraw-Hill, 1999, pp. 4.49-4.50. Ch. 4.5 design recommendations for drilling: a through hole is preferred to a blind one because tools and chips clear more easily; the drill's exit surface should be square to the drill, to avoid breakage as it leaves the work; standard drill sizes avoid the cost of special drills; blind holes should not have flat bottoms, which need secondary operations.
   - Fitzpatrick, *Machining and CNC Technology*, 3rd ed., McGraw-Hill, 2014, p. 279. A drill that breaks through must not reach the table: place the hole over a clearance hole, or raise the work on parallels, a metal block or a plywood sheet.
   - Machinery's Handbook 29th ed. p. 867 (already cited): the teat drill has cutting edges square to the axis; it squares the bottom of a twist-drilled hole, or drills the whole hole where a square bottom is needed.

   "Make it a through hole" cites Bralla and Fitzpatrick. "Use a flat-bottom drill" cites Machinery's Handbook 29th ed., the Harvey Performance page that the rule already cites (named by the issue as supporting this fix), and Bralla. This PR's author had no web access and did not read the Harvey page again; its entry and date are those already in the table.

**Why.** The owner asked on the issue whether a through hole is another option. Bralla p. 4.49 states the guideline directly. Offering the through hole on every flat-bottomed hole would suggest it where it changes the part a lot (a thick floor) or where the drill would come out on another feature or on a slant, which Bralla's same page says to avoid. So the check offers it only where the floor is thin and the exit is square on an outside face, and the finding says the floor thickness and the exit face.

**Dropped.**
- A source field on each suggestion of the shared findings form: a schema change for every tool, while the per-fix sources fit in the rule table and the finding already names all the rule's sources.
- Offering the through hole whenever the ray leaves the part (any face): an exit into a pocket floor or onto a slanted face would pass, which the issue says to leave out.
- A floor limit from a book: none of the books read gives one; the issue's 3 is kept as a setting.

**Cost to change.** The limit is `Settings::max_through_floor_ratio`. A further condition is one name in `rules::CONDITIONS` and the check that reports it. Exits on a face that is not on the bounding box (for example a stepped back) could be allowed by testing that nothing lies beyond the exit along the axis; `through::exit` is the one place to change, and `tests/hole_fixes.rs` holds the seeded cases.
