---
issue: 26
summary: "grblHAL lint rules: 13 rules from verified facts for the grblhal post, seeded faults, no allowed-codes rule"
---

## CamCraftLabs#26 - grblHAL lint rules (second slice)

**Decided (1): grblHAL gets its own rule set, `rules/grblhal.toml`, for the `grblhal` post only.** It has 13 rules, all `error`. Each is built from facts marked verified in `data/ncfacts/grblhal.jsonl`, with the page of the grblHAL documentation: modal groups (page 2), G4 and G10 words (pages 4, 6), canned-cycle words Z, R, P, Q (page 12), the G1 feed (page 3), arc centre or radius (page 4), axis words of G53, G92 and probing (page 11), G53 not with an arc (page 11), M62 to M65 pin P (page 19), M98, G65 and G66 P (page 12). It uses only existing check kinds. The 13 goldens and the synth program of the `grblhal` post give zero findings on CamCraft `upstream/main`. Each rule has a seeded fault in `lane/seeded-faults-grblhal.toml` (all 100 lane faults are caught; test `every_error_rule_has_a_seeded_fault`).

**Why (1).** The first slice (CamCraftLabs#26, `26-grbl-readback.md`) left grblHAL, FluidNC, Carvera and TinyG with no rules because the Grbl 1.1 list rejects valid code of those controls. grblHAL is the one with a large verified fact set (523 facts), so it is the first that can be done with data at hand.

**Decided (2): no `allowed_codes` rule for grblHAL.** grblHAL's code list depends on compile options (tool table, canned cycles, scaling), and the facts do not give a fixed default list. An unsupported-code rule would fire on valid code or miss real faults. Rules that need a code list are left until a fact says which codes a default build runs.

**Decided (3): the arc rule (GRBLHAL-09) and the canned-cycle Z and R rules (04, 05) are read from `takes_word` and `requires_word` facts together.** The facts say which words the code takes and that Z and R are required; the arc fact lists I, J, K and R as the words an arc takes, and an arc with none has no centre. This is the same reading as GRBL-05.

**Decided (4): known limits, kept in the rule text.** (a) GRBLHAL-03 flags `G10 L0` (reload the tool table, no P needed by the facts on page 6) because the engine cannot make a rule depend on the L value; it is a known false positive, and changing the engine is left to a later issue. (b) GRBLHAL-10 and 13 each join facts from several pages: G53 page 11, G92 page 14, G38.2 to G38.5 page 8; G65 and G66 page 12, M98 page 21. The `source` field holds one page, so the rule text names all of them. (c) GRBLHAL-01's motion group has no G73 because the ncfacts file has no `in_modal_group` fact for it, so `G73 G81` in one block is not flagged. (d) `G53 Z0` with an arc mode active also gives GRBLHAL-09 next to GRBLHAL-11 (the same behaviour as the Grbl set); 11 is the right diagnosis. (e) The "100 of 100 faults caught" result is from the `nclint-lane` run on the author's side; the PR checks do not run that workflow.

**Dropped.**
- Rules for FluidNC, Carvera and TinyG: Carvera and TinyG have fewer facts and TinyG's `G64` and `M6` need their own check; FluidNC has no ncfacts file. They stay in the unlinted family.
- Rules from `alarm_if`, `conflicts_with` on parameters ($341, $384, $486) and `limit` facts on macro numbers: they depend on controller settings, not on the program text.
- Running the simulator read-back for grblHAL: the blocker from the first slice (garbled responses from `grbl-sim`) is unchanged and not retried here.

**Cost to change.** Low. A rule is a TOML entry plus a fault line. The JSON copy in `crates/camcraft-nclint/rules/grblhal.json` is regenerated from the TOML (test `json_rule_files_match_the_toml_rule_files` fails when it is stale).

**Remains of CamCraftLabs#26** (so this PR is `Refs`, not `Fixes`): a working headless simulator read-back with a noise list and a nightly job; rules with verified facts for FluidNC, Carvera and TinyG; the "zero untriaged findings in the read-back" part of Done means.
