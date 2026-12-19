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
| ASM 16 | *Metals Handbook*, Vol. 16 *Machining*, ASM International, 1989 (the edition statement was not read) | "Machining of Copper and Copper Alloys": Table 1 (p. 806), the alloy groups; Table 19 (p. 817), carbide end milling. Both tables name Metcut Research Associates as their source. |

**The *Machining Data Handbook* itself was not used.** The library holds only Volume 2 of the 3rd
edition (Metcut, 1980). Its contents list gears, grinding, nontraditional machining, tool
materials, tool geometry and fluids; the end-milling speed and feed tables are in Volume 1, which
the library does not have. ASM 16's copper tables are Metcut data, so they are the nearest we have.
*Tool and Manufacturing Engineers Handbook* Vol. 1 (SME, 1983) has an end-milling table with a
brass column (Table 10-9, p. 758 of the PDF), a maker's table for indexable-insert end mills. Its
scan could not be opened as an image and its OCR loses the feed column, so it is not used.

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
| Brass 360 | ASM 16 Table 19, p. 817: group 1 (C36000 is group 1 by Table 1, p. 806), cold drawn, 60-100 HRB, carbide, 25-50 mm cutter | 1.3 mm (0.050 in) cut: 244 m/min (800 sfm), feed printed 0.25 mm/rev (0.010 in/rev). 0.4 mm (0.015 in) cut: 290 m/min (950 sfm), 0.18 mm/rev (0.007 in/rev) | 0.119, 225 | 1.3 mm cut: **+42 %** if per rev (0.083 mm/tooth at 3 flutes); **-53 %** if per tooth | -8 % (1.3 mm cut); -22 % (0.4 mm cut) |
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
   at 25.4 mm is at or below the smaller of the two handbook feeds (brass is open, item 5). In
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
5. **Brass: the feed unit.** ASM 16 Table 19 prints its feeds per revolution, by cutter diameter.
   Read as printed, 0.25 mm/rev on a 3-flute cutter is 0.083 mm/tooth and CamCraft is 42 % above it.
   Read as per tooth, CamCraft is 53 % below. We did not settle which is meant, so the brass feed
   comparison is open. The brass speed agrees within 8 to 22 %.

## Corrections found on the way

- CamCraft's comment on `fz_scale` cites MH 31 Table 15a for the end-mill chip load that rises with
  the diameter. Table 15a's title (p. 1122) says it is for high-speed steel cutters; CamCraft
  applies the same scale to carbide. This is an observation for the CamCraft issue, not checked
  further.
- The issue names the *Machining Data Handbook*. Only its Volume 2, which has no end-milling tables,
  is in the library (above).

## Not checked

- The hardness of "4140 prehardened". We read MH's 275-325 HB row as the prehardened band.
  **Source not checked:** no page in the library was found that gives the hardness of
  prehardened 4140, so the choice of row is ours.
- The condition of the 1018 stock. MH gives carbide end-milling data for the 1006-1026 group only at
  100-125 HB; its 125-175 HB row has HSS values only. Which band a given 1018 bar falls in is not
  checked.
- ASM 16 Table 19's feed unit (per revolution as printed, or per tooth).
- Brass: slotting and side milling are not separated by the only source read.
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
