---
issue: 663
summary: "Post checker: tool centre point control (G43.4, G43.5, G234) counts as a coordinate transform, so moves under it are listed as not checked until G43, G44 or G49; the goldens test covers all Haas and FANUC goldens of CamCraft, and an error there fails the lane"
---

## CamCraftLabs#663 - Post checker: tool centre point control, and the Haas and FANUC goldens

### No position is checked under tool centre point control

**Decided.** G43.4, G43.5 and Haas G234 start a transform in the table of `transform.rs`; G43, G44 and G49 end it. While it is on, each move is listed as not checked, as for the transforms in [663-post-checker.md](663-post-checker.md). Feed, spindle and cycle words are still checked. M6 does not end it.

**Why.** Under this control the program gives the tool tip, and the control moves the axes to keep the tip there while the head or the table tilts. An axis can then be out of travel with the tip well inside it. The checker compared the tip with the travel and gave a clean report. CamCraft's own 5-axis golden (`multiaxis_deburr_tilthead.nc`) showed it: 29 moves under G43.4 and no line about them.

**Facts.** Haas 96-8210: G234 is tool centre point control (p. 448), and G43, G44 and G49 cancel it (p. 452). FANUC: G43.4 and G43.5 are in modal group 08 with G43, G44 and G49 (D74F-0210, p. 125, in the fact of G43), so each of these replaces the others. What G43.4 and G43.5 do is a fact of the 30i only (B-63944EN-2, p. 36); the 0i-F data does not say it. The result here is a line in the report and never a finding, so this is enough.

**Dropped.** Computing the axis positions: it needs the kinematics of the machine, which are not in the program. Listing only the moves with a rotary word: the tilt stays for the moves after it.

**What it can miss.** A tilt without this control is not seen: the travel check is on X, Y and Z as programmed. G43.1, G43.3 and G43.7 do not start the transform, and do not end it. The radii of an arc under this control are no longer compared; the arc is listed.

**Cost to change.** Two lines in `transform.rs`.

### The goldens of all four controls are checked, and an error fails the lane

**Decided.** `tests/goldens.rs` names the directories of each control's goldens, and each must hold at least one program. FANUC goes from 5 programs to 32, because most of its goldens are at the top of CamCraft's directory, where the test did not look. Haas goes from 19 to 23. A fault is seeded for each control, not for PathPilot only. `postcheck-lane.yml` runs the test, and an error fails the lane.

**Why.** The lane ran only PathPilot and LinuxCNC programs, so no run in CI showed that the Haas and FANUC rules refuse no correct program. The rs274 comparison stays non-blocking because its differences include noise. This test has none today: 0 errors in all programs.

**Dropped.** A report that does not fail: a false error would go unseen. A fixed number of programs: CamCraft adds goldens.

**What it can miss.** The goldens of CamCraft's other posts for FANUC-style controls (Doosan, Mazak and others) are not run, because the checker has no binding for them. The LinuxCNC seed is a G83 with no Q, because a G73 with no Q passes there: the facts say that its Q must be more than zero, and not that it must be given (p. 958).

**Cost to change.** One line in the table of the test, or `continue-on-error` in the lane.
