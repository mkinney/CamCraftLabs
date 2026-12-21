---
issue: 663
summary: "Machine limits require a nonblank citation source"
---

## CamCraftLabs#663 — machine-limit citation source

**Decided.** Refuse a machine-limits configuration whose source is empty or
contains only Unicode whitespace. Validate in `Limits::from_json` and at
`check`, including structs constructed or deserialized by Rust callers.
Require a source even if no numeric limits are supplied. Preserve nonblank
source strings verbatim in findings. No report or JSON field is added.

**Why.** Issue #663 requires findings to cite the source of their limits.
A blank source cannot meet that contract. This checks presence only; it
cannot establish the authority, accuracy or currency of a supplied source.

**Dropped.** Fabricating a default source or silently accepting uncited limits.
No control behaviour is inferred and no numeric threshold changes.

**Cost to change.** Callers with blank sources must supply a meaningful label.
No new dependency. Fold into CamCraft test tooling with camcraft-postcheck;
draft CamCraft issue: preserve nonblank machine-limit citations across JSON
and Rust API inputs, with these regressions. Maintainer decides fold-in.
