---
issue: 663
summary: "Post checker: on LinuxCNC and PathPilot the walk follows M70 to M73, so the modes after an M72 are those of the save; an M72 with no save at its call level is an error on LinuxCNC and listed as not checked on PathPilot"
---

## CamCraftLabs#663 - Post checker: modes that M70 and M73 save and M72 restores

**Decided.** The walk keeps one saved state for each call level. M70 and M73 fill it, M71 empties it, M72 brings the modes back. A new optional field of a binding, `saves_state`, cites the fact that M72 restores the modes; without it these codes do nothing. A new rule kind, `restore-unsaved`, reports an M72 with no save. Guide: [postcheck-saved-state.md](../tools/postcheck-saved-state.md).

**Why.** The walk did not read these codes. After `M70`, `G91`, `M72` it went on in G91: it gave an error for a correct arc, and it could pass a wrong one. An M72 with nothing saved also passed.

**Which modes come back.** The facts say that the motion mode does not. For each mode that the checker brings back, the harness has a move that is right, or wrong, only when that mode came back. `rs274` gives the same errors on the same programs. For G96 and G97 it is a division by the flag `#<_spindle_rpm_mode>`, because `rs274` takes a feed move in G96 with the spindle stopped.

**The tool offset comes back too.** It can be one of X, Y or Z (`G43.1 X10`), and the walk does not keep its value. So it counts the lines that set the offset or may have set it. When the count at the M72 is not that of the save, no position is known, and an arc is listed instead of passed.

**When it is not certain, no finding.** A save in one arm of a branch, two of these codes in one block, a mode with no value at the save, and compensation that was on at the save and has changed all give "not known".

**A call keeps the save.** The page says that a save belongs to its call level. So a call makes the modes unknown, and an M72 after it makes them known again.

**PathPilot, an M72 with no save: listed, no error.** No Tormach page says what the control does.

**Dropped.** The modes of the caller after a call of a subroutine with an M73: the checker does not follow calls. Haas and FANUC: no such facts.

**Cost to change.** The field and the rule kind are additions to the binding format; bindings that are there need no change.
