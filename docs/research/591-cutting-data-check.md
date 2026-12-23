# Cutting data check: CamCraft's suggestions against handbook values

CamCraftLabs#591. A research note: nothing in CamCraft or Labs changes here. Proposed CamCraft
changes are at the end, as a draft issue. Every handbook number below was read on its page in this
work. Each fact is in our own words, with the book, edition, printed page and table. Single numbers
are taken from each table; no table is reproduced.

## Sources

| Short name | Book | What was used |
|---|---|---|
| MH 31 | *Machinery's Handbook*, 31st edition, Industrial Press, 2020 | Milling speed and feed Tables 10 to 13 (pp. 1112-1118), the end-milling basis (p. 1108), speed adjustment Tables 15b and 15c (pp. 1124-1125), the title of Table 15a (p. 1122) |
| MH 27 | *Machinery's Handbook*, 27th edition, Industrial Press, 2004 | Tables 10-13 (pp. 1044-1050), read as page images, to check the column layout of the 31st edition's rotated tables: every Table 10-13 number used below is the same in both editions. Tables 15b and 15c were read from the 31st edition only. |
| ASM 16 | *Metals Handbook*, Vol. 16 *Machining*, ASM International, 1989 (the edition statement was not read) | "Machining of Copper and Copper Alloys": Table 1 (p. 806), the alloy groups; Tables 15 to 19 (pp. 815-817), the milling tables, and the milling text (p. 816); Table 19 (p. 817), carbide end milling. "Machining of Heat-Resistant Alloys" Tables 33 and 34 (p. 754), only for how this volume prints end-milling feeds elsewhere. All these tables name Metcut Research Associates as their source. |
| TMEH | *Tool and Manufacturing Engineers Handbook*, 4th edition, Vol. 1 *Machining*, T. J. Drozda and C. Wick (eds.), SME, 1983. The library copy is SME's later electronic reissue of that edition. | Chapter 10, "Operating parameters for milling": Table 10-7 (pp. 10-54, 10-55), face, slab and side mills, HSS and carbide; Table 10-8 (pp. 10-56 to 10-59), HSS end mills; Table 10-9 (p. 10-61), two-flute end mills with indexable carbide inserts; the text on pp. 10-60 and 10-61. |
| Hardness of prehardened 4140 | Campo, *The Complete Part Design Handbook for Injection Molding of Thermoplastics* (Hanser; the library copy has no title page, so edition and year were not read), p. 565. Gordon, *Total Quality Process Control for Injection Molding*, 2nd edition, Wiley, 2010, p. 643 (Appendix C, table "Mold Design Guidelines"). Rees, *Understanding Injection Mold Design*, Hanser, 2001, p. 104, Table 9.1. MH 31 Table 5, p. 505 (hardness conversion for steel). | See [4140 prehardened: the hardness band](#4140-prehardened-the-hardness-band). |

**The *Machining Data Handbook* itself was not used.** The library holds only Volume 2 of the 3rd
edition (Metcut, 1980). Its contents list gears, grinding, nontraditional machining, tool
materials, tool geometry and fluids; the end-milling speed and feed tables are in Volume 1, which
the library does not have. The library has two copies of the *Machining Data Handbook*; by their
title pages both are Volume 2 (checked 2026-12-22, before this pass). ASM 16's copper tables are Metcut data, so they are the
nearest we have. TMEH is used as a second handbook beside MH 31 and ASM 16: see
[A second handbook: TMEH](#a-second-handbook-tmeh). Its scan now opens as page images, so the
feed column that the OCR lost was read from the image.

## What CamCraft suggests

Read from NeoTech/Camcraft `main` at `2b481f24ad` (2026-12-19): `crates/tools/src/cutting.rs` (the
table, `fz_scale`, `thinning_factor`) and `crates/app/src/cutting.rs` (`compute`).
`suggest_cutting_data` returns:

- cutting speed `Vc` = the middle of the material row's carbide speed window;
- feed per tooth `fz` = the middle of the row's 10 mm chip-load window x `fz_scale(D)`, which is
  1.58 at D = 25.4 mm;
- for an adaptive operation with optimal load `ae/D` under 0.5, a programmed feed raised by
  1 / (2 sqrt(ae/D - (ae/D)^2)), which is 1.25 at 0.2. No other operation gets this raise: a slot
  and a non-adaptive side cut get the same `fz`.

CamCraft has no row for 4140 or any tool steel (its words are `aluminium_6061`, `mild_steel`,
`stainless_304`, `grey_cast_iron`, `brass`, plastics, wood and `copper`). For those two cases the
table shows what a user who picks `mild_steel` gets.

The CamCraft values were also read from a build of that commit: a throwaway probe test, not
committed, drove `suggest_cutting_data` over MCP with a 25.4 mm 3-flute carbide end mill on a Slot
operation and on a 2D Adaptive operation at load 0.2. See [the probe result](#probe-result).

## Method

The comparison is made where MH 31 states its conditions (p. 1108). The end-milling data are for a
3-tooth, 20 degree helix cutter of 1.0 in (25.4 mm), a full slot 0.2 in (5.1 mm) deep, and about
45 minutes of tool life. MH says the speeds hold for any diameter. It says no such thing of the
feeds, so we read them as feeds for that cutter, and CamCraft is read at D = 25.4 mm, 3 flutes,
carbide.

MH 31 gives each case as two feed and speed pairs: the larger feed with the lower speed ("Opt.")
and the smaller feed with the higher speed ("Avg."). Its Table 15b (p. 1124) turns a different
feed into a speed: V = V_opt x F_f, where F_f is read from the ratio of the chosen feed to the
larger feed and the ratio of the two speeds. At 0.2 in deep with a 0 degree lead, the depth factor
is 1.00. For a cut narrower than the cutter, Table 15c (p. 1125) gives, by `ae/D`, a band of
allowed feeds (a maximum and a minimum factor times the larger slot feed) and the feed factors at
both ends of the band.

Our own steps: we interpolate linearly between the printed speed-ratio columns and feed-ratio rows
(MH works its examples at printed values). Inch values are converted at 25.4 mm/in and 0.3048
m/ft. "Difference" is (CamCraft - handbook) / handbook.

## Slotting (full slot, 5.1 mm deep, 25.4 mm cutter)

Feed in mm/tooth, speed in m/min. The handbook pairs are larger feed at lower speed, then smaller
feed at higher speed, with the printed inch values.

| Case | Handbook row | Handbook pairs | CamCraft fz, Vc | fz vs smaller handbook feed | Vc vs handbook speed at CamCraft's fz |
|---|---|---|---|---|---|
| 6061 aluminium | MH 31 Table 10, p. 1112: wrought alloys, 6061-T651 named; indexable insert, uncoated carbide | 0.381 at 189 (0.015 in, 620 fpm); 0.203 at 616 (0.008 in, 2020 fpm) | 0.119, 425 | **-42 %** | 1110: **-62 %** |
| 1018 steel | MH 31 Table 11, p. 1113: plain carbon 1006-1026 group, 1018 named, 100-125 HB | uncoated: 0.178 at 142 (0.007 in, 465 fpm); 0.102 at 224 (0.004 in, 735 fpm). Coated: 244 and 320 m/min (800, 1050 fpm) at the same feeds | 0.095, 185 | -7 % | uncoated 218: -15 %; coated 315: **-41 %** |
| 304 stainless | MH 31 Table 13, p. 1118: austenitic group, 304 named, 135-185 HB; uncoated carbide (no coated entry) | 0.178 at 64 (0.007 in, 210 fpm); 0.102 at 178 (0.004 in, 585 fpm) | 0.071, 90 | -30 % | 228: **-61 %** |
| 4140 prehardened | MH 31 Table 11, p. 1115: alloy steels group, 4140 named, 275-325 HB | uncoated: 0.381 at 14 (0.015 in, 45 fpm); 0.203 at 52 (0.008 in, 170 fpm). Coated: 24 and 73 m/min (80, 240 fpm) | no row; `mild_steel` gives 0.095, 185 | **-53 %** | uncoated 159: +16 %; coated 147: +26 % (but **2.5 to 13 x** the printed speeds) |
| Brass 360 | ASM 16 Table 19, p. 817: group 1 (C36000 is group 1 by Table 1, p. 806), cold drawn, 60-100 HRB, carbide, 25-50 mm cutter | 1.3 mm (0.050 in) cut: 244 m/min (800 sfm), feed printed 0.25 mm/rev (0.010 in/rev). 0.4 mm (0.015 in) cut: 290 m/min (950 sfm), 0.18 mm/rev (0.007 in/rev) | 0.119, 225 | 1.3 mm cut, read per rev as printed (0.083 mm/tooth at 3 flutes): **+42 %**. TMEH Table 10-9 at 25.4 mm (0.085 mm/tooth, below): **+40 %**. Read per tooth instead: -53 % (see [the feed unit](#asm-16-table-19-the-feed-unit)) | -8 % (1.3 mm cut); -22 % (0.4 mm cut) |
| Tool steel O1 | MH 31 Table 12, p. 1117: cold work, oil hardening, O1 named, 175-225 HB | uncoated: 0.203 at 72 (0.008 in, 235 fpm); 0.102 at 139 (0.004 in, 455 fpm). Coated: 123 and 194 m/min (405, 635 fpm) | no row; `mild_steel` gives 0.095, 185 | -7 % | uncoated 145: +28 %; coated 198: -6 % |

## Side milling (ae/D = 0.2, 5.1 mm deep, 25.4 mm cutter)

MH 31 Table 15c, row ae/D = 0.20 (p. 1125): the feed should lie between 1.05 and 1.50 x the larger
slot feed; the speed is V_opt x F_f at each end. CamCraft's numbers are for an adaptive operation
at load 0.2, the one case where it raises the feed. A contour or other non-adaptive side cut gets
the slotting feed, lower still.

| Case | Handbook feed band, mm/tooth | Handbook speed at the band's ends, m/min (min feed / max feed) | CamCraft fz, Vc (adaptive 0.2) | fz vs band minimum | Vc vs speed at band minimum |
|---|---|---|---|---|---|
| 6061 aluminium | 0.400-0.571 | 1469 / 1145 | 0.148, 425 | **-63 %** | **-71 %** |
| 1018 steel | 0.187-0.267 | uncoated 247 / 244; coated 351 / 304 | 0.119, 185 | **-37 %** | uncoated -25 %; coated **-47 %** |
| 304 stainless | 0.187-0.267 | 355 / 294 | 0.089, 90 | **-52 %** | **-75 %** |
| 4140 prehardened | 0.400-0.571 | uncoated 145 / 107; coated 155 / 127 | `mild_steel`: 0.119, 185 | **-70 %** | uncoated +27 %; coated +19 % |
| Brass 360 | not given | ASM 16 Table 19 does not separate slotting from side milling, and does not say whether its depth of cut is axial or radial | 0.148, 225 | not compared | not compared |
| Tool steel O1 | 0.213-0.305 | uncoated 182 / 175; coated 211 / 210 | `mild_steel`: 0.119, 185 | **-44 %** | uncoated +2 %; coated -12 % |

## Why the large differences

1. **CamCraft's chip loads sit below the handbook's.** In all five MH cases, CamCraft's chip load
   at 25.4 mm is at or below the smaller of the two handbook feeds (brass is above both handbooks, item 5). In
   side milling it is below the minimum of Table 15c's band in every MH case, by 37 to 70 %. MH 31
   warns that a feed below the band lets the edge rub and wear early (p. 1110, Example 3). Three
   causes, and only the first is CamCraft's own choice: (a) its module comment calls its values
   conservative starting values, and it takes the middle of each window; (b) MH's data are for a
   3-tooth cutter of 1 in, and Table 10 names indexable inserts outright, while CamCraft's carbide
   row is for solid or brazed cutters; (c) CamCraft raises the feed for a narrow cut only in
   adaptive operations.
2. **Speed depends on the feed in MH, and not in CamCraft.** Table 15b raises the speed steeply as
   the feed drops, most of all where the two printed speeds are far apart (aluminium 3.3 x, 4140
   3.8 x, 304 2.8 x). CamCraft's speed is fixed by the material row. So at CamCraft's light chip, MH
   asks for 1110 m/min in aluminium and 228 m/min in 304, against 425 and 90. Both CamCraft speeds
   lie inside the span of the two printed pairs (aluminium 189-616, 304 64-178 m/min); the
   difference comes from pairing a light feed with a middle speed. MH's speeds are also for about
   45 minutes of tool life (p. 1108). A user who wants longer life slows down (Table 15e, not used
   here).
3. **Coated carbide.** For 1018, MH's coated speeds are about 1.4 to 1.7 x its uncoated ones.
   CamCraft has one carbide column, so it is 41 % under MH's coated figure.
4. **4140 prehardened and O1 have no CamCraft row.** The nearest pick, `mild_steel`, gives
   185 m/min. MH's printed speeds for 4140 at 275-325 HB are 14 to 73 m/min, 2.5 to 13 x lower. Only
   Table 15b's steep speed rise at CamCraft's very light chip brings the MH figure back to about
   150 m/min, and that chip is 53 % under MH's smaller feed. For O1 at 175-225 HB the `mild_steel`
   pick is close on speed. A hardened or prehardened steel should not borrow the mild-steel row.
5. **Brass: the chip load is above both handbooks.** ASM 16 Table 19 prints its feeds per
   revolution. Read as printed, 0.25 mm/rev on a 3-flute cutter is 0.083 mm/tooth and CamCraft is
   42 % above it. TMEH Table 10-9 gives 0.085 mm/tooth at 25.4 mm (indexable carbide), and
   CamCraft is 40 % above that. ASM 16 itself does not settle the unit (see
   [the feed unit](#asm-16-table-19-the-feed-unit)); the second handbook agrees with the printed
   per-revolution reading within 2 %. CamCraft's brass row is for generic brass; both books give
   data for free-cutting or generic brass, so this is the one case where CamCraft's chip is
   heavier than the handbooks'. The brass speed agrees within 8 to 22 % (ASM) and 4 % (TMEH).

## A second handbook: TMEH

TMEH Vol. 1 has one table of carbide end-milling data: Table 10-9 (p. 10-61), suggested starting
speeds for two-flute end mills with indexable carbide inserts, a maker's table (the table names
DoALL). It gives spindle speed in rpm and feed in in/min for each cutter diameter and four work
materials: aluminium, brass, steel and cast iron, with no grade, condition or hardness, and no
depth of cut. The text (p. 10-60) says these tools usually run at higher speeds and lower feeds
per tooth than HSS end mills, that too low a feed often wears carbide end mills fast, and that a
tool life of 30 to 60 minutes applies to indexable carbide. It refers to the *Machining Data
Handbook* for more detailed data.

Its other milling tables are no use here: Table 10-7 (pp. 10-54, 10-55) covers face, slab and side
milling cutters, saws and form mills, and no end mills; Table 10-8 (pp. 10-56 to 10-59) is for HSS
end mills only.

We read the 1 in row of Table 10-9, positive-rake cutting, the diameter of MH's reference cutter,
and turn it into our units: `Vc = pi x D x n`, `fz = feed / (n x 2 flutes)`.

| Case | TMEH Table 10-9 at 1 in (25.4 mm), printed | Vc m/min, fz mm/tooth (ours) | CamCraft fz, Vc | fz difference | Vc difference |
|---|---|---|---|---|---|
| 6061 aluminium | aluminium: 3800 rpm, 24 in/min (610 mm/min) | 303, 0.080 | 0.119, 425 | +48 % | +40 % |
| 1018 steel | steel, no grade or hardness given: 1700 rpm, 12 in/min (305 mm/min) | 136, 0.090 | 0.095, 185 | +6 % | +36 % |
| 304 stainless | no value: no stainless column | - | 0.071, 90 | - | - |
| 4140 prehardened | no value: the steel column gives no hardness, so it is not read as 4140 at 275-325 HB | - | `mild_steel`: 0.095, 185 | - | - |
| Brass 360 | brass, no alloy given: 2700 rpm, 18 in/min (457 mm/min) | 215, 0.085 | 0.119, 225 | +40 % | +4 % |
| Tool steel O1 | no value: no tool-steel column | - | `mild_steel`: 0.095, 185 | - | - |

Notes on the TMEH column:

- TMEH's feeds per tooth are close to one another (0.080 to 0.090 mm) across aluminium, brass and
  steel, and close to the smaller of MH's two feeds for steel (0.102 mm). For aluminium it is far
  below MH's (0.203 and 0.381 mm). MH Table 10 names indexable inserts for aluminium; TMEH's table
  is also for indexable inserts, two flutes. The two books disagree on the aluminium chip load by
  2.5 to 4.8 x, so CamCraft's aluminium chip (0.119 mm) lies between them: 48 % over TMEH and
  42 % under MH's smaller feed.
- For aluminium and steel, TMEH's speed is 26 to 29 % under CamCraft's. A maker's starting
  value with no depth of cut is not the same as MH's speed for a stated cut and tool life, so we
  do not combine them into one handbook figure.
- The steel column gives no grade or hardness. It is shown in the 1018 row only as the nearest
  case, and it is not used for 304, 4140 or O1.

## ASM 16 Table 19: the feed unit

**Not settled by the book itself.** What ASM 16 says:

- The head of Table 19 (p. 817) prints the feed as mm/rev (in./rev), for three cutter diameters.
  The heads of all five copper milling tables print the same unit: Table 15 (peripheral, HSS,
  p. 815), Tables 16 and 17 (face, HSS and carbide, p. 816) and Table 18 (end, HSS, p. 816).
- The two saw tables that follow in the same chapter (Tables 20 and 21, p. 817) print mm/tooth,
  so the chapter uses both units.
- In another chapter of the same volume, the end-milling tables print feeds per tooth (Tables 33
  and 34, heat-resistant alloys, p. 754).
- Table 19 has no note on its unit. The chapter's milling text (p. 816, ending on p. 817) only says
  that Tables 18 and 19 give the speeds for end milling; it has no worked example of milling a copper
  alloy. Fig. 22 (p. 817), the recommended end-mill angles, draws a four-flute cutter.

So the book prints per revolution and nothing in it says otherwise or confirms it.

**What the second handbook says.** TMEH puts the two readings to a test:

- End mills. TMEH Table 10-9 (carbide, 1 in) gives 0.085 mm/tooth for brass. ASM Table 19 at
  25-50 mm, 0.25 mm/rev, is 0.083 mm/tooth on three flutes, or 0.063 on the four that Fig. 22 draws.
  Read per tooth it is 0.25 mm, three times TMEH. TMEH Table 10-8 (HSS, p. 10-59, 1 in, the column
  that names brass) gives 0.05 to 0.15 mm/tooth; ASM Table 18's 0.25 mm/rev at 25-50 mm fits that
  per revolution (0.06 to 0.08 mm/tooth on three or four flutes), and is above it per tooth.
- Face and slab mills. The same "mm/rev" figures in ASM Tables 15 to 17 (0.46 to 0.5 mm for group 1
  at 3.2 mm deep) lie inside TMEH Table 10-7's ranges per tooth for brass (HSS face 0.25-0.63,
  slab 0.20-0.51, p. 10-54; carbide face and slab 0.25-0.51, p. 10-55). Read per revolution on a
  cutter with three or more teeth, they fall below those ranges.

So the second handbook supports the printed unit for the end-milling Tables 18 and 19, and the
opposite for the face and peripheral Tables 15 to 17. The chapter cannot be both, if one unit is
meant for all its milling tables. We use the printed per-revolution reading for the end-milling
comparison, because there it agrees with TMEH within 2 %; the per-tooth reading stays in the
table as the alternative. Only *Machining Data Handbook* Vol. 1 (Metcut, the source ASM names)
could settle it.

## 4140 prehardened: the hardness band

**Supported.** MH 31 Table 11 (p. 1115) gives 4140 carbide end-milling data in hardness rows; we
used the 275-325 HB row. Three library books give the hardness of prehardened 4140, all in the
context of mould steels:

| Book, page | Hardness given | In HB by MH 31 Table 5 (p. 505) |
|---|---|---|
| Campo, p. 565 | 4140 prehardened, supplied heat treated at 28-32 HRC | 271-301 HB |
| Rees, p. 104, Table 9.1 | prehardened 4140 (DIN 1.7225, 42CrMo4), recommended 30-35 HRC | 286-327 HB |
| Gordon, p. 643 | mould base steel 4140 or P20, prehardened, 280-320 BHN | 280-320 HB |

MH 31 Table 5 converts Rockwell C to Brinell (10 mm ball, 3000 kgf, standard ball) for steel:
28 HRC is 271 HB, 30 HRC is 286, 32 HRC is 301 and 35 HRC is 327. Together the three books span
271 to 327 HB. MH's 275-325 HB row covers all of it but the two ends (271 and 327 HB, 4 HB and
2 HB outside), so it is the right row. The 4140 numbers above do not change.

Rees's table prints the ranges with a character that the PDF gives as "±" (for example
"30±35" and "59±61" for O1). Read with the other rows, and as a range of hardness, it is a dash.

## Proposal: a second handbook in place of the *Machining Data Handbook* Vol. 1

The issue asks for handbook values for six cases, with cited pages, and a note on each large
difference. MH 31 gives these for five cases, ASM 16 (Metcut data) for brass, and TMEH a cross-check
for aluminium, a generic steel and brass. Vol. 1 is not in the library. We propose to read the
issue's "*Machining Data Handbook*" as these three books, and to close #591 on that basis.
**This is the owner's choice**; the note does not make it. Vol. 1 would still add one thing:
it is the only source that could settle ASM Table 19's feed unit.

## Corrections found on the way

- CamCraft's comment on `fz_scale` cites MH 31 Table 15a for the end-mill chip load that rises with
  the diameter. Table 15a's title (p. 1122) says it is for high-speed steel cutters; CamCraft
  applies the same scale to carbide. This is an observation for the CamCraft issue, not checked
  further.
- The issue names the *Machining Data Handbook*. Only its Volume 2, which has no end-milling tables,
  is in the library (above).
- The earlier version of this note said TMEH's scan could not be opened as an image. It can: its
  pages render, and Table 10-9's feed column reads clearly.

## Not checked

- The condition of the 1018 stock. MH gives carbide end-milling data for the 1006-1026 group only at
  100-125 HB; its 125-175 HB row has HSS values only. Which band a given 1018 bar falls in is not
  checked.
- ASM 16 Table 19's feed unit: the book does not settle it; TMEH supports the printed per-revolution
  reading for end mills ([above](#asm-16-table-19-the-feed-unit)). Only *Machining Data Handbook*
  Vol. 1 could settle it.
- Brass: slotting and side milling are separated by neither ASM 16 nor TMEH.
- TMEH Table 10-9 gives no depth of cut, and its steel column no grade or hardness. Its tool life
  is only the chapter's general 30 to 60 minutes for indexable carbide (p. 10-60).
- MH 31 Tables 15d and 15e (face milling, tool life) are not used.
- Our interpolation between Table 15b's printed columns and rows is our own; MH's examples read
  printed values. With speed ratios near 3 to 4 a small change of feed moves the speed a lot.

## Probe result

A build of NeoTech/Camcraft `2b481f24ad` with one extra test file, not committed, set the work
material over MCP, added a 25.4 mm, 3-flute carbide end mill (no machine mounted, so no clamps),
and asked `suggest_cutting_data` for a Slot operation and a 2D Adaptive operation at
`optimal_load` 0.2:

| Material word | Slot: Vc m/min, fz mm, rpm, feed mm/min | 2D Adaptive 0.2: thinning factor, feed mm/min |
|---|---|---|
| `aluminium_6061` | 425, 0.1185, 5326, 1893 | 0.8, 2367 |
| `mild_steel` | 185, 0.0948, 2318, 659 | 0.8, 824 |
| `stainless_304` | 90, 0.0711, 1128, 241 | 0.8, 301 |
| `brass` | 225, 0.1185, 2820, 1003 | 0.8, 1253 |

These match the hand reading of the table above. The reported `feed_per_tooth` stays the slot
value; the adaptive raise shows only in the feed rate (1893 / 0.8 = 2366, rounded to 2367).

## Draft CamCraft issue (not filed)

**Title:** Cutting data: review carbide chip loads and add rows for hardened steels, against
Machinery's Handbook 31st ed. Tables 10-15c

**Body (draft):** CamCraftLabs#591 compared `suggest_cutting_data` (main `2b481f24ad`) with MH 31
Tables 10-13 and 15b-15c for a 25.4 mm 3-flute carbide end mill (the handbook's reference cutter).
See `docs/research/591-cutting-data-check.md` in CamCraftLabs for the cited pages. Points for the
maintainer to decide:

1. There is no row for 4140 prehardened or for tool steels. A user who picks `mild_steel` gets
   185 m/min, 2.5 to 13 x MH's printed speeds for 4140 at 275-325 HB. Either add rows with cited
   values or refuse hardened steel by name.
2. The carbide chip loads at 25 mm are at or below MH's smaller feed in all five MH cases, and below
   the Table 15c minimum for side milling by 37 to 70 %. Review the windows, or say in the UI that
   they are below handbook feeds.
3. The chip-thinning raise applies to adaptive operations only; MH's Table 15c raises the feed for
   any cut narrower than the cutter. Consider it where the radial engagement is known.
4. One carbide column: MH gives coated carbide about 1.4 to 1.7 x the uncoated speed in steel.
5. The `fz_scale` comment cites MH 31 Table 15a, which is for HSS cutters.
6. Brass is the one case where the chip load is above the handbooks: 40 to 42 % over ASM 16
   Table 19 (read per revolution, as printed) and TMEH Table 10-9 at 25.4 mm.
