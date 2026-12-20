---
issue: 663
summary: "Post checker, PathPilot: a G38 probe move that turns A, B or C in G91 is an error, and so is one with no X, Y or Z word; an absolute A, B or C word is listed, not refused, because the checker keeps no rotary position"
---

## CamCraftLabs#663 - Post checker: the axis words of a probe move

An addition to [663-probe-and-cycle-return.md](663-probe-and-cycle-return.md). It listed the PathPilot alarm for a rotary axis in a probe move as dropped. This PR adds that alarm for G91 moves.

### A probe move that turns a rotary axis (PathPilot)

**Decided.** On PathPilot (Programming - 1100MX, p. 11) a G38.2 to G38.5 move that turns a rotary axis is an error (`probe-rotary`). In G91 an A, B or C word is the turn itself, so a word other than zero is refused, whatever the start. In G90, or with the distance mode not known, the word is allowed when the axis is already at that position. The checker does not follow A, B or C, so it lists the line as not checked instead of guessing. The check also runs for a block that has no probe code but is in G38 mode.

**Why.** The fact was in `data/ncfacts` and no rule used it. A G91 probe move with an A word passed with an empty report.

**Dropped.** Following the rotary position. Every place that forgets X, Y and Z (tool change, work offset, G28, G30, G53, G92, a call, a probe move) would have to forget A, B and C too. One missed place would make a stale position, and a stale position gives a false error. The G91 case needs no position. LinuxCNC is not changed: its facts for G38 do not refuse a rotary axis.

**What it can miss.** An absolute probe move with an A word that differs from where A is.

**Cost to change.** One rule in the binding.

### A probe move with no X, Y or Z word (PathPilot)

**Decided.** On PathPilot (the same page) a probe move whose block has no X, Y or Z word is an error (`probe-linear-axis`), for example `G38.2 A10` or `G38.2 F50`. A block in G38 mode with no axis word and no probe code is not a move and is not checked.

**Why.** Such a block was not a move for the walk, so no probe check saw it, and `G38.2 A10` passed with an empty report.

**Cost to change.** One rule in the binding.

### Coverage

Both rules are in the "probe moves" category. Haas and FANUC still show it as not covered. CamCraft's public goldens for the four controls give no new finding.
