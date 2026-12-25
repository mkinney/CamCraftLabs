---
issue: 1291
summary: "The loose piece in a window is a hint, not a finding, and the drill-first fix waits for a block and the deep hole limit"
---

## CamCraftLabs#1291 - the order of work as a way out

**Decided.** The loose piece (`loose_window`, `loose_part`) and the room below a hole (`room_below`)
are hints of a setup, as CamCraftLabs#1290 made them: no severity, no points. The loose piece is
about safety, so it stands before all other hints and is never behind the line that opens. "Drill
first" is a fix of MACH-HOLE-SLANTED and MACH-HOLE-EDGE that waits for the condition `drill_first`.

**Why.** CamCraftLabs#1291 asks for it. Almost every part has a through hole and many have a window:
a finding for each would hide what is wrong with the part.

**Our own numbers.** An opening is wide from 3 smallest tools: then the piece that is left is as wide
as the tool. A hole is near a jaw when its edge is within 10 mm. Both only decide when a hint speaks,
and no text shows them. No text gives a size for tabs or how far a drill must come out: no page of a
book was read for either.

**Limits.** Silence is no proof that nothing comes free. The opening is found on a grid of rays
(a sixth of the smallest tool, or 1/200 of the part when that is more), so one near the limit can be missed. The
checker takes the smallest tool of the settings, and cannot see that the stock is a casting or sawn
to shape; the trade-off of the fix says so. Jaws on raw stock get no `room_below`, because the
checker does not know where they stand.
