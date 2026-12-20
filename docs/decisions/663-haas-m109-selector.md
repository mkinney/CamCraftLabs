---
issue: 663
summary: "Warn when Haas M109 has no P selector"
---

## CamCraftLabs#663 - Haas M109 selector presence

**Decided.** Bind the existing word-presence rule to Haas M109 P, with warning
severity. The library, CLI and browser consume the same binding. No dependency.

**Why.** The checked-in page-checked Haas NGC Mill 96-8210 Rev V fact at PDF
p. 489 requires P for the receiving macro variable. This is our own description;
no manual text or new source extraction is added. The fact states no alarm.

**Dropped.** An error severity without an alarm fact, modal reuse of a previous
P, and selector-range checks. The operator manual and workbook facts give
different variable ranges; this change checks presence only. A supplied zero,
negative or fractional P therefore counts as present, not as a validated value.

**Cost to change.** A new checked fact and regression tests can add value limits.
CamCraft fold-in targets its test tooling, using the existing postcheck binding
loader; maintainer approval remains required. The remainder of CamCraftLabs#663
includes external interpreter comparisons, private parts and broader coverage.
