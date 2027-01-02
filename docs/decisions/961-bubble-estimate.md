---
issue: 961
summary: "mold bubbles gives two bubble sizes and a gap width from viscosity, pot life and density, as an estimate and not a finding; the reported specific gravity stands in for the liquid's density"
---

## CamCraftLabs#961 - Small bubbles and narrow gaps, from viscosity and pot life

**Decided.** A command of its own, `mold bubbles`, that takes a depth and a liquid and no part.

1. Two sizes, not one: Stokes' speed for a bubble whose surface does not move, and the speed of Hadamard and Rybczynski, one and a half times as fast, for a clean one. Which holds for a silicone is not known.
2. The viscosity is taken as constant at the data sheet's mixed value. It really rises, so the smaller size is a floor for what stays and the larger one is no promise.
3. It is no finding and has no severity: no source gives a bubble size that is allowed.
4. A missing value is named, and no number is given. It is never filled in from another product.
5. The reported specific gravity is used as the liquid's density. [961-silicone-grade-data.md](961-silicone-grade-data.md) says that the bulletin does not name its phase. The sizes go with one over the square root of the density, so 10 % off in the density is about 5 % in the size, much less than the space between the two sizes (22 %). `--density` replaces it.
6. Flow with a Reynolds number over 1 is refused. That cut is our own.
7. The same time and depth give the narrowest upright gap that the liquid runs through by its own weight (flow between two plates), with the air free to leave at the bottom. The gap starts at the surface of the liquid and goes down the whole depth, so only the liquid in it pushes. With liquid standing over the gap a narrower one can fill: the text and the guide say so, and that width is not worked out. Wetting is left out.

8. **After a review of the whole estimate (2026-12-29).** Nothing in the three formulas changed. Added, each from the same sources:
   - `--over`: a gap under a layer of the liquid. The flow between the plates has the layer's pressure at its top, so the front at the depth `x` moves `(1 + h/x)` times as fast. Integrated: the time to the length `L` is `(L - h ln(1 + L/h)) / k`.
   - `--vacuum` with `--vacuum-time`: a bubble in a vacuum before the pour has Boyle's size and the slower of the two speeds. The pressure is the absolute one that is left, in mbar: near a full vacuum a pressure "below the atmosphere" would have to be known to a hundredth of a bar.
   - Of a range in the table, the size that stays is worked out from the thin end and the other numbers from the thick end. Before, all three used the thick end, which made "does not get out" too large a claim.
   - The texts no longer say that a gap "is not filled": the width is a rough guide, and what moves it each way is named. The line on pressure says that pressure makes bubbles smaller and slower and lets air dissolve; that it does not help them out; and that the dissolving is not worked out (it needs the solubility and the diffusion of air in each liquid, which no data sheet of ours gives).
   - The line on silicones that get thinner when stirred was the wrong way round: a rising bubble shears the liquid far less than a viscometer, so such a liquid is thicker for the bubble.
   - "About a fifth larger" for a viscosity that doubles: with `μ = μ0 2^(t/T)` the bubble rises `(1 - 1/2) / ln 2 = 0.72` of the way, so the size grows by `sqrt(1 / 0.72) = 1.18`. The doubling is an example and no maker's definition of pot life.

   Not added, because no source that we read gives a number for these liquids: bubbles that cling to a surface, walls close to the bubble, many bubbles together, a yield stress (the filled mixes), vibration, and the change with temperature.

**Why.** The issue asks for the smallest bubble that can rise out before the material sets, and for gaps too narrow to fill in that time. The three formulas are the usual ones of slow flow. Each link is to the version that was read.

| Formula | Source and place | From the source to the formula |
|---|---|---|
| `g d² ρ / (18 μ)`, surface that does not move | D. Duque (editor), *Notes on Fluid Mechanics*, UPM Madrid, chapter "The overdamped limit", section [Creeping flow past a sphere](https://github.com/ddcampayo/Fluid_Mechanics/blob/84cb481d975fc2d75f899833b4324ec5f1386e3c/creeping.tex), the Stokes drag law at its end: drag `6π μ R u` | The drag is equal to the lift `(4/3)π R³ ρ g`, with `d = 2R` |
| `g d² ρ / (12 μ)`, clean gas bubble | MFC, *Comprehensive Equations Reference*, section 6.2, table row [Drag](https://github.com/MFlowCode/MFC/blob/fdb58e524bc6407ddf4afd8c43ae254e894793b2/docs/documentation/equations.md?plain=1#L602): factor 4 for a surface that slips freely, 6 for one that does not | The same balance with `4π μ R u` |
| the same, second source | Gerris examples, [Spherical bubble rise in a quiescent bath](https://github.com/comphy-lab/Gerris/blob/a22aaffc23e35a0c9372cf1afdc80eecfe073b90/src/gerris-stable/doc/examples/bubble/bubble.gfs), the equation for `U/U_c` in the description | The density and the viscosity of the gas go to zero beside those of the liquid |
| `g w² ρ / (12 μ)`, flow between upright plates | Duque, chapter "Simple solutions to the NS equations", section [Poiseuille flow, Planar flow](https://github.com/ddcampayo/Fluid_Mechanics/blob/84cb481d975fc2d75f899833b4324ec5f1386e3c/Poiseuille.tex), the mean velocity | The source's constant push per mass `c` is the weight, `g`; its `ν` is `μ/ρ` |

MFC names the first papers: Stokes, *Trans. Cambridge Phil. Soc.* 9 (1851), 8-106; Hadamard, *Comptes Rendus* 152 (1911), 1735-1738; Rybczynski, *Bull. Acad. Sci. Cracovie* A (1911), 40-46. We did not open those three. `g` is 9.80665 m/s², exact: NIST, CODATA value [standard acceleration of gravity](https://physics.nist.gov/cgi-bin/cuu/Value?gn).

**What the sources assume, and where it shows here.** Inertia is left out: the refusal over a Reynolds number of 1 (6). One round bubble in liquid without walls: many bubbles together, and a bubble near a wall or in a narrow gap, are not covered. Steady flow at one viscosity: (2). The plates' flow is steady, layered and at rest at both walls, with no difference in pressure from top to bottom: (7). Only the formulas were taken; Gerris is GPL, and none of its code or text is used.

**Dropped.** An option of `mold air`: the bubble estimate needs no mesh, and that check says that it reads the shape alone. The depth from the part's height: it leaves out the silicone over the part, so it would give too small a size.

**Cost to change.** More grades need only rows in `data/mold/materials.json` with `mixed_viscosity` (cP), `pot_life` and `specific_gravity`. A viscosity that rises with time, or with temperature, needs data that the sheets do not give.
