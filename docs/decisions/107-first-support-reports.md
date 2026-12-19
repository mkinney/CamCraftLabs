---
issue: 107
summary: "First two accepted support reports (Tormach PathPilot, CamCraftLabs#107 and CamCraftLabs#109, Silver), status row moved to measured part"
---

## CamCraftLabs#107 - first two accepted support reports (Tormach PathPilot)

**Decided.** The repo owner (mkinney) accepted CamCraftLabs#107 (3-axis-contour) and CamCraftLabs#109 (probe) on 2026-12-07. `support/intake.py --write` added both rows, tier Silver, evidence `measured-part`, tester handle only, `post_hash` equal to the current `posts.toml` hash. The Tormach PathPilot status row moved to `measured part` and lost `no accepted report from a real control`. Two tests were fixed: the intake tests start from an empty `support.toml`, and the stage-mismatch test builds its own old status row.

**Why.** Both reports have measured-part evidence and ran as posted. Silver, as proposed in the reports: the G30-before-M6 setup (CamCraftLabs#107) and the 14 manual Cycle Starts and unexplained readings (CamCraftLabs#109) are caveats. The tester added a note on CamCraftLabs#109 that the 0.001-0.002 X offset looks like the probe's trigger limit, not CamCraft.

**Dropped.** Gold (the rules do not define Gold versus Silver, so the owner's reading of the caveats decides). Closing CamCraftLabs#98: its second item wants a different post, and publishing needs the CamCraft maintainer's OK, so this PR only refers to it.

**Cost to change.** Edit the two rows in `data/support/support.toml` and the status row; the page is rebuilt with `python3 -I support/build_page.py`.
