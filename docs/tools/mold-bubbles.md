# mold bubbles

[All tools](../../README.md#utilities) · [Mold tool](mold.md)

Which small bubbles rise out of a mold silicone or a casting resin before its pot life ends, and how narrow a gap it still fills (CamCraftLabs#961). It needs no part, only how deep the liquid stands:

```sh
mold bubbles --silicone mold-star-30 --depth 50
```

```
Smooth-On Mold Star 30 (grade reference): 12500 cP, pot life 45 min, 1.12 g/cm3 (Smooth-On, Mold Star 15 SLOW, 16 FAST, 30 technical bulletin, PDF p. 1, ...), 50 mm deep
From the bottom, a bubble smaller than about 0.50 mm does not get out before the pot life ends. One larger than about 0.62 mm can. Between the two it depends on how clean the bubble's surface is.
An upright gap that starts at the surface of the liquid and is narrower than about 0.50 mm is not run through down to that depth in this time by the weight of the liquid in it alone, with the air free to leave at the bottom. Take it as a rough guide and not as a limit. ...
```

The fast grade of the same series, Mold Star 16 FAST (pot life 6 min), keeps bubbles up to 1.34 mm at the same depth.

| Option | Meaning | Default |
|---|---|---|
| `--depth` | how deep the liquid stands, mm: for a silicone the part and the layer over it. The gap width is for a gap that starts at the surface, not for one under that layer | must be given |
| `--silicone` | a silicone of [the material table](silicone-grade-data.md) | none |
| `--viscosity` | mixed viscosity, cP (the same as mPa·s) | the table's value |
| `--pot-life` | pot life, min | the table's value |
| `--density` | density of the liquid, g/cm3; the net weight and the volume on the label give it | the table's specific gravity |
| `--pressure` | pressure while it sets, bar above the atmosphere: adds how much narrower each bubble is, and the size of the same bubbles in open air | none |
| `--over` | the layer of liquid over the top of a gap, mm: adds the narrowest gap under that layer that still fills. The gap is then `--depth` less this layer long | none |
| `--vacuum` | the pressure that is left in the chamber while the mixed liquid is degassed, mbar (absolute): adds the bubbles that the vacuum takes out. `--depth` is then how deep the liquid stands in the cup | none |
| `--vacuum-time` | how long the vacuum is held, min; goes with `--vacuum` | none |
| `--format` | `text` or `json` | `text` |

For a silicone that is not in the table, and for a resin, type the three values of its data sheet. When one is missing, the command names it and gives no number. Do not take it from another product of the same hardness: the viscosity can be twice as high.

**What it works out.** A small bubble rises at `g d² ρ / (18 μ)` when its surface does not move (Stokes), and at `g d² ρ / (12 μ)` when the surface is clean and moves with the liquid (Hadamard and Rybczynski). The bubble that just gets from the bottom to the top in the pot life gives the two sizes. A liquid runs down between two upright plates at `g w² ρ / (12 μ)` when only the liquid between the plates pushes, which gives the width of a gap that goes from the surface down the whole depth. With a layer `h` of liquid over the gap, the front at the depth `x` is pushed by `x + h` of liquid and moves `(1 + h/x)` times as fast, so it reaches the length `L` after `(L - h ln(1 + L/h)) / k`, where `k` is the speed above: 10 mm over a gap of 40 mm fills one 0.77 times as wide. In a vacuum a bubble has `p0/p` times its volume (Boyle) and rises with the same two speeds.

**What it does not say.**

- The liquid thickens during its pot life, so larger bubbles stay too. The smaller number is the firmer one: bubbles under it stay. If the viscosity doubles steadily during the pot life, both sizes are about a fifth larger (1.18 times: the bubble then rises 0.72 of the way). A maker's pot life can end at a much thicker liquid than that, so this is the least to expect.
- A data sheet gives one viscosity, normally at 23 °C and measured while the liquid is sheared. A bubble of half a millimetre that rises 50 mm in 45 min shears the liquid at about 0.04 per second, far less than a stirrer or a viscometer. So a silicone that gets thinner while it is stirred is thicker for the bubble than the sheet says, and larger bubbles stay.
- Cold makes the liquid thicker and its pot life longer, and warmth does the opposite. Type the pot life that the maker gives for your room when it gives one; the viscosity for that temperature is seldom given, so the sizes are less sure away from 23 °C.
- Of a range in the table, the size that stays is worked out from the thin end (least viscosity, longest pot life) and the size that leaves and the gap from the thick end, so each is on its safe side.
- Pressure does not help bubbles out. It makes each one smaller, so it rises more slowly: at 4 bar above the atmosphere a bubble is 0.58 times as wide. It also lets the air of a bubble dissolve in the liquid, which is the reason castings come out clear from a pressure pot. The estimate leaves that out.
- A vacuum before the pour: the number is for bubbles that keep their air (Boyle) and rise alone. It does not count air that comes out of solution, the foam that a silicone makes when it rises and falls in the cup, or the air that is stirred and poured in afterwards.
- Bubbles that cling to the master or the mold wall make the small pits on a casting. They are not covered: a bubble on a surface is held by the surface tension and can stay at a size that would rise freely.
- Plaster, concrete and metal powder in resin can hold a bubble for good. Do not use this command for them.
- The formulas are for one round bubble away from walls. Close to a wall, in a gap not much wider than itself, or among many others, it rises more slowly, so larger bubbles stay.
- The gap width is a rough guide. A gap of a part that lies under a layer of silicone fills at a narrower width: give the layer with `--over`. The thickening asks for a wider gap. From a gap that is closed at the bottom the air has to come back up through the liquid, and from a narrow one it may not: `mold air` finds such places when they face down.
- Wetting is left out. It can help or stop the liquid in a very narrow gap: under about half a millimetre the pull of the surface can be as large as the weight of the liquid in the gap.
- Air that the shape traps is `mold air`.

The sources of the three formulas, with their sections, and the decision are in [decisions/961-bubble-estimate.md](../decisions/961-bubble-estimate.md).
