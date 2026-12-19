## CamCraftLabs#642 - machinability: bend radius of sheet against its material (MACH-SHEET-BEND)

**Decided.**

1. **The limit is data on the material.** `materials.json` gets three optional fields: `bend_k` (rows of `up_to` thickness, `across` and `along` the rolling grain, as multiples of the thickness), `bend_source` (book and page) and `bend_note`. `material_list::check` refuses a table that does not rise, a bad factor, or a source that MACH-SHEET-BEND does not cite. Readers that do not know the fields are not affected.
2. **Two new materials, no values on the old ones.** `steel-sheet` is half-hard low-carbon strip (Bralla p. 3.62: 1 x across, 2 x along); half-hard is our own default and the finding says so. `aluminum-1050-h14` has the four thickness steps of Bowman's Table 10 (p. 205 of the PDF). The issue's `al-1050-h14` was an example; the id follows the list's `aluminum-` form. No other alloy got a value, since no source was given for one.
3. **No value gives no finding.** The MACH-SHEET-PART finding then says that the bend radius is not checked, and why. It costs no points.
4. **1050 has no machinability rating.** Bralla p. 1.47 rates wrought aluminium as a group and does not list 1050, so the rating is null and the score factor is 1.
5. **A sharp bend is read from its outside.** With no inside radius there is no inside cylinder. A round of the sheet's thickness about the inside edge is a bend, and makes the part a sheet part. A square outside corner can be milled or extruded, so it counts only in a part that has another bend.

**Sources.** The values and pages are those that issue #642 gives from its reading of the two books. The job that wrote the code did not have the books, so `source_checked` is `false`, as for MACH-SHEET-HOLE ([641](641-sheet-holes.md)): the findings show "(page not yet checked)" and `tests/sources.rs` names the rule in `PAGES_NOT_YET_READ` until someone reads the pages.

**Not in this rule.** The angle of the bend (Bowman's table is for 90 degrees), a setting for the grain direction, and the limit at 45 degrees to the grain.
