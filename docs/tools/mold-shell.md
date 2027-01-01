# mold shell

[All tools](../../README.md#utilities) · [Mold tool](mold.md)

Whether the rigid shell round a silicone mold (the mother mold) comes off (CamCraftLabs#961). It measures the bodies as they are and designs nothing. For each half of the shell it says:

- which way it comes off,
- what is in its way, and by how much,
- how much of its surface on the silicone has no draft, and on which faces.

Save each body as a file of its own (STEP, SolidCraft design or reader `.json`), all in the same coordinates. Give the halves **in the order in which they come off**:

```sh
mold shell --silicone skin.step --shell front.step --pull +y --shell back.step --pull -y
```

For a block of silicone in a tray with straight walls, the first lines are:

```
tray.json: comes off along -Z (no --pull was given for it, so this is the best of X, Y and Z)
    70 % of its surface on the silicone has less than 1 degree of draft: F9, F20, F26, F37. The half rubs along these faces until it is off
```

| Option | Meaning |
|---|---|
| `--silicone` | a piece of the silicone. Once for each piece. Must be given |
| `--shell` | one rigid piece of the shell. Once for each, in the order in which they come off. Must be given |
| `--pull` | the way off of the `--shell` before it: `+z`, `-x`, or `X,Y,Z` for any direction. Without it the best of X, Y and Z is taken |
| `--format` | `text` or `json` |

**Something in the way** is a finding (`RESIN-SHELL`, costly), one for each body that is in the way of a half. The number is how far that body must go to the side until the half can pass. For a rib of the shell in a groove of the silicone it is the depth of the groove.

- **The silicone** is soft and can give way. No source gives an undercut that it lets go, so every place is a finding, and you judge the number.
- **A later half** is rigid. The half does not come off this way while the other one is in place. Try the other order.

**No draft** is no finding, because no source gives a draft for the shell. Less than 1 degree counts as none; that is our own cut. A place that leans the wrong way counts too: the half catches on it. When it is in the way by more than 0.2 mm, it is also a finding. A face is in the list when more than half of its surface on the silicone is so. A half round shell always has a little of it, along its two edges.

**What it does not say.**

- Whether the silicone tears or the shell breaks. It shows the size and the place.
- Whether a half can come off by tilting it, or in two moves. Each half goes in one straight line.
- Anything in the way by 0.2 mm or less. The reader's mesh lies up to 0.1 mm off a round face, for each of the two bodies, so this is not told from the mesh. A straight wall that leans the wrong way by less than that over its whole height is no finding either; it is in the share with no draft, and its face is in the list.
- The number is found on points. On flat faces it is good to a few hundredths of a millimeter on a small body, and to about 0.2 % of the body's size on a large one; on round faces to about 0.2 mm. A very small hook on a large body can fall between the points: they are about 0.5 mm apart on a small body, and farther on a large one.
- The height of a rib whose tip is turned up. The number is measured to the side only, also when the silicone must climb over the tip. A ledge steeper than 75 degrees counts as a wall, and the number can then be the way along the rib to its end.
- How the silicone itself comes off the part. That is [`mold stretch`](mold-stretch.md). The silicone and the inserts are in [`mold finished`](mold-finished.md).

It is not in the Moldability panel yet. The decision is in [decisions/961-mother-mold.md](../decisions/961-mother-mold.md).
