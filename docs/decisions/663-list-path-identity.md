---
issue: 663
summary: "Preserve the full program-list path in the comparison harness"
---

## CamCraftLabs#663 - Preserve program-list path identity

**Decided.** Resolve the list-file argument with Python's physical path resolver
and a slash sentinel, removed after shell capture. Preserve trailing newlines
in both directory and filename components.

**Why.** Shell captures of dirname, basename and pwd strip trailing newlines.
A regression with a newline-ending list name and a different sibling selection
read the sibling; a newline-ending parent directory also selected that sibling.
Both now select the requested synthetic program list. Selecting different input
would invalidate comparison evidence.

**Dropped.** Quoting alone does not prevent command substitution from removing
newlines. Rejecting these paths would unnecessarily constrain existing files.

**Cost to change.** Keep the two path-identity regressions and the program list
saved with each run. Python is already required by this harness; no dependency
is added. The external GPL interpreter boundary is unchanged.

**Fold-in.** Move this harness correction and its subprocess regressions into
CamCraft test tooling with the rest of CamCraftLabs#663. Suggested CamCraft issue:
“Preserve program-list path identity in post-check comparison runs”; link here.
