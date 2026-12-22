---
issue: 663
summary: "FANUC 0i-F: a G0 to G3 in the block of G74, G76, G84 or G85 is an error"
---

## CamCraftLabs#663 - FANUC cycle with a group 01 code in its block

**Decided.** The `block-words` check gets a form `no_code`: a block with one of the rule's codes
must not hold any code of the list. The FANUC 0i-F binding uses it for G74, G76, G84 and G85 with
G00 to G03, citing the page-checked `conflicts_with` facts of the 0i-F Plus machining centre
operator's manual (B-64694EN-2/01, PDF pp. 45, 47, 58 and 60). A finding is an error, like the
other `conflicts_with` rules: the control cancels the cycle, so the block does not drill, tap or
bore as written. The code list is parsed when the binding is read; an empty list or a code that
does not parse refuses the binding.

**Why.** FANUC keeps the last code of a modal group, so it has no modal-group rule, and a cycle
(group 09) beside a motion code (group 01) is not two codes of one group. Without this rule a
program with `G84 G01 ...` passed the checker, although the tap cycle never runs. Only stored
facts were used; no manual text or posted programs were copied.

**Dropped.** G73, G81 to G83 and G86 to G89: the 0i-F data has no such fact for them (the 0i-D
data has some, but each binding cites only its own control). A modal-group style rule over
G00 to G03 and the cycle codes: it would also refuse `G0 G1`, which FANUC accepts.

**Cost to change.** More cycles need their own 0i-F facts and one binding line each. The form and
its tests fold into CamCraft test tooling with camcraft-postcheck; no dependency is added.
Proposed CamCraft issue: carry the `no_code` block form and the FANUC cycle rules into post
checking, linking CamCraftLabs#663.
