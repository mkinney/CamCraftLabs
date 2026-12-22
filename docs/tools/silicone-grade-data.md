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
to the uncured mixture; specific gravity is not a confirmed liquid-density input
for a bubble-rise calculation.

This delivers reference data only for CamCraftLabs#961. The other silicone
families and casting resins still need grade data. Bubble rise, pressure,
pocket geometry, demolding stress, finished-mold checks and the silicone plugin
process remain to be implemented. No rheology or demolding verdict is produced
from these records.
