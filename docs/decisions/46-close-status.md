---
issue: 46
summary: "nc-sim close: a decided partial-scope close (step 1 done); step 2 in CamCraftLabs#99, steps 3 to 5 in CamCraftLabs#121"
---

## CamCraftLabs#46 - close with a status line (decided partial-scope close)

**Decided.** Add a status line to `docs/nc-sim.md` and close CamCraftLabs#46 through a PR
with `Fixes #46`. This is a decided partial-scope close. Step 1 is done. Two of the five
"Done means" items (agreement with the real control, the owner's test runs) are not met.
The rest of step 2 is in CamCraftLabs#99. Steps 3 to 5 are in CamCraftLabs#121.

**Why.** The audit comment on CamCraftLabs#46
([issues/46#issuecomment-7486611201](https://github.com/mkinney/CamCraftLabs/issues/46#issuecomment-7486611201))
recommends CLOSE + FOLLOW-UP. The owner decided the same on the issue: the remaining work
moves to CamCraftLabs#99 and the issue closes. Only step 1 is on `main`
(`46-nc-sim-step1.md`). The open items need the owner's machine or new engine work, and
each has its own issue now.

**Dropped.** Keep CamCraftLabs#46 open until the owner's runs exist: this holds a closed
engine open for an indefinite time and duplicates CamCraftLabs#99. Close it by hand without
a PR: the close then has no record in `git log`.

**Cost to change.** Low. Reopen CamCraftLabs#46, or move an item between
CamCraftLabs#99 and CamCraftLabs#121, and edit the status line in `docs/nc-sim.md`.
