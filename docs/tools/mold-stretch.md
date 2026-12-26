# mold stretch

[All tools](../../README.md#utilities) · [Mold tool](mold.md)

How far a one-piece silicone mold must stretch to come straight off the part, beside the silicone's elongation at break (rule `RESIN-STRETCH`, CamCraftLabs#961):

```sh
mold stretch data/mold/examples/grooved-ring.brep.json --silicone mold-star-30
```

```
out of a one-piece silicone mold along -Z: 1 undercut(s) round the outside, stretch at least 25.0 % to come straight off
faces F0, F3, F4 near (12.3, 10.1, 15.1): note [RESIN-STRETCH] ... at least 25.0 % over an undercut 4.04 mm deep
    measured: at least 25.0 % (a loop of 100.4 mm must let 125.6 mm pass); limit: elongation at break 339.0 % (Smooth-On Mold Star 30 ...)
```

| Option | Meaning | Default |
|---|---|---|
| `--out` | the way the part leaves the mold, through its opening (`-z`, `+x`, `X,Y,Z`) | `-z`: the master stood on the board |
| `--silicone` | a silicone of [the material table](silicone-grade-data.md); its elongation at break is shown with its source | none: no comparison |
| `--elongation` | your own silicone's elongation at break, in per cent | the table's value |
| `--format` | `text` or `json` | `text` |

**What it measures.** The part is cut across the way out. A loop of silicone round the part at one height must let every section behind it pass. A loop that stays level can never be shorter than the convex hull of that section, so the ratio of the two hulls is the least stretch of a mold that comes straight off. For round parts it is exact: (D - d) / d. Where the part stands in separate legs or posts, the silicone round each of them is measured on its own.

**What it says.**

- Each undercut round the outside: its faces, its depth and its least stretch. At or over the elongation at break it is `will fail`, below it a note.
- Faces that hold silicone in a hole, a pocket or a hollow, as a costly finding: the stretch there is not measured. This also holds for a groove in a bore beside a deeper groove outside, and for a slot between two arms. Silicone runs in through any way that is joined to the outside, however narrow or winding. A recess that opens only through the opening of the mold, so the board closes it, a sealed hollow, and a hollow that a touching second body closes hold no silicone, and are not a finding. Two round faces that touch, as a plug in a bore, count as closed only when their meshes agree; else the hollow behind them is still named.
- A part with no flat face at the opening, as a bar that lies on its side: the stretch is not measured, as a costly finding, and no number is given. In the JSON `measured` is then `false`; empty `necks` with `measured: true` say that there is no undercut round the outside. Faces between two walls of the part, as in a bore, are still named; the list of faces is not complete there, and the finding says so.
- A silicone with no elongation in the table: the value is missing, and you can type yours.

**What the number covers.** The mold comes straight off, and no side of it is peeled first. A loop that rolls off over one side first leans, and can be shorter than a level one. So a mold that you peel can need less than the "at least" here, above all over a thin flange. A `will fail` then says that the mold tears when it is pulled straight off, not that no way off exists. The tool does not work out the peeled stretch.

**The way out must be square to the face at the opening.** The part stands on that face, so no silicone lies there. A lean of up to about half a degree is taken as square: the way out is squared to the flat face at the opening, so the cuts do not lean across a ledge. That is how far a direction with two decimals can be off. An axis (`-z`, `+x`) is exact and is used as typed. So is a side with up to 5 degrees of draft that falls away by no more than about 0.12 mm, as on a thin plate. On a face that leans more, on a round end (a bar that lies on its side) and on a sharp edge, only the last point or line counts as the opening: the tool then says that the stretch is not measured and gives no number, for such a part has no face to stand on at the opening. Type the direction with more decimals, or let the part stand on a flat face.

**What it does not say.** Elongation at break is where a test strip tears. It is not a safe stretch, and no source gives a margin, so the two numbers stand side by side. A hook on one side, a sharp edge or friction asks for more than the least stretch. A mold that is cut open along one side stretches less. An undercut under 0.4 mm deep may not be seen, and a step on the outside that stands out by 0.24 mm or less is never a costly finding.

The known answers are the parts of [the example set](../mold-examples.md); the decision is in [decisions/970-demolding-stretch.md](../decisions/970-demolding-stretch.md).
