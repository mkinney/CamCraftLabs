---
issue: 1611
summary: "Okuma OSP-P300 for machining centers as its own control okuma-osp-p300m, apart from the lathe set okuma-osp-p300: first part of its facts (187) and 22 nc-lint rules; no rule where the manual is silent or contradicts itself; both alarm lists held"
---

## CamCraftLabs#1611 - Okuma OSP-P300 for machining centers

**Decided.**

- The mill gets its own id, `okuma-osp-p300m`. The lathe set `okuma-osp-p300` does not change.
- 187 facts of the programming manual ME33-022-R7 are exported as a first part. The audit is [`docs/ncfacts-audit/batch-19.md`](../ncfacts-audit/batch-19.md).
- 22 generated rules: 6 errors, 16 warnings.
- Both alarm lists stay held.

**Why.** The same code means something else on the two controls: G71 is a thread cycle on the lathe and the return level of the fixed cycles on the mill. One set for both would refuse right programs.

A rule is an `error` when a claim says that two things cannot meet in one block, or that a code stands alone. It is a `warning` when the control runs the last code, when no claim names a reaction, or when the check follows a state (a block with a variable is not read and can end the state).

**Dropped.** Points on which the manual is silent or contradicts itself, so there is no rule:

- **R, Z and F of a fixed cycle:** no claim says that they are required. The OSP-P200M set has such rules from its own manual.
- **H of G15, G16 and G56:** a claim says that the codes take H, none that they need it. The H range is open too: G15 gives 0 to 200, but up to 400 sets are an option; the tool length offset has two ranges (pp. 19 and 76).
- **G04 without a time:** the control takes the last time again (p. 61).
- **Range of G codes:** the code table goes past the range of the address table.
- **Shift amount of G76 and G87:** the claims are `alarm_if`, and those are held.
- **M53 without G71 before it** (p. 139): sure in the manual, but no check kind reads the order of two codes. A test marks the place.
- **Synchronized tapping (G274, G282, G283, G284):** the state "a fixed cycle is active" does not follow them.

**Also taken.** The set reads `$` at the start of a line as a continued line, as the other OSP sets do. The claim for it is about schedule programs (p. 270).

**Cost to change.** Edit the spec and run `sh scripts/nclint-regen.sh`. `crates/nc-lint/tests/okuma_osp_p300m.rs` pins the counts and holds the programs.
