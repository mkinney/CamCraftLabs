# mold stretch

[All tools](../../README.md#utilities) · [Mold tool](mold.md)

How far a one-piece silicone mold must stretch to come straight off the part, beside the silicone's elongation at break (rule `RESIN-STRETCH`, CamCraftLabs#961):

```sh
mold stretch data/mold/examples/grooved-ring.brep.json --silicone mold-star-30
```

```
out of a one-piece silicone mold along -Z: 1 undercut(s) round the outside, stretch at least 25.0 % to come straight off
faces F0, F3, F4 near (12.3, 10.1, 15.1): note [RESIN-STRETCH] ... at least 25.0 % over an undercut 4.04 mm deep
    why: ... The stress of Smooth-On Mold Star 30 (grade reference) at 100 % stretch is 96.0 psi (0.66 MPa; ...). At 25.0 % the stress is under that value, as long as the stress rises with the stretch, which is assumed here. How far under is not worked out.
    measured: at least 25.0 % (a loop of 100.4 mm must let 125.6 mm pass); limit: elongation at break 339.0 % (Smooth-On Mold Star 30 ...), and the stretch is 7.4 % of it
```

A harder face coat with a soft backing behind it:

```sh
mold stretch data/mold/examples/grooved-ring.brep.json --silicone smooth-sil-940 --backing dragon-skin-10-slow
```

```
face coat: Smooth-On Smooth-Sil 940 (grade reference); tear strength (die B) 100.0 pli (...)
backing: Smooth-On Dragon Skin 10 Slow (grade reference); tear strength (die B) 102.0 pli (...)
... limit: face coat: elongation at break 300.0 % (...), and the stretch is 8.3 % of it; backing: elongation at break 1000.0 % (...), and the stretch is 2.5 % of it. Both layers stretch together, so the face coat sets the limit: its elongation at break is the lower one
```

| Option | Meaning | Default |
|---|---|---|
| `--out` | the way the part leaves the mold, through its opening (`-z`, `+x`, `X,Y,Z`) | `-z`: the master stood on the board |
| `--silicone` | a silicone of [the material table](silicone-grade-data.md); its elongation at break is shown with its source. With `--backing` it is the face coat, the layer on the part | none: no comparison |
| `--elongation` | your own silicone's elongation at break, in per cent | the table's value |
| `--modulus` | your own silicone's stress at 100 % stretch (its "100 % modulus"), in psi | the table's value |
| `--backing` | the silicone behind a face coat, from the same table | none: a mold of one silicone |
| `--backing-elongation`, `--backing-modulus` | the same two values for your own backing | the table's values |
| `--format` | `text` or `json` | `text` |

**What it measures.** The part is cut across the way out. A loop of silicone round the part at one height must let every section behind it pass. A loop that stays level can never be shorter than the convex hull of that section, so the ratio of the two hulls is the least stretch of a mold that comes straight off. For a round part it is (D - d) / d. That is exact only for a level loop that comes straight off, and only for the inner surface of the silicone, the one that lies on the part. Where the part stands in separate legs or posts, the silicone round each of them is measured on its own.

**What it says.**

- Each undercut round the outside: its faces, its depth and its least stretch. At or over the elongation at break it is `will fail`, below it a note.
- Faces that hold silicone in a hole, a pocket or a hollow, as a costly finding: the stretch there is not measured. This also holds for a groove in a bore beside a deeper groove outside, and for a slot between two arms. Silicone runs in through any way that is joined to the outside, however narrow or winding. A recess that opens only through the opening of the mold, so the board closes it, a sealed hollow, and a hollow that a touching second body closes hold no silicone, and are not a finding. Two round faces that touch, as a plug in a bore, count as closed only when their meshes agree; else the hollow behind them is still named.
- A part with no flat face at the opening, as a bar that lies on its side: the stretch is not measured, as a costly finding, and no number is given. In the JSON `measured` is then `false`; empty `necks` with `measured: true` say that there is no undercut round the outside. Faces between two walls of the part, as in a bore, are still named; the list of faces is not complete there, and the finding says so.
- A silicone with no elongation in the table: the value is missing, and you can type yours.
- The stretch as a share of the elongation at break, such as "7.4 % of it". It is a plain number: the tool has no share that it calls safe.
- An undercut that asks for no stretch, as on a post that leans: the silicone is held on one side there, and a level loop gets past by moving sideways without getting longer. The finding says so in place of "0.0 %".

**Face coat and backing.** A mold can have a harder silicone brushed or poured on the part as a thin face coat, and a soft, stretchy one behind it. Give the face coat with `--silicone` and the backing with `--backing`. Both layers stretch together, by the same per cent. Each is compared with its own elongation at break, so the one with the lower value sets the limit; that is mostly the harder face coat. The finding names both layers with their numbers and says which one sets the limit. At or over the value of either layer it is `will fail`. A layer with no value is said to be missing, and the other one is still compared.

**The stress.** A data sheet gives the stress at 100 % stretch, and calls it the 100 % modulus. It is one point of the silicone's curve, not a stiffness. So the tool uses it only in the range that it covers:

- Under 100 % stretch: the stress is under the sheet's value, in psi and MPa. This holds as long as the stress rises with the stretch, and the tool says that it takes this for granted. How far under is not worked out.
- At 100 %: it is the sheet's value.
- Over 100 %: no stress is given, because the sheet's value does not reach that far.

The value is never scaled to another stretch. With a face coat and a backing each layer has its own sentence. In the JSON each undercut has `stress_under_psi` and `backing_stress_under_psi`, empty over 100 % and with no value.

**The tear strength.** The line of each silicone shows the tear strength of its data sheet (die B, in pli), when the table has one in that unit: one in kN/m, as the Siraya Defiant rows have, is left out. It is shown as it is and compared with nothing.

**What the number covers.** The mold comes straight off, and no side of it is peeled first. A loop that rolls off over one side first leans, and can be shorter than a level one. So a mold that you peel can need less than the "at least" here, above all over a thin flange. A `will fail` then says that the mold tears when it is pulled straight off, not that no way off exists. The tool does not work out the peeled stretch.

**The way out must be square to the face at the opening.** The part stands on that face, so no silicone lies there. A lean of up to about half a degree is taken as square: the way out is squared to the flat face at the opening, so the cuts do not lean across a ledge. That is how far a direction with two decimals can be off. An axis (`-z`, `+x`) is exact and is used as typed. So is a side with up to 5 degrees of draft that falls away by no more than about 0.12 mm, as on a thin plate. On a face that leans more, on a round end (a bar that lies on its side) and on a sharp edge, only the last point or line counts as the opening: the tool then says that the stretch is not measured and gives no number, for such a part has no face to stand on at the opening. Type the direction with more decimals, or let the part stand on a flat face.

**What it does not say.**

- The per cent is the mean stretch of the innermost loop of silicone. At a corner, at an edge and where the silicone rubs on the part, it is more in that place.
- The thickness of the silicone is left out. The inner surface must reach the same length whatever the wall, so the per cent holds there. But a thick block needs far more force than a thin skin, and may not open by hand at all. The tool does not work out that force.
- Elongation at break is where a smooth test strip tears when it is pulled one way. It is not a safe stretch, and no source gives a margin, so the two numbers stand side by side. A mold with a nick or a sharp inside corner tears at far less. That is what the tear strength of the data sheet is about.

A hook on one side, a sharp edge or friction asks for more than the least stretch. A mold that is cut open along one side stretches less. An undercut under 0.4 mm deep may not be seen, and a step on the outside that stands out by 0.24 mm or less is never a costly finding.

The known answers are the parts of [the example set](../mold-examples.md); the decision is in [decisions/970-demolding-stretch.md](../decisions/970-demolding-stretch.md).
