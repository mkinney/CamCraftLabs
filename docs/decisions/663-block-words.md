---
issue: 663
summary: "Post checker: LinuxCNC refuses G5, G5.1, G43.2 and M66 blocks with wrong or missing words (LinuxCNC Documentation 2.9.7, pp. 938, 953, 983); PathPilot an M66 wait with no time (Tormach Knowledge Base, Programming 1100MX, p. 21)"
---

## CamCraftLabs#663 - Post checker: the words of G5, G5.1, G43.2 and M66

**Decided.** One rule kind, `block-words`, names the codes it holds for and the `form` that the words of their block must have (all of, any of, none of, together, not both, and so on). Every rule is an error: each cites an `alarm_if` fact, except an analog input of M66 with a wait mode, which is a `conflicts_with` fact (its note: only mode 0 is permitted).

**Why.** The facts were in `data/ncfacts` and no rule used them, so the checker gave no finding on blocks that the control stops at. One kind with a form, not one kind per fact: the next fact about the words of a block is then a line in a binding.

**M66 with no Q.** A wait mode other than 0 with no Q is reported like Q0: the facts ask for a time other than zero, and there is none.

**First G5 of a series.** The fact refuses a first G5 with no I and J. The walk keeps whether the last motion code was G5. After a line that it does not follow this is unknown, and the block is not reported: a missed fault, never a false one. A G5.1 is a known motion and ends the series. A G43.2 with no axis words is not a motion (its fact, p. 953) and keeps what was known; one with axis words is treated as a line that is not followed.

**Plane.** A spline is an error when the program itself set a plane other than G17: G18, G19, or the planes G17.1, G18.1 and G19.1 that the walk does not follow otherwise. With no plane set, "state before motion" has the finding where the control has a fact for it.

**Dropped.** PathPilot has no facts for G5, G5.1 and G43.2, and for M66 only the one about Q; nothing is taken over from LinuxCNC. G43.2 with an H that is not in the tool table: the table is not in the program. Haas NGC and FANUC 0i-F: `data/ncfacts` has no fact for these codes, so the category is "not covered" there.

**Cost to change.** Lines in two bindings; one module of 138 lines.
