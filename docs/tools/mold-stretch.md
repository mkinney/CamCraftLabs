# mold stretch

[All tools](../../README.md#utilities) · [Mold tool](mold.md)

How far a one-piece silicone mold must stretch to let the part out, beside the silicone's elongation at break (rule `RESIN-STRETCH`, CamCraftLabs#961):

```sh
mold stretch data/mold/examples/grooved-ring.brep.json --silicone mold-star-30
```

```
out of a one-piece silicone mold along -Z: 1 undercut(s) round the outside, stretch at least 25.0 %
faces F0, F3, F4 near (12.3, 10.1, 15.1): note [RESIN-STRETCH] ... at least 25.0 % over an undercut 4.04 mm deep
    measured: at least 25.0 % (a loop of 100.4 mm must let 125.6 mm pass); limit: elongation at break 339.0 % (Smooth-On Mold Star 30 ...)
```

| Option | Meaning | Default |
|---|---|---|
| `--out` | the way the part leaves the mold, through its opening (`-z`, `+x`, `X,Y,Z`) | `-z`: the master stood on the board |
| `--silicone` | a silicone of [the material table](silicone-grade-data.md); its elongation at break is shown with its source | none: no comparison |
| `--elongation` | your own silicone's elongation at break, in per cent | the table's value |
| `--format` | `text` or `json` | `text` |

**What it measures.** The part is cut across the way out. A loop of silicone round the part at one height must let every section behind it pass. It can never be shorter than the convex hull of that section, so the ratio of the two hulls is the least stretch. For round parts it is exact: (D - d) / d. Where the part stands in separate legs or posts, the silicone round each of them is measured on its own.

**What it says.**

- Each undercut round the outside: its faces, its depth and its least stretch. At or over the elongation at break it is `will fail`, below it a note.
- Faces that hold silicone in a hole, a pocket or a hollow, as a costly finding: the stretch there is not measured. This also holds for a groove in a bore beside a deeper groove outside, and for a slot between two arms.
- A silicone with no elongation in the table: the value is missing, and you can type yours.

**What it does not say.** Elongation at break is where a test strip tears. It is not a safe stretch, and no source gives a margin, so the two numbers stand side by side. A hook on one side, a sharp edge or friction asks for more than the least stretch. A mold that is cut open along one side stretches less. An undercut under 0.4 mm deep may not be seen.

The known answers are the parts of [the example set](../mold-examples.md); the decision is in [decisions/970-demolding-stretch.md](../decisions/970-demolding-stretch.md).
