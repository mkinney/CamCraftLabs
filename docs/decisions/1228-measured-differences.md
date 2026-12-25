---
issue: 1228
summary: "The check-part differences measured on the mold test parts with the released 0.3.8, and its two known faults"
---

## CamCraftLabs#1228 - The differences of check-part, measured on the released 0.3.8

**Decided.** `check` and `check-part` are compared on the mold test parts with the released
`moldability-0.3.8.zip` and `solidcraft-cli` 0.68.0. The table is in `docs/moldability-plugin.md`
(section "check-part: the check another plugin calls"): 14 of the 19 parts give the same rules,
severities and rating; `tray971_low`, `rounded_box_hole` and `wheel1194` differ because the two
routes sample the surface at other points; `check-part` refuses `cup966` and `fluted_cup`, which
`check` checks.

The contract for callers no longer promises that a part in a moved component is refused. On 0.3.8 a
bottle moved 100 mm in X is checked in the wrong place. The fault and the refusal of the cups are
CamCraftLabs#1321; this change corrects the text only.

**Why.** A caller installs the released package, so the measurement belongs on it. The issue asks
that every difference is written down. A caller that relies on the refusal would show findings at the
wrong place, or trust a check with a wrong parting height.

**Dropped.** A fix of the reader here: it changes what is refused and needs the comparison again.
The missing 0.3.8 release note: the release changes for 0.3.9 (CamCraftLabs#1303) carry it, so the
changelog fragment stays as it is on `main`. The 178 MoldCraft test designs of the first comparison:
the issue names the mold test parts.

**Cost to change.** The table is edited together with the run that shows another result.
