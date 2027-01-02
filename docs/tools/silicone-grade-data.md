# Silicone grade reference

[All tools](../../README.md#utilities) · [Mold tool](mold.md)

For a first comparison of the Mold Star grades, use the table below or download
[the material data](../../data/mold/materials.json). The `mold-star-15-slow`,
`mold-star-16-fast` and `mold-star-30` rows keep each grade's properties together.
The existing `mold-star` family row remains the mold generator's choice.
These reference rows are not added to the generator's process lists.

| Property | 15 SLOW | 16 FAST | 30 |
|---|---:|---:|---:|
| Mixed viscosity, cP | 12500 | 12500 | 12500 |
| Specific gravity (relative to water) | 1.18 | 1.18 | 1.12 |
| Pot life, min | 50 | 6 | 45 |
| Stress at 100% elongation, psi | 55 | 55 | 96 |
| Elongation at break, % | 440 | 440 | 339 |
| Tensile strength, psi | 400 | 400 | 420 |
| Die B tear strength, pli | 88 | 88 | 88 |

Source: [Smooth-On technical bulletin, PDF page 1](https://www.smooth-on.com/tb/files/MOLD_STAR_15_16_30_TB.pdf),
read 2026-12-22. The table specifies 23 °C and seven days for the cured
properties. Specific gravity is retained as a ratio to water; the table does not
explicitly identify its liquid or cured phase. The tear number uses the Die B test and must keep
that test designation when compared with another material.

Equal `min` and `max` in the JSON mean a published nominal point, not a
manufacturing tolerance or guaranteed bound. `modulus_100` means tensile stress
at 100% extension; it is not a linear elastic modulus and must not be used to
extrapolate stress at arbitrary extensions. Elongation at break is a reported
failure property, not an allowable demolding strain. Mixed viscosity refers
to the uncured mixture; specific gravity is not a confirmed liquid density.
[`mold bubbles`](mold-bubbles.md) takes it as one for its estimate, and
[`mold stretch`](mold-stretch.md) shows the elongation at break beside the
stretch of a part.

## Dragon Skin, Dragon Skin NV, Smooth-Sil and Mold Max

One row for each grade, read from the technical table on PDF page 1 of each bulletin on
2026-12-29, with the same keys, units and conditions (23 °C, seven days) as the Mold Star rows.
The ids are the names in lower case with hyphens, such as `dragon-skin-10-slow`,
`dragon-skin-20-nv` and `smooth-sil-936`.

| Grade | Mixed viscosity, cP | Specific gravity | Pot life, min | Tensile, psi | Stress at 100%, psi | Elongation at break, % | Die B tear, pli |
|---|---:|---:|---:|---:|---:|---:|---:|
| Dragon Skin 10 Very Fast | 23000 | 1.07 | 4 | 475 | 22 | 1000 | 102 |
| Dragon Skin 10 Fast | 23000 | 1.07 | 8 | 475 | 22 | 1000 | 102 |
| Dragon Skin 10 Medium | 23000 | 1.07 | 20 | 475 | 22 | 1000 | 102 |
| Dragon Skin 10 Slow | 23000 | 1.07 | 45 | 475 | 22 | 1000 | 102 |
| Dragon Skin 10 AF | 23000 | 1.07 | 20 | 475 | 22 | 1000 | 102 |
| Dragon Skin 15 | 21000 | 1.07 | 40 | 537 | 40 | 771 | 112 |
| Dragon Skin 20 | 20000 | 1.08 | 25 | 550 | 49 | 620 | 120 |
| Dragon Skin 30 | 20000 | 1.08 | 45 | 500 | 86 | 364 | 108 |
| Dragon Skin 10 NV | 6000 | 1.07 | 15 | 400 | 27 | 663 | 90 |
| Dragon Skin 20 NV | 4000 | 1.09 | 6 | 440 | 41 | 672 | 138 |
| Dragon Skin 25 NV | 5000 | 1.10 | 10 | 490 | 66 | 616 | 139 |
| Smooth-Sil 935 | 40000 | 1.18 | 45 | 650 | 170 | 300 | 115 |
| Smooth-Sil 936 | 21000 | 1.21 | 60 | 550 | 180 | 500 | 110 |
| Smooth-Sil 940 | 35000 | 1.18 | 30 | 600 | 200 | 300 | 100 |
| Smooth-Sil 945 | 30000 | 1.24 | 25 | 700 | 260 | 320 | 120 |
| Smooth-Sil 950 | 35000 | 1.24 | 45 | 725 | 272 | 320 | 155 |
| Smooth-Sil 960 | 30000 | 1.25 | 45 | 650 | 280 | 270 | 110 |
| Mold Max 10 | 15000 | 1.15 | 45 | 473 | 35 | 529 | 100 |
| Mold Max 20 | 25000 | 1.18 | 45 | 555 | 49 | 512 | 110 |
| Mold Max 25 | 25000 | 1.18 | 60 | 577 | 80 | 375 | 130 |
| Mold Max 30 | 25000 | 1.18 | 45 | 577 | 110 | 300 | 125 |
| Mold Max 40 | 45000 | 1.14 | 45 | 550 | 190 | 250 | 120 |

Sources: Smooth-On technical bulletins, PDF page 1 of each:
[Dragon Skin series](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf),
[Dragon Skin NV series](https://www.smooth-on.com/tb/files/DRAGON_SKIN_NV_SERIES_TB.pdf),
[Smooth-Sil series](https://www.smooth-on.com/tb/files/SMOOTH-SIL_SERIES_TB.pdf),
[Mold Max series](https://www.smooth-on.com/tb/files/Mold_Max_Series_TB.pdf) (tin-cure; its pot life stands under the table: 45 min, and 60 min for Mold Max 25).
The tables were read as pictures of the page, row by row: a text copy of these tables puts the
values of one grade beside the name of another. The existing `smooth-sil` family row remains the
mold generator's choice, and none of the new rows is in a process list.

## BBDINO

Five rows from the maker's comparison chart (the picture on its product pages, read 2026-12-29):
`bbdino-0030`, `bbdino-super-elastic` (6 to 8A), `bbdino-15a`, `bbdino-18-20a` and `bbdino-30a`.

| Grade | Elongation at break, % | Tensile strength, kgf/cm2 | Working time at 23 °C, min |
|---|---:|---:|---:|
| 00-30 | 1000 | "weak", no number | 30 |
| Super Elastic 6 to 8A | 1000 | 30 | 30 |
| 15A | 950 | 35 | 30 |
| 18 to 20A | 950 | 40 | 30 |
| 30A | 900 | 50 | 30 |

The chart names no test method and gives no viscosity, density, stress at 100 % or tear strength,
so [`mold bubbles`](mold-bubbles.md) names the missing values for these grades and takes the ones
that you type. They are not filled in from another silicone of the same hardness: Mold Star 30 and
Mold Max 30 are both 30A, at 12,500 and 25,000 cP. The tensile strength stays in the chart's unit.
The elongations are the maker's figures, and for the harder grades above those of other makers'
silicones of the same hardness; no margin is applied to them, as to any other.

**To follow:** a bench measurement of the Super Elastic's density, its mixed viscosity over the
working time and its real working time is planned by the user who asked for these checks. Its
values will be added as one person's measurement, marked as such, when it is done.

## Siraya Tech Defiant

Three rows, `siraya-defiant-10`, `siraya-defiant-15` and `siraya-defiant-25`, from the maker's
[technical data page](https://siraya.tech/pages/siraya-tech-defiant-technical-sheet-10a-15a-25a)
and its three user manuals, read 2026-12-29. Pot life and cure time are given at 25 °C; no test
method is named.

| Grade | Mixed viscosity, cP | Density | Pot life, min | Tensile, MPa | Stress at 100%, psi | Elongation at break, % | Die B tear, kN/m |
|---|---:|---:|---:|---:|---:|---:|---:|
| Defiant 10 | 6000 | 1.1 | 15 | 4.5 | 28 | 650 (manual); 800 (page) | 12 |
| Defiant 15 | 9000 | 1.1 | 15 | 5.5 | 35 | 550 (manual); 650 (page) | 15 |
| Defiant 25 | 12000 | 1.1 (page); 1.12 (manual) | 15 | 6 | 45 | 550 (page); 850 (manual) | 20 |

- **The two sources disagree on the elongation at break**, and not in one direction. Both values
  are in the row (`min` and `max`) with a note, and [`mold stretch`](mold-stretch.md) uses the
  lower one. Which is right is not known; a test by the user who asked for these checks is planned.
- The page prints the unit of the viscosity as `pcs`. It is read as cP.
- The safety data sheets give a density of 1.11 to 1.15. The rows keep the 1.1 of the technical
  data page, which is the value beside the viscosity.
- The tensile strength is in MPa and the tear strength in kN/m, as the maker gives them. Smooth-On's
  are in psi and pli: convert before comparing (1 pli = 0.175 kN/m).

Still without grade rows (CamCraftLabs#961): the casting resins, which need a mixed viscosity: the
maker's server did not give out the Smooth-Cast 300 bulletin on 2026-12-29.
