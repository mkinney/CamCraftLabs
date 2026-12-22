---
issue: 663
summary: "Post checker: a G38 probe move with no length (LinuxCNC), under 0.01 in or 0.254 mm (PathPilot) or in G93 (PathPilot) is an error, and so is G27 to G30 while a drilling cycle is active on FANUC; an unknown start or motion mode is listed, never a finding; \"probe moves\" is a new coverage category"
---

## CamCraftLabs#663 - Post checker: probe moves, and G27 to G30 in a drilling cycle

### A probe move needs a length

**Decided.** `probe.rs` checks each G38.2 to G38.5 move. On LinuxCNC (p. 950) a move that ends where it starts is an error. On PathPilot (Programming - 1100MX, p. 11) a move shorter than 0.01 in (0.254 mm) is an error (`probe-length`), and so is a probe move in G93 (`probe-inverse-time`, the same page). The length is over X, Y and Z. In G91 the words are the length. In G90 it needs the start: where an axis has no known start and the known axes do not make the move long enough, the line is listed as not checked. So is a move with an A, B, C, U, V or W word that would otherwise be a finding, because the checker keeps no position for those axes, and a PathPilot move in units that are not known.

**Why.** The facts were in `data/ncfacts` and no rule used them. `camcraft-nclint` checks that a probe block has an axis word; only a walk with a position can see that the probe does not move. CamCraft's Tormach post writes probe programs, and none of its goldens gets a finding.

**Dropped.** Reading the end of a probe move as its programmed point: it stops where it touches, and a check on that point would be a guess. The PathPilot alarm for a rotary axis that moves in a probe move (p. 11): an A word is allowed when the axis stays where it is, and that position is not followed. LinuxCNC in G93: its facts for G38 do not name it.

**What it can miss.** The second of two absolute probe moves in a row is listed, not checked. A probe that already touches at the start is an alarm on LinuxCNC, and the program does not show it.

**Cost to change.** One rule in the binding; the least length is a number there.

### No reference return while a drilling cycle is active (FANUC)

**Decided.** On FANUC, G27, G28, G29 or G30 while a drilling cycle is active is an error (`code-in-cycle`; B-64697EN, p. 412, alarm PS0044). The state is the one after the codes of the block, so `G80 G91 G28 Z0` passes, and so does a return after a G0. Where the motion mode is not known (after a call, or after G74 and G76, which the walk does not follow), the line is listed.

**Why.** A return that follows the last hole with nothing to end the cycle passed with an empty report. CamCraft's FANUC post writes G80 and then a G00 before its return, and either one ends the cycle: its `drill_plate` golden gives the error only with both removed.

**Dropped.** The same rule for the other controls: their facts do not refuse it.

**What it can miss.** A cycle that a G74 or G76 started is listed, not refused.

**Cost to change.** One rule in the binding.
