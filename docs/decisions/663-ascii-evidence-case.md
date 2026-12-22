---
issue: 663
summary: "Keep non-ASCII block text distinct when locating interpreter errors"
---

## CamCraftLabs#663 - ASCII case normalization of comparison evidence

**Decided.** The saved rs274 comparator normalizes only ASCII a-z to A-Z
when indexing source blocks and locating interpreter error blocks. Other
Unicode characters retain their identity. Existing surrounding whitespace
trimming and unique-candidate requirements remain in effect.

**Why.** Python Unicode uppercasing merges distinct strings such as `straße`
and `strasse`, dotless `ı` and `i`, or the ligature `ﬀ` and `ff`. Synthetic
regressions reproduce false agreement and false ambiguity with these inputs.
The comparator needs ASCII case tolerance for G-code words; Unicode text in
comments is evidence, not a language-aware search key. This is our harness
policy, not a claim about a control's acceptance of Unicode programs.

**Dropped.** Unicode uppercasing loses evidence identity. Exact matching of
all characters would also remove the existing ASCII case tolerance.

**Cost to change.** Revisit both source indexing and error lookup together,
update the regressions and document any broader normalization. The report
schema and exit statuses do not change. A transformed interpreter block may
remain unlocated; preserving that uncertainty is intentional.

**Fold-in.** Move the standard-library Python comparator and regressions to
CamCraft test tooling through an ordinary PR. No dependencies are added and
rs274 remains an external program in its own container. Draft CamCraft issue:
"Preserve Unicode evidence identity in the rs274 comparison harness"; link
back to this decision and CamCraftLabs#663.
