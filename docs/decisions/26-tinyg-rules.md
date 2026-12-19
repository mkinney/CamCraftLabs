---
issue: 26
summary: "TinyG lint rules: 8 rules from verified facts for the tinyg post, seeded faults, no allowed-codes rule (TinyG runs M6 and G64); Carvera left, its facts name no required word"
---

## CamCraftLabs#26 - TinyG lint rules (third slice)

**Decided (1): TinyG gets its own rule set, `rules/tinyg.toml`, for the `tinyg` post only.** It has 8 rules, all `error`. Each comes from facts marked verified in `data/ncfacts/tinyg.jsonl`, with the page of the TinyG wiki export: modal groups (page 32; G43.1 with G49, page 7), G4 needs P (page 30), G10 needs L (page 5), arc centre or radius (page 2), G93 needs F (page 5), G28.2 needs an axis (page 2), G38.2 not in G93 mode (page 30), G53 not with an arc mode (page 30). It uses only existing check kinds. The 12 TinyG programs of CamCraft give zero findings (lane run: 398 programs, 195 linted, 0 errors). Each rule has a seeded fault in `lane/seeded-faults-tinyg.toml`; all 116 faults of the lane run were caught.

**Why (1).** TinyG has 221 verified facts, including `requires_word`, `in_modal_group` and `conflicts_with` facts. These are the fact kinds that rules need. The first slice left TinyG unlinted because the Grbl 1.1 list rejects its `G64` and `M6`. A rule set with its own groups and no code list avoids that.

**Decided (2): no `allowed_codes` rule.** The facts give no complete code list for TinyG, and the goldens use `M6` and `G64`. A list would fire on valid code. A test pins that those two codes give no finding.

**Decided (3): Carvera stays unlinted.** `data/ncfacts/carvera.jsonl` has 169 verified facts, but they are `takes_word`, `is_a`, `cancels` and `word_meaning` facts. None says that a word is required, and none gives a modal group. A rule from `takes_word` alone would be a guess. FluidNC has no ncfacts file. Both stay in the unlinted family.

**Decided (4): known limits, kept in the rule text.** (a) TINYG-08 is the part of the G53 fact that the engine can check: G53 under an arc mode. The fact also says that G53 fails when G0 or G1 is not active at all (for example after G80); the engine has no state for that. (b) TINYG-05 reads the G93 fact as "each feed move in G93 mode needs a positive F word in its own block" (written or modal move), the same form as LINUXCNC-19. A G93 line with no move is not an error. TINYG-07 also fires for G38.2 in the same block as G93, because G93 takes effect before the motion of its block. (c) The G43.1 and G49 conflict comes from a build 450 fact (edge-next). It is in the group list because both facts name the same status (133). (d) The motion group has no G38.2: the group fact list does not name it.

**Dropped.**
- `M400` alone on its line (build 449, status 106): no existing check kind says "no other word in the block". A new check kind is more than this slice.
- Rules from the `limit` facts (`$ct`, `$xvm`, buffer sizes): they depend on controller settings, not on the program text.
- A rule for `G92` and `G38.2` axis words: the facts are `takes_word` only.
- The simulator read-back: the blocker from the first slice (`26-grbl-readback.md`) is unchanged and was not retried.

**Cost to change.** Low. A rule is a TOML entry plus a fault line. The JSON copy in `crates/camcraft-nclint/rules/tinyg.json` is regenerated from the TOML (`UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity`); that test fails when it is stale.

**Remains of CamCraftLabs#26** (so this PR is `Refs`, not `Fixes`): a working headless simulator read-back with a noise list and a nightly job; rules for FluidNC and Carvera (need verified facts that say what is required); the "zero untriaged findings in the read-back" part of Done means.
