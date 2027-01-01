---
issue: 1646
summary: "nc-lint: a new per-control key cycle_wins_in_block keeps a fixed cycle active when a motion code shares its block, whatever the order; only okuma-osp-p300m sets it, from the p. 138 claim that G00 to G03 cancel the cycle only when they stand alone"
---

## CamCraftLabs#1646 - a motion code with a fixed cycle in one block

**Decided.**

- The rule set has a new key `cycle_wins_in_block` (default false). When it is true, `block_motion` returns the fixed cycle of the block whatever the order of the codes in it: a motion code G00 to G03 in the block of a fixed cycle does not end the cycle, and the block is read as the cycle it contains. G80 keeps the order it is written in: a G80 after the cycle still cancels it, and the issue leaves G80 in one block to rule 01, which finds the shared modal group.
- Only `okuma-osp-p300m` sets the key, in its spec, from the verified claims of ME33-022-R7 p. 138: G00 to G03 cancel the fixed cycle mode "when specified alone (not with a fixed cycle command in same block)". A test holds those four claims behind the key.
- The default is the behaviour before the change: the code written last is the mode of the block. No other control changes.

**Why.** `G81 G01 X0 Y0 Z-10 R5 F500` followed by `M06` gave no finding, because the state kept the last code (G01) and lost "a fixed cycle is active", while `G01 G81 ...` in the same order gave rule 11. The p. 138 claim says the order makes no difference on this control, so both orders must give the finding.

The fix is a key and not a change of `block_motion` for every control, because the controls' facts disagree. `okuma-osp-u100m` p. 111 says G00 to G03 cancel the cycle *only when placed after* the cycle code: the old last-wins reading is right there. `mitsubishi-m800-lathe` pp. 495 and 523 say a group 01 code in the same block cancels the fixed cycle: last-wins matches it when the cycle stands first. The Fanuc and Mazak sets say the two codes conflict or cancel outright, and rule 01 or the conflicts rules already find such blocks. A global "the cycle always wins" would contradict those facts.

**Dropped.**

- A global order-independent `block_motion`: it would change controls whose facts say the motion code cancels the cycle (above).
- A new rule kind: this is the modal state, not a check of one block; the finding is rule 11 as it is.
- G80 in the same block as a cycle: the issue names it as a separate question, and rule 01 finds the shared group 11. The key keeps G80's order so nothing else moves.
- Reading the mixed block as a motion step instead of a cycle: then the two orders would still differ in the step they produce. Both orders now read the block as the cycle it contains, as `G01 G81 ...` already did.

**Cost to change.** Another control that gains a "the cycle stands in its block" fact sets the key in its spec and runs `sh scripts/nclint-regen.sh`; one that needs the reverse keeps the default. Changing what the key means would touch both engines (`nc-lint` and the fold-in `camcraft-nclint`), their JSON rule copies, and the p300m tests.
