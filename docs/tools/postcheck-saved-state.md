# Post checker: modes that M70 and M73 save and M72 restores

On LinuxCNC and PathPilot a program can save its modes (units, plane, G90 or G91, feed and more), change them,
and bring them back. `camcraft-postcheck` follows these codes: after an M72 it checks the program in the modes
that are really on. CamCraftLabs#663; the decision is in
[663-saved-state.md](../decisions/663-saved-state.md).

| Code | What it does | LinuxCNC (Documentation 2.9.7) | PathPilot (Tormach pages) |
|---|---|---|---|
| M70 | saves the modes | p. 984 | Programming - 1100MX, p. 3 |
| M71 | drops the save | p. 985 | Post Processor Guidelines, p. 8 |
| M72 | brings the modes back | p. 985 | Programming - 1100MX, p. 3 |
| M73 | saves, and brings back at the end of the subroutine | p. 986 | Post Processor Guidelines, p. 8 |

**Reported on LinuxCNC (error, p. 985):** an M72 with no save before it. A subroutine has its own save: it
cannot restore that of its caller, and a call does not take the save of the caller away.

```
M70
G91
M72             <- G90 is on again
M71
M72             <- error: nothing is saved
```

No page of PathPilot says what an M72 with no save does, so the report lists it as not checked.

**What comes back:** units, plane, G90 or G91, G90.1 or G91.1, the work offset, the feed mode, the feed, G96 or
G97, G40, and the spindle on or off. The motion mode (G0, G1) does not come back.

Haas and FANUC use these M codes for other things, or not at all: not covered.

## What it does not see

- The position after an M72, until the next absolute move, when a line since the save set the tool offset
  (G43, G43.1, G49, M6) or may have set it (a call). The offset comes back too, and it can be one of X, Y or Z. An
  arc from such a position is listed as not checked.
- Cutter compensation that was on at the save and is different at the M72: whether it is on is not known then.
- A mode that the program had not set before the save, and that it changed after it: the default of the control
  is not known.
- An M72 in an O-word branch or loop, or below a branch that saves in one arm only. The report lists these.
- That an M73 brings the modes of the caller back: after each call the modes are not known.

## Compare with rs274

```sh
cd harness/postcheck-rs274/saved-state
sh ../run.sh . list.txt out/saved-state-1 linuxcnc -
```

These are our own programs. `clean.ngc` has moves that are right only when the modes came back, and `faults.ngc`
has moves that are wrong for the same reason. `differ-not-followed.ngc` has three errors of `rs274` in blocks that
the checker lists. It needs Docker; the `postcheck_lane` job of CI runs it.
