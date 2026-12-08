## CamCraftLabs#44 - the README command table states the real issue states

**Decided.** The "Waits for" cells of the discord-bot table in the README now read `CamCraftLabs#20 (formulas crate merged, closed)` and `nc-lint, CamCraftLabs#34 (form merged, closed)`. No other row changes.

**Why.** CamCraftLabs#34 closed as completed on 2026-12-07 and CamCraftLabs#20 closed as completed on 2026-12-08; the table still called both open. The Done means of CamCraftLabs#44 include the README listing which tool each command waits for and its real state, and an earlier audit of this repo flagged exactly this kind of stale state note.

**Dropped.**
- Rewriting the whole table, or adding rows for unmerged open slices (CamCraftLabs#105 for example). Every command of the table is Ready; a command is listed when its tool is merged, and the open slices stay on their own issues.
- A test that pins the README issue states to GitHub. Issue state changes on GitHub, not in this repository, so such a test would fail on every close and guard nothing here.

**Cost to change.** Two cells of README.md. A later issue close that touches a row is a one-cell edit.
