---
issue: 641
summary: "MACH-SHEET-HOLE is one rule whose five problems each get their own fixes through new `when` conditions (`sheet_small_hole`, `sheet_close_hole`, `sheet_hole_at_bend`, `sheet_narrow_tab`, `sheet_sharp_corner`); the hole-to-bend limit 1.5 t + R counts from the inside face of the bent leg (the issue's rule text), not from the tangent line; the pages are the issue's and unread, so `source_checked` is `false`, findings say so and a test lists the exception"
---

## CamCraftLabs#641 - machinability: holes, webs, tabs and corners of a bent sheet part

**Decided.**

1. **One rule with five conditions.** MACH-SHEET-HOLE is one entry of `data/machinability/rules.json`. Which problem a finding is decides its fixes, through five new values of the suggestions' `when` field: `sheet_small_hole`, `sheet_close_hole`, `sheet_hole_at_bend`, `sheet_narrow_tab` and `sheet_sharp_corner` (`rules::CONDITIONS`). The JSON shape of a rule and of a finding does not change. The rule runs only on a part that MACH-SHEET-PART found.
2. **The bend distance counts from the inside face of the bent leg.** The issue states the limit (1.5 t + R) two ways: its rule text says "from the inside face of the bent leg", its proposal says "to the bend's tangent line". The code follows the rule text. At 90 degrees that face is R past the tangent line, so a hole edge passes at 1.5 t from the tangent line; the other reading asks for R more.
3. **The source is cited as not checked.** The pages (Bralla, 2nd ed., pp. 3.27, 3.29, 3.32, 3.34) are the ones the issue gives. The author of the rule had no copy of the book and did not read them, so `source_checked` is `false`, each finding shows "(page not yet checked)", and the checklist in `docs/machinability.md` says "no". `tests/sources.rs` names the rule in `PAGES_NOT_YET_READ`, and the test fails if any other rule is unchecked or if this one is checked and still on the list.
4. **The corners are one note for the part.** The other four problems are costly, as the issue asks.

**Why.**

1. The five problems have different fixes: "cut a relief window" is wrong advice for a narrow tab. The `when` field already exists for this (CamCraftLabs#274), and an unknown condition fails the source check.
2. The rule text is the part of the issue that restates the cited page; the proposal is the issue's own plan. The issue's example (1.5 mm sheet, R1.5, a D4 hole 2 mm from the tangent line) does not settle it: it is costly with the limit 3.75 mm in both readings. `sheet_holes_ok` has a hole exactly at the limit and `sheet_holes_bad` one under it (`crates/machinability/tests/sheet_holes.rs`).
3. To mark the page as checked would claim a reading that did not happen. To leave the page out would hide where the numbers come from.

**Known risk.** If the book measures from the tangent line, a hole between 1.5 t and 1.5 t + R from that line (90 degree bend) gets no finding today and should get one. The finding is design advice; no G-code depends on it.

**Dropped.**

- Five rule ids: five sketches, rows and score caps for one subject.
- The tangent-line reading: stricter, but it contradicts the rule text that the page is cited for.
- `source_checked: true` on the word of the issue, and holding the rule back until the book is read.
- A "cut by laser" setting: the issue leaves it for later. The corner note says that a laser cuts a sharp corner without this cost.

**Cost to change.**

- The bend reading: the setback in `sheet_flat::bend_at`, the text in `sheet_holes.rs`, the hole positions in `tools/step-reader/make_parts_plain7.py`, and `docs/machinability-sheet-holes.md`.
- The source, once someone reads the pages: set `source_checked` to `true`, correct `pages` if needed, change the checklist row and its count, and take the rule off `PAGES_NOT_YET_READ`. The same reading should settle the bend distance.
- A condition name: `rules.rs` and `rules.json` together. The names are not in the output.
