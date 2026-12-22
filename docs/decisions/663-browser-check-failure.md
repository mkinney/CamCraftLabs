---
issue: 663
summary: "Browser checker rejections clear results and report failure"
---

## CamCraftLabs#663 - Browser check failure boundary

**Decided.** Catch rejected JavaScript checks in the page handler. Clear findings
and coverage and display a failure only if this check still owns the current
turn. The existing WebAssembly trap recovery remains in the glue module.

**Why.** Buffer encoding/allocation and module recovery can reject outside the
normal result path. Previously these failures escaped the event handler and left
`Checking...` displayed indefinitely. The regression injects a RangeError and
verifies both recovery on the next check and suppression of a stale rejection.
This is original application error handling, with no external source.

**Dropped.** Treating a rejected check as a successful report would misrepresent
coverage. Retrying automatically could repeat a memory failure.

**Cost to change.** Any alternative must preserve the absence of findings and
coverage after failure and the turn guard. No report format or dependency changes.
