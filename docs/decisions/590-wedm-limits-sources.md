---
issue: 590
summary: "wire EDM limits: the Sodick and Charmilles rule files state no numeric limit, so no rule changes; all 131 `limit` facts behind them agree with their cited pages; the ROBOFIL 45 deg taper and 9999.999 mm axis ranges are what the control accepts, not what a machine can do; the machines' own taper and travel limits are listed with manual and page, book guidance apart, and what has no source is named"
---

## CamCraftLabs#590 - wire EDM taper and travel limits checked against manuals and books

**Decided.** No rule and no fact changes. The two rule files state no numeric limit: the 6 rules of `sodick-edm` and the 9 of `charmilles-wedm` ask for a word, a block of its own, a state or a program end. The numbers are in the facts behind them (`data/ncfacts/sodick-edm.jsonl`, 28 `limit` claims; `charmilles-wedm.jsonl`, 103). All 131 were compared with the page that they cite, and all agree.

What the facts lack is the difference between what the control accepts and what a machine can do. It is recorded here, so that a later taper or travel check uses the second and not the first.

Page numbers below are printed pages; "PDF" marks a PDF page. Every page was opened for this issue.

### 1. Taper and travel limits in the facts

All are ranges that the control accepts. The manual says that its table of word ranges disregards what the machine can physically do (ROBOFIL programming manual, p. 1.4).

| Fact (`charmilles-wedm`) | Value | Source | Result |
|---|---|---|---|
| `T`, taper angle | -45 to +45 deg | programming manual pp. 1.4, 2.22 | agrees; control range, not a machine limit |
| `X`, `Y`, `U`, `V`, `Z` | -9999.999 to +9999.999 mm | programming manual p. 1.5 | agrees; control range, not a travel |
| wire offset | up to 999.999 mm, either sign | programming manual p. 2.16 | agrees |
| smallest angle step | 0.00001 deg | programming manual p. 1.6 | agrees; p. 2.22 gives 0.001 deg for the taper angle, and p. 1.6 has a setting that coarsens the step to 0.001 |
| taper extension kit | up to 45 deg | options manual, section "Extension for taper angle", p. 3 | agrees; ROBOFIL 240, 440, 240cc, 440cc only, and only with the kit (the option table on p. 0.6 marks it for the 240SL and 440SL too: `1090-robofil-sl-taper-kit.md`) |

`sodick-edm` has no taper or travel limit among its facts.

The other 126 claims are ranges of program words, cutting conditions, macros and messages. Each keeps the source and PDF page in its own line:

| Manual | `limit` claims, all kinds |
|---|---|
| Sodick Mark 21/25 Machine Operation, 1998 | 14 |
| Sodick LN1W/LN2W training manual 6300015, January 2012 | 14 |
| ROBOFIL 240SL to X90 programming manual 205 976 110, ver. H, 11.2005 | 45 |
| ROBOFIL 240SL to X90 options manual 140 000 392, ver. H, 07.2004 | 3 |
| FI X40 programming manual 205 976 210, 01.2008 | 24 |
| ROBOFIL 190 to 510P NC manual 205 952 110, ver. F, 12.1999, parts 1, 2, 3 | 12, 11, 2 |
| ROBOFIL 300/310/500/510 pocket guide | 6 |

### 2. Limits of the machines, from their manuals

These are properties of a model. None is in the facts or the rules yet.

**Sodick, Mark 21/25** (same 1998 manual):

- The taper angle must stay at or under 30 deg. Within that, the limit is arctan(U travel per side / (part thickness + 0.800 in)) (p. 8-2).
- U travel per side: A320D and A530D 0.980 in, AP350 and AP500 1.380 in, A325 1.550 in (p. 8-2; the A325 is in the Mark 25 version of the manual only).
- The flushing nozzle limits the angle too. The 6 mm nozzle is given as good to 12 deg on p. 1-3 but to 10 deg on p. 8-14. The manual disagrees with itself; 10 deg is the safe reading. 10 mm goes to 20 deg, 12 mm to 30 deg (p. 8-14).

**Sodick, LN1W/LN2W** (AQ400L, AQ600L, AD360L):

- The same formula, but at most 15 deg with the standard guides (p. 65).
- Nozzles: 6 mm to 10 deg, 10 mm to 20 deg; larger ones, not supplied with the machine, to 30 and 45 deg (p. 4). A nozzle that clears the wire does not lift the 15 deg of the standard guides. Page 74 is stricter for the 10 mm nozzle: a larger one above 15 deg.

**Charmilles ROBOFIL**, travels in mm:

| Model | X / Y / Z | U / V | Taper, at part height | Source |
|---|---|---|---|---|
| 190 | 250 / 160 / 150 | 40 / 160 | 10 deg at 100 | maintenance manual 205 964 540, ver. B, 08.2000, p. 6.15 |
| 290P | 400 / 250 / 200 | 400 / 250 | 30 deg at 200 | same, p. 6.17 |
| 310P | 400 / 250 / 400 | 400 / 250 | 30 deg at 400 | same, p. 6.19 |
| 510P | 700 / 400 / 400 | 700 / 400 | 30 deg at 400 | same, p. 6.21 |
| 330F | 400 / 300 / 400 | 500 / 400 | 30 deg, no height given | training manual 5 942 370, ver. B, 08.98, p. 1.15 |

The training manual (p. 1.15) gives the F models 290F, 310F and 510F the same travels and angle as the P models of the same number.

**ROBOFIL 240 and 440** (technologies manual 205 975 570, ver. C, 03.2003):

- At most 30 deg, because of the guides and nozzles (p. 2.5). The 45 deg kit of section 1 is the exception.
- Each cutting technology has its own limit, from 3 to 30 deg by wire and material (p. 1.12). The standard nozzle pair is for under 10 deg (p. 2.19).
- Part height at most 220 mm on the 240 and 400 mm on the 440 (p. 1.4).

On the ROBOFIL 190 to 510P control, sharp-corner and constant-radius taper (G29, G30) tilt the wire more in a corner than the programmed angle, and this can pass the machine's limit (NC manual 205 952 110, part 2, p. 7.2.9). A check of the programmed angle alone would miss that case.

### 3. Process guidance, from the books

Guidance only. It does not override a machine's manual.

| Book | Page | What it says |
|---|---|---|
| Bhattacharyya and Doloi, *Modern Machining Technology*, Academic Press, 2020 | 205 | most wire machines reach a taper between 10 and 40 deg, depending on part thickness |
| López de Lacalle and Lamikiz (eds.), *Machine Tools for High Performance Machining*, Springer, 2009 | 318, 324 | 30 deg either way is possible in a 400 mm part, less in a taller one; above 7 deg a soft wire follows the guides better |
| Geng (ed.), *Manufacturing Engineering Handbook*, McGraw-Hill, 2004 | 37.6 | treats up to 10 deg as small taper, and 15 to 45 deg as large taper work for a submerged machine |
| Sommer, *Complete EDM Handbook*, Reliable EDM (the copy read shows no year) | 42 | machines can cut tall parts at up to 45 deg |
| Fleming, *The EDM How-To Book* | 141 | defines wire EDM in its glossary and is otherwise about sinker EDM; a search of the book found no wire taper or axis travel figure |

The micro-EDM books searched (Sidpara and Malayath, 2020; Kunar, 2024) give no limit for these machines. The wire row of a capability table in the second (Kunar, *Electro-Micromachining and Microfabrication*, 2024, p. 254) has a largest angle of 150 deg, which cannot be a wire tilt; it is not used.

The books agree with the manuals: 30 deg is common, 45 deg needs special equipment, and the angle falls as the part gets thicker.

### 4. No source found

In the manuals that the library has:

- Sodick: X, Y, Z and V travel of every model, and U travel of AQ400L, AQ600L and AD360L. The travels of the Sodick machines in `data/support/machines.toml` come from CamCraft's machine files and were not checked here.
- ROBOFIL 240SL, 440SL, 240cc, 440cc, 380, X90 and FI X40: axis travels.
- ROBOFIL 380, X90 and FI X40: the largest taper angle without options.

**Why.** A program with `T40.` is inside the control's range and still outside what a ROBOFIL 240 can cut without the kit. Reading the range as a machine limit would pass a bad program.

**Dropped.** A taper or travel rule in this PR. The issue asks for a check of existing limits, and there is none to change. Such a rule also needs the machine model, the part thickness and the guides or nozzles fitted, which the posted program does not reliably say. A fixed ceiling, such as 30 deg on the Mark 21/25, needs no thickness but still needs the model.

Also dropped: adding the numbers of section 2 to `data/ncfacts`. They belong to machine models, while those files describe controls, and whether they go there or into machine files is a choice for a later issue. The edition of the Sodick Mark 21/25 facts stays "June 1998": the contents pages carry that date, the chapters November 1998.

**Cost to change.** A later taper check takes its numbers and pages from section 2, with the model and part thickness as inputs from the user.
