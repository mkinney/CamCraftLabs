---
issue: 588
summary: "The draft, wall, rib, boss and corner numbers of Moldability against their book pages, with the sources that differ; no limit changes; 12.5 % for crystalline resins (Bayer p. 21), the boss gap from the boss outside and the gusset limits are now sourced; six points listed for review"
---

## CamCraftLabs#588 - Moldability: the sources of the draft, wall, rib, boss and corner numbers

**Decided.** Each number below was compared with the page it cites, and with other books where they cover it. No limit changes here. Three statements in the rule table were wrong and are corrected; the numbers that other sources dispute are listed at the end as proposals for review.

Pages are printed pages. "PDF p." is used for a copy without printed page numbers. Everything is in our own words. T is the nominal wall.

## Corrected

| Rule | It said | The source says |
|---|---|---|
| MOLD-WALL-VAR | Bayer gives no number for unfilled crystalline resins, so 12.5 % is our own reading | Bayer p. 21 (the sentence starts on p. 20): they take about half the variation of low-shrink resins. 12.5 % is sourced. `OPEN-WALL-VAR-CRYSTALLINE` is closed. This replaces that point of CamCraftLabs#649 |
| MOLD-BOSS-GAP | The sources do not say if the gap runs to the side or the centre of the boss | Both measure the wall gap from the outside of the boss. For two bosses the text is silent, but the figure draws the gap between the two outsides. This replaces that point of CamCraftLabs#625 |
| MOLD-GUSSET | Sources not read (`source_checked: false`) | Read, and the three limits match. Bayer p. 30 is added as a source for the thickness. `OPEN-GUSSET-PAGES` is closed |

## Each number and its pages

| Rule and limit | Pages that support it | Pages that differ, and when |
|---|---|---|
| MOLD-DRAFT: outside 0.5°, inside 1° | Campo p. 213 (outside 0.25-0.5°, inside 0.5-1°); Bayer p. 32 (at least 0.5° for most resins, 1° for easy ejection); Erhard p. 280 Table 7.5 (0.5° for PA, POM, HDPE, ABS, PP) | Erhard p. 280: 1° for PBT and SB, 1.5° for PS, SAN and PC. Bayer p. 32: 1-2° for SAN. Malloy p. 91: cores from 1/4 to 2° |
| Draft of glass-filled grades: 1° | DARCOM-P 706-314 p. 6-2 | Campo p. 213: 1-1.5° under 1 in deep, 1.5-3° deeper. Belofsky p. 518: 1.5° |
| MOLD-DRAFT-TEXTURE: 1.5° per 0.025 mm | Malloy p. 97 (1-1.5°); Fictiv p. 15 (1.5°) | Stricter: Tres p. 72 (2°), Erhard p. 280 (1° per 0.01 mm). Looser: Bryce vol. II p. 267 (1°), design notes PDF p. 1 (0.4° per 0.1 mm). Bayer p. 32 (1° plus 1° per 0.001 in) is stricter up to 0.05 mm of depth and looser beyond it |
| MOLD-DRAFT-SHUTOFF: 3°, 5°, design 7° | Design notes PDF p. 1 and the Word document, section Parting lines (7°, at least 5°). The 3° is from the two web pages, not re-read here | None found |
| MOLD-WALL: ranges of PP, HDPE, LDPE, PS, ABS | Bryce vol. II p. 257 Table XII-1 (all five rows match) | Fictiv p. 8 has its own table of ranges |
| MOLD-WALL for POM, PA, PC, TPU: none | See proposal 1 | |
| MOLD-WALL-UNIFORM: taper 3 : 1 | Malloy p. 66; Bryce vol. II p. 257; design notes PDF p. 3 | The Word document also limits a change to 15 % of T |
| MOLD-WALL-VAR: 25 %, 12.5 % | Bayer pp. 20-21 | None found |
| MOLD-WALL-VAR: flow leader 25 % | Bayer p. 22, low-shrink resins | Bayer p. 22: 15 % for unfilled crystalline resins (proposal 2) |
| MOLD-WALL-VAR: region under 5 % of the area | No source found: our own choice, as the rule says | |
| MOLD-THICK: T / 0.6 | No book gives the limit: our own choice, as the rule says. The reason is in Rosato p. 727 and Malloy p. 66 | |
| MOLD-CORNER: inside 0.5 x T, at least 0.8 mm | Campo p. 222 (50 %, 0.031 in); Kazmer p. 35 (50 %) | Smaller: Bayer p. 31 (about 0.15 x T for light or moderate impact), Bryce vol. II p. 260 (0.015 in). Ranges: DARCOM p. 6-5 (25-75 %), design notes PDF p. 10 (25-60 %) |
| MOLD-CORNER: outside = inside + T | Rosato p. 727; Fictiv p. 12; Bayer p. 21; Ticona p. 64; Kazmer p. 35 (150 % of T) | Bryce vol. II p. 260 gives a least outside radius of 0.125 in instead |
| MOLD-CORNER: section 1.25 x T | No source found: our own choice, as the rule says | |
| MOLD-RIB: thickness 0.6 x T | Bryce vol. I p. 246 (60 %); Fictiv p. 18 (0.5-0.6); Bralla p. 6.29 (40-60 %); Malloy p. 227 (0.4-0.8) | By resin, Bayer p. 25 Table 2-1 (least sink / slight sink): PC 50/66 %, ABS 40/60 %, unfilled PA and PBT 30/40 %, filled PA and PBT 33/50 %. Tres p. 72: PP about 40 %, filled up to 80 %. Looser: Kazmer p. 33 (under 70 %), Erhard p. 396 (0.5-0.7), Belofsky p. 523 (0.5-0.75). Stricter: Ticona p. 61 (1/2), Campo p. 213 (0.4-0.5 on show faces). DARCOM p. 6-3, glass-filled: under 0.5, or 0.7-0.9 where sink does not matter |
| MOLD-RIB: height 5 x T | Malloy p. 227 (at most 5, typically 2.5-3); Ticona p. 61 (1.5-5); Tres p. 71 (5) | Stricter: Fictiv p. 18 (2.5), Bralla p. 6.29 (2.5-3), Belofsky p. 523 (3), design notes PDF p. 5 (3), DARCOM p. 6-3 (1-1.5, glass-filled). Bayer p. 26: about 3 x the rib's own base thickness |
| MOLD-RIB: spacing 2 x T, note to 3 x T | Malloy p. 227 (2-3); Ticona p. 61, Bralla p. 6.29, Bayer p. 26 for short ribs, design notes PDF p. 6 (2) | Belofsky p. 523 (2.5) |
| MOLD-BOSS: wall 0.6 x T | Fictiv p. 19 (60 %); Tres p. 71 Fig. 3.22 (0.6) | Bayer p. 28: the rib ratios by resin. Kazmer p. 34 (70 %). Design notes PDF p. 12: under 75 %, with a sink risk over 50 % |
| Boss outside diameter: text only, no check | Campo p. 430 (2.5 x the screw) | Bayer p. 27 (2.0-2.4 x), Malloy p. 392 (2.5-3.0 x) |
| MOLD-BOSS-GAP: wall 3 mm, boss 2 x T | Design notes PDF p. 13; EMME361 slides PDF p. 46 | No book with a number was found. Bayer p. 28 only says to keep bosses off the side wall |
| MOLD-GUSSET: height 95 % | Design notes PDF p. 16; EMME361 slides PDF p. 47 | No book with a number was found |
| MOLD-GUSSET: thickness 2/3 x T, note from 1/2 | Bayer p. 30; the Word document, section Gussets | Bryce vol. II p. 255 (1/2), Kazmer p. 34 (70 %), the figures on design notes PDF p. 16 and EMME361 PDF p. 48 (0.5-0.7) |

**Searched without a result.** The private library (its machining and molding books, guides and manuals), by keyword and by meaning, for the boss-to-wall and boss-to-boss distance and the gusset height, and for a limit on the section across a corner and on the size of a pad.

## Proposed changes, for review (none is made here)

1. **Wall ranges for the unfilled engineering resins** (`OPEN-RESIN-WALL`). The lower ends are close; the upper ends are not. In mm, with Ticona converted from inches:

   | Resin | Bryce vol. II p. 257 | Ticona TDM-1 p. 58 Table 8.01 | Fictiv p. 8 |
   |---|---|---|---|
   | POM | 0.38-3.18 | 0.76-3.05 | 0.76-3.05 |
   | PA | 0.38-3.18 (crystalline) | 0.25-2.92 | 0.76-2.92 |
   | PC | 1.02-10.16 | 1.02-3.81 | 1.02-3.81 |
   | TPU | none read | 2.03-19.05 (polyurethane) | 0.64-3.18 |

   We suggest the Fictiv range for POM, PA and PC, as it lies inside the other two, and no range for TPU until the sources agree. For glass-filled grades DARCOM p. 6-5 gives only a general figure (nominal 0.100-0.180 in).
2. **Flow leader:** 15 % for unfilled crystalline resins (Bayer p. 22). Today a leader of 15-25 % in PP passes without a note.
3. **Rib and boss thickness by resin** (Bayer p. 25 Table 2-1). For unfilled nylon 0.6 x T is well over even the "slight sink" value of 40 %.
4. **Rib height:** a note from 3 x T, with 5 x T kept as the costly limit. Six sources stop at about 3 or lower.
5. **Draft by resin:** 1.5° for PS and PC (Erhard p. 280). Campo's and Bayer's general figures are lower.
6. **Texture draft:** 2° per 0.025 mm is the stricter reading (Tres p. 72). Three cited sources support 1-1.5°, so we suggest no change.

**Why.** A number with the wrong page, or with a page that says more than the rule admits, misleads whoever checks it. Limits stay as they are because a change alters findings on parts that people have already checked.

**Dropped.** Citing every book above in `data/mold/rules.json`: each finding prints its sources, so only Bayer and Ticona, already in the registry, are added to the rules. Belofsky p. 522 Fig. 16.13 for the boss wall: its 0.6 is the thickness of the rib.

**Still unchecked.**
- The web pages that these rules cite (Protolabs, Xometry, Hubs) keep their read date of 2026-12-10.
- Beaumont p. 391, the lead named in the closed crystalline question, was not read.
- MOLD-HOLE-EDGE is outside this issue and stays `source_checked: false`. DARCOM-P 706-314 p. 6-5 was read on the way and agrees with both of its limits (1 x and 3 x the diameter), so a follow-up can close `OPEN-HOLE-EDGE-PAGE`.
- The other MOLD-* rules (gates, hinges, snaps, core pins, threads, text and the mold itself) are outside this issue.

**Editions.** Already in the registry of `data/mold/rules.json`: Campo (2006), Malloy (2nd ed., 2010), Bryce vols. I and II (1996, 1997), Rosato (3rd ed., 2000), Ticona TDM-1, Fictiv (2021), DARCOM-P 706-314 (1981), the design notes (2007), EMME361 slides (2021) and the Word document (2023). The Bayer guide is KU-GE028 (2000). Used only here: Bralla (ed.), Design for Manufacturability Handbook (2nd ed., McGraw-Hill, 1999); Belofsky, Plastics: Product Design and Process Engineering (Hanser, 1995); Erhard, Designing with Plastics (Hanser, 2006); Tres, Designing Plastic Parts for Assembly (7th ed., Hanser, 2014); Kazmer, Injection Mold Design Engineering (2nd ed., Hanser, 2016).

**Cost to change.** Each proposal is a change of `limits` or of a row in `data/mold/materials.json`, with its tests. Proposals 2 to 5 also need a limit per resin family or per resin, or a second level, in the check.
