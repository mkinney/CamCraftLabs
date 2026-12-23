# Post checker: M codes that share a block

`camcraft-postcheck` checks the M codes of each block in two ways: how many there are, and whether two
of them belong to one modal group. All findings are errors. CamCraftLabs#663; the decision is in
[663-m-codes-in-block.md](../decisions/663-m-codes-in-block.md).

## How many

| Control | M codes in one block | Source |
|---|---|---|
| Haas NGC | 1 | 96-8210, p. 467 |
| FANUC 0i-F | 1, or 3 when parameter 3404#7 is 1 | B-64697EN/01, p. 257 |
| LinuxCNC | 4 | LinuxCNC Documentation 2.9.7, p. 920 |
| PathPilot | 4 | Tormach Knowledge Base, Programming - 1100MX, p. 1 |

`S5000 M3 M8` is therefore an error on Haas: put the M8 in its own block. On FANUC it depends on a
parameter that the program does not show, so it is an error too, and the message gives both numbers.

## Two of one group

LinuxCNC and PathPilot refuse two M codes of one modal group in a block.

| Group | LinuxCNC (pp. 920, 924) | PathPilot (pp. 1, 4) |
|---|---|---|
| program stop | M0, M1, M2, M30, M60 | the same |
| spindle | M3, M4, M5 | the same |
| coolant | M7, M8, M9 | M9 with M7 or M8 |
| tool change | M6 twice | no group fact |
| inputs and outputs | M62 to M68 | no group fact |
| override switches | M48, M49 | no group fact for M49 |

**M7 with M8.** Mist and flood can be on together, but LinuxCNC takes them in two blocks only: `rs274`
refuses `M7 M8`. On PathPilot this pair is not reported: its page says that both can be on together, and
no run has shown whether one block may start both. Two blocks are safe on both controls.

## What it does not see

- A block with an expression (`M3 M#1`), or inside an O-word branch or loop: it is listed as not checked.
- The words of a macro call (G65, G66): they are arguments of the called program.
- M19, M61, and M100 to M199 on LinuxCNC count towards the four, but no group rule names them.
- An M code that must stand alone on Haas or FANUC for another reason: no stored fact says so.

## Compare with rs274

```sh
cd harness/postcheck-rs274/m-words
sh ../run.sh . list.txt out/m-codes-1 linuxcnc -
```

These are our own programs: `faults.ngc` has one fault in a block, `clean.ngc` has none.
It needs Docker; the `postcheck_lane` job of CI runs it.
