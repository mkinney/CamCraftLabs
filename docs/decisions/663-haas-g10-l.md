---
issue: 663
summary: "Warn when Haas G10 omits its L selector"
---

## CamCraftLabs#663 - Haas G10 selector presence

**Decided.** Bind the existing word-presence rule to Haas G10's L selector.
A missing L is a warning, cited to the existing page-checked fact from
96-8210, PDF p. 367. This uses our recorded fact; no manual text is copied.

**Why.** G10 selects the offset table using L. A comment or an earlier
block cannot supply it. The CLI, library and browser share this binding.

**Dropped.** An error severity: this fact states a required word, not an
alarm. Validating L's allowed values or each table's other words needs
separate facts and checks. Merely having L is not approval of the block.

**Cost to change.** Update the binding, tests and coverage guide if a
page-checked alarm fact or more specific offset-table checks are added.
