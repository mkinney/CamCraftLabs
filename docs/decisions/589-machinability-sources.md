---
issue: 589
summary: "Machinability: every Bralla (2nd ed., 1999) and Boothroyd and Knight (2nd ed., 1989) page of the plugin read in the library copies; six rules whose pages came from their issues become checked; text corrections on roller burnishing, honing, grinding and aluminium ratings; no threshold changes; the 2 t pierced hole for stainless left as a follow-up"
---

## CamCraftLabs#589 - machinability: the Bralla and Boothroyd citations read against the library copies

**Decided.**

1. **The books.** Bralla (ed.), *Design for Manufacturability Handbook*, 2nd ed., McGraw-Hill, 1999 (ISBN 0-07-007139-X, by its copyright page). The library scan carries a 2004 footer of an online library, which is the distributor, not a new edition. Boothroyd and Knight, *Fundamentals of Machining and Machine Tools*, 2nd ed., Marcel Dekker, 1989 (ISBN 0-8247-7852-9, by its title and copyright pages). The library file name says "Third" and "Metal Machining", but the book inside is the 2nd edition, the one that is cited. So the Boothroyd citations stay, with their pages; none is marked "not verified". The book that the issue names, Bralla's *Handbook of Manufacturing Processes* (2007), is in the library too, but no citation in the plugin uses it, so it is not cited.
2. **Every cited page was opened in this work**, through the kb and the library PDFs, and each claim was found on its page. The pages are those the book prints (`4.50`, `426`).
3. **Six rules become checked:** MACH-HOLE-BORE (4.47, 4.52-4.53), MACH-HOLE-CROSS (4.49-4.50, 4.52), MACH-HOLE-SMALL (4.50, with no page before), MACH-SLOT-DEPTH (4.69), MACH-SHEET-HOLE (3.27, 3.29-3.30, 3.32, 3.34) and MACH-SHEET-BEND (Bralla 3.62 and Bowman Table 10). Bowman, *Sheet Metal Work* (Crowood, 2014), is an ebook with no printed pages. Its Table 10 (0.5, 1.0, 1.5 and 2.5 times the thickness for a 90 degree bend) is on p. 205 of one of the two library PDFs and on another page of the other, so the table number is the reference that holds. Their source texts no longer say "as given in" an issue. `PAGES_NOT_YET_READ` keeps only MACH-HOLE-EDGE, which cites no Bralla or Boothroyd and is outside this issue.
4. **Corrections from the pages. No threshold, severity or score changes.**
   - Roller burnishing (p. 4.205, Table 4.17.1 and its note): malleable iron is in the ductile group (about 8 µin). The coarse 18 to 24 µin group is grey and nodular iron, heat-treated steel, magnesium alloys and hard copper alloys. The text now says so. The reach values do not change, since the only cast iron in the list is grey.
   - Roller burnishing, materials: p. 4.203 does not exclude titanium, nickel alloys, plastics or wood; they are missing from its list. The text now says that.
   - Honing: p. 4.190 gives 0.25 to 0.4 µm as easy in general, and finer only in hardened steel. It gives no figure for titanium or nickel alloys, so their 0.25 µm is marked as our own reading of the general figure. p. 4.187 gives the sizes of honed work, not finishes.
   - Surface grinding: p. 4.177 calls the heat-resistant alloys of its table relatively costly to grind. Inconel is not named in it, so "Inconel" is marked as our own reading.
   - MACH-SHEET-HOLE, distance to a bend: Fig. 3.2.18 (p. 3.30), with the text on p. 3.29, measures from the hole's lowest edge to the inside surface of the other leg. That is the reading the code uses (1.5 t from the tangent line at 90 degrees), so the "known risk" of `641-sheet-holes.md` does not apply. Page 3.30 is added to the pages.
   - Aluminium ratings (p. 1.47, Table 1.4.14): the table has no group row for "wrought alloys". Its wrought rows are 2017-T4, 1100-H12 and 1100-O, each 300, and the `rating_source` texts now name them. 1050 stays without a rating, as before.
5. **Pages that were checked and were already right:**
   - Bralla 4.5, 4.6-4.7, 4.47, 4.49, 4.50, 4.53, 4.56, 4.65, 4.67-4.70, 8.108, 1.18, 1.28, 1.47-1.48, 2.95-2.96, 4.174-4.205.
   - Boothroyd and Knight 417-419, 422, 426, 427-428.
   - Each number recorded in `190-library-pages.md` was found as written there: Bralla 3 and 8 diameters, Fig. 4.5.10, gun drilling 5 to over 300; Boothroyd L/D 5 and a 12 mm smallest cutter.

**Why.** The rules allow a citation only when its page has been read. Six rules had pages that their authors took from the issues without a copy of the book. The issue also feared that the CamCraftLabs#190 pages rested on books not in the library. Both books are in the library now, so each page could be read. Where the page and our text differed, the text now follows the page, or says plainly that it is our own reading.

**Dropped.**
- *Making the pierced-hole limit 2 t for alloy and stainless steel.* Fig. 3.2.16 (p. 3.29) gives 2 t or more for those, and the rule uses t for every material. That would change a threshold and the findings, so it is left as a follow-up.
- *Rating 1050 from the 1100 rows.* It is a close alloy, but it is not the one listed.
- *Citing the 2007 Handbook of Manufacturing Processes.* No rule needs it.
- *Reading Machinery's Handbook and Fitzpatrick.* Their pages are outside this issue. The honing 0.1 µm and the 0.4 µm uses (hydraulic cylinder walls, mould faces) rest on them, not on Bralla, and are not re-read here.

**Cost to change.** A later edition changes `pages` in `data/machinability/rules.json`, the checklist in `docs/machinability.md`, and the test `the_rules_read_in_589_are_checked_with_their_pages`. The 2 t pierced-hole limit would go in `sheet_holes.rs`, with the material passed in and a test part in stainless steel.
