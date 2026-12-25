---
issue: 1285
summary: "Corner relief as the second fix of MACH-SHARP-CORNER: shapes `diagonal` and `side` beside `round` with one set of words in the CLI, the MCP tool and the plugin; the relief goes first when a square body fits, the intent field `square_fit` says so, or a closed pocket is deeper than the smallest tool reaches; corners without room are left with a reason; the check after the cuts judges each cut body alone"
---

## CamCraftLabs#1285 - Machinability: relieve a sharp inside corner so that a square part fits

**Decided.**

1. **Data that others read.** The machining intent of a design has a new optional field `square_fit` (true or false; [intent.schema.json](../schemas/machinability-plugin/intent.schema.json)), and `rate`'s reply gives it in `intent`. A suggestion in a rule file may have `first_when`; its one word today is `square_part`. A design or a rule file without them reads as before, and `reply_format` stays 1.
2. **One set of words** in the CLI, the MCP tool and the plugin: `shape` is `round`, `diagonal` or `side`; `wall` is `short`, `long` or the number of a face, with `side` only; `radius` is in mm.
3. **"Deeper than its corner could need"** (the issue's words for a pocket where both fixes are offered, the relief first) is read as: deeper than `max_depth_ratio` times the diameter of the smallest tool. That tool then does not reach the floor, so the corner needs a larger cutter and a larger round.
4. **"Fits with square corners"** is read as: a flat end of a body, a rectangle with four sharp outside corners, goes into the pocket and would stand on the round of the first fix. A slot as wide as its own plate is thick counts, because two such plates go into each other.
5. **A corner without room is left and named, and the others are relieved.** The fix fails only when none can be relieved. Beside the refusals of the issue, at least `min_wall` of the cut wall must stay beside a relief, or between two on one wall, so that no thin tongue is left. The wall behind a relief is measured over the whole height of the pocket, not at a few places: a hole across the part counts wherever it lies.
6. **The check judges each cut body alone.** With a key in its pocket the rating of the whole design finds walls that the key hides from the tool; the pocket is milled without the key.
7. **Faces that seal** are named by the person (`seal_faces`), and in the plugin also taken from SolidCraft's face names ("seal", "gasket", "o-ring"). The geometry alone does not show a seal.

**Why.** The geometry follows from the issue: the round has to go through the corner point, so on the diagonal its centre is one radius from the corner on the line that halves it, and to one side its centre lies in the plane of the wall that it is cut into. The radius factor 1.3 and the depth ratio are those of the round and of the rules, not new numbers. Measured with SolidCraft headless 0.61.0 on the seven made-up parts of the issue, both shapes: a square part 0.05 mm smaller on each side has no overlap and a gap of 0.05 mm (`tools/solidcraft-parts/relief/relief.py`); the round holds the same part off.

**Dropped.** (a) Refuse the whole fix when one corner has no room: the person then has to find the corners that do. (b) The relief as the first offer everywhere: it can be seen and weakens the corner, and most pockets take no square part. (c) Guess a seal from the shape of a face. (d) A relief of a corner between walls at another angle: the two shapes are drawn for a square part.

**Cost to change.** Low for the thresholds (one function each in `squarefit.rs` and `relief_room.rs`). Medium for the words and the intent field: designs, scripts and agents keep them.
