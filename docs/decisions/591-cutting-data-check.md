---
issue: 591
summary: "Cutting data check: CamCraft's `suggest_cutting_data` (main `2b481f24ad`) against *Machinery's Handbook* 31st ed. Tables 10-13, 15b-15c (6061, 1018, 304, 4140, O1; 27th ed. checked) and ASM Vol. 16 Tables 1 and 19 (brass 360), read at MH's reference cutter (25.4 mm, 3 flutes, 5.1 mm full slot; side milling ae/D 0.2) with MH's feed-speed method, our own interpolation; the *Machining Data Handbook* Vol. 1 is not in the library; 4140 and O1 have no CamCraft row (shown as `mild_steel`); ASM Table 19's per-rev feed unit and prehard 4140's hardness left unchecked; CamCraft changes only as a draft issue, not filed"
---

## CamCraftLabs#591 - Cutting data: compare CamCraft's suggestions with handbook values

**Decided.** The comparison in [docs/research/591-cutting-data-check.md](../research/591-cutting-data-check.md)
uses *Machinery's Handbook* 31st ed. (2020) Tables 10-13 and 15b-15c for 6061, 1018, 304, 4140 and
O1. Every number was also checked in the 27th edition (2004), whose pages open as images. For brass
360 it uses ASM *Metals Handbook* Vol. 16 (1989), Tables 1 and 19 of the copper chapter (Metcut
data). CamCraft is read where MH states its conditions: a 25.4 mm, 3-flute carbide cutter, a full
slot 5.1 mm deep, and for side milling ae/D = 0.2 at the same depth. A different feed is turned into
a handbook speed with MH's own Table 15b and 15c method. We interpolate linearly between the
printed columns and rows (our own step). Uncoated carbide is the main column, because it is the
only one MH gives for aluminium and 304. Coated carbide is shown beside it for the steels.
CamCraft has no row for 4140 or O1, so for those two cases the table shows its `mild_steel` row,
the nearest pick a user has. The CamCraft values come from its source at `2b481f24ad` and from a
build of that commit (a probe test that was not committed). The proposed CamCraft changes are a
draft issue in the research note. It is not filed.

**Why.** The issue names the *Machining Data Handbook*, but the library has only its Volume 2,
which holds no end-milling tables. MH 31 is the newest book in the library that gives carbide
end-milling feeds and speeds for these materials, under stated conditions and with a method for
other feeds and widths. The ASM copper tables are the Metcut (*Machining Data Handbook*) data
nearest to the issue's request. Reading CamCraft at MH's reference cutter keeps the comparison
inside the conditions the book states. Filing the CamCraft issue is the owner's step after review,
because the issue says changes to CamCraft are proposed only.

**Dropped.** *Tool and Manufacturing Engineers Handbook* Vol. 1 (1983) Table 10-9: a maker's
table for generic brass, whose feed column the OCR loses and whose scan could not be opened as an
image. Comparing at 12.7 mm: MH's feeds are for a 1 in cutter, so a smaller cutter would need a
diameter rule the book does not give for carbide. Guessing ASM Table 19's feed unit: it is printed
per revolution, and the note leaves the brass feed comparison open rather than pick a reading.
Taking the hardness of prehardened 4140 from memory: no library page gives it, so the note marks
the 275-325 HB row as "source not checked".

**Cost to change.** None in code: nothing in Labs or CamCraft changes. A later pass with *Machining
Data Handbook* Volume 1 (if the library gets it) would add a column to the note's tables and could
settle the brass feed unit and the slot/side split for brass. If the CamCraft maintainer adds rows
or changes the windows, the note is rerun against the new commit.
