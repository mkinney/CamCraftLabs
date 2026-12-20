---
issue: 663
summary: "Post checker: on Haas an M06 with no T word in its block or before it is an error (Haas Mill Programming Workbook, p. 125), and a cut after a tool change with no G43 since the change is a warning (96-8210, p. 243); \"tool change\" is now covered on Haas"
---

## CamCraftLabs#663 - Post checker: tool change on Haas

**Decided.** The Haas NGC mill binding gets two existing rules. `tool-change-no-tool` (error) cites the fact that M06 needs a T word in its block or an earlier one (Haas Mill Programming Workbook, p. 125). `length-after-change` (warning) cites the fact that G43 sets the tool length after a tool change (Operator's Manual 96-8210, p. 243). With them the category "tool change" is covered on Haas. No code changes: both rules were already used by LinuxCNC and PathPilot.

**Why.** The facts were in `data/ncfacts` and no rule used them, so "tool change" was "not covered" on Haas. An M06 with no tool selected changes to an unknown tool, and the checker passed it.

**Severity.** No T is an error: the fact says M06 requires it. A missing G43 is a warning, as on PathPilot: the fact is a recommendation, and a program can move with the earlier offset on purpose.

**Dropped.** `tool-change-under-comp` on Haas: no Haas fact refuses M06 under cutter compensation. FANUC 0i-F: its only M06 fact names it as a turret index code, so its tool change stays "not covered".

**What it can miss.** A T word long before M06 counts, as on LinuxCNC; the fact names "the previous block", but a T word stays selected until another one.

**Cost to change.** Two lines in the binding.
