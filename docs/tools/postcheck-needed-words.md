# Post checker: words that a code needs in its block

A rigid tap with no lead, or an M61 with no tool number, stops the control in the middle of a job.
`camcraft-postcheck` finds this before the program runs. CamCraftLabs#663; the decision is in
[663-needed-words.md](../decisions/663-needed-words.md).

| Reported | LinuxCNC (Documentation 2.9.7) | PathPilot (Tormach pages) |
|---|---|---|
| G33 (thread) or G33.1 (rigid tap) with no K, the lead | error, pp. 946 and 948 | warning, Programming - 15L, pp. 10 and 11 |
| G33 or G33.1 with no axis word | error, pp. 947 and 948 | warning, Programming - 15L, pp. 10 and 11 |
| M61 with no Q | error, p. 982 | error, Programming - 1100MX, p. 21 |
| M61 with a negative Q | error, p. 982 | error, Programming - 1100MX, p. 21 |
| G52 with no axis word | error, p. 954 | reported as a code that the control does not have |
| G53 with no axis word, and no G0 or G1 in its block | error, p. 954 | warning, Post Processor Guidelines, p. 4 |
| G53 with G0 or G1 and no axis word | warning, p. 954 | warning, Post Processor Guidelines, p. 4 |
| G10 L10 or L11 with no axis word and no R, I, J or Q | error, pp. 943 and 944 | not reported: its pages ask only for the P |
| G10 L20 with no axis word | warning, p. 944 | not reported: its pages ask only for the P |

**The K does not carry over.** G33 and G33.1 stay on for the next blocks, but their K does not:

```
G33 Z-10 K1.5
Z-20            <- error: move in G33 with no K word
Z-20 K1.5       <- correct
A90             <- error: a word of any of X, Y, Z, A, B, C, U, V and W is a move
```

`rs274` says "K word missing" for a later block with X, Y, Z, A, B or C. It could not settle U, V and W:
the standalone `rs274` has no such axes and refuses the letter itself. For them the error rests on the
page, which asks for the K, and on the other six letters.

**Why some are warnings.** The PathPilot words of G33 and G33.1 are on the page of the lathe, and this
checker reads mill programs. `G0 G53` with no axis word is against the page, but `rs274` takes it. It
refuses a G53 alone, also when G0 is on. For PathPilot the page asks for the word and does not say
that the control stops. `rs274` refuses a G10 L10 or L11 with nothing to set, and takes a G10 L20 with
only a P.

## Haas cycles

All are warnings: the page asks for the word and does not say that the control stops. The pages are those of
the Haas Mill Operator's Manual, Next Generation Control, 96-8210.

| Reported | Page |
|---|---|
| G74 or G76 with no Z | p. 405 |
| G77 with no Z | p. 407 |
| G150 with no Z, or with no Q | p. 433 |
| G174 or G184 with no axis word | p. 447 |

G74, G76 and G77 stay on, and their Z with them. The Z is asked for only where no canned cycle is on, or may
be: after a G0, a G80 or the start of the program. A code alone in its block is not reported, because its
words can come in the next block, and nothing is reported in G18 or G19, where the depth is not Z.

FANUC: not covered.

## What it does not see

- A K of 0: `rs274` takes it.
- An R in a G10 L20: `rs274` refuses it, and no fact says so. With no axis word the block has its warning.
- On Haas, a missing F or D (the control can have it from an earlier block), a G12 or G13 with no Z (the tool
  can be at depth), a G150 with no X or Y (the tool can be at the start hole), and a G174 or G184 that names
  some of X, Y and Z.
- An M61 with a fraction (`M61 Q1.5`): no fact refuses it, and `rs274` takes it.
- **A block with `#` or `[`.** No rule on this page evaluates such a block, not even for a word that is
  missing: `G33 Z#1` with no K has no finding, and `M61 Q#1` has none. The report lists the line as
  "macro statement, not evaluated".
- A block after a call, or in an O-word branch or loop: the motion mode is not known there. The report
  lists the call and each line of the branch or loop. After a call it lists a block with X, Y or Z, but
  not one with only A, B, C, U, V or W.
- The spindle at a thread block with no X, Y or Z (`G33 A1 K1` after M5), and the motion mode at a G53
  block with no X, Y or Z (`G53 A1` while G33 is on).
- Whether the speed times the lead is more than the axis can do.

## Compare with rs274

```sh
cd harness/postcheck-rs274/needed-words
sh ../run.sh . list.txt out/needed-words-1 linuxcnc -
```

These are our own programs: `faults.ngc` has faults that both report, `faults-axes.ngc` has a later
block of a thread with no K for each of X, Y, Z, A, B and C, `clean.ngc` has no fault, and
`warn-g53.ngc` has the G53 blocks that get a warning here and no error in `rs274`. `faults-g10.ngc`,
`warn-g10.ngc` and `clean-g10.ngc` have the G10 blocks. It needs Docker; the `postcheck_lane` job of
CI runs it.
