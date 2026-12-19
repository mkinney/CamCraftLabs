---
issue: 8
summary: "nc-lint generated rules, second slice: `claims` rules (spec check plus cited, drift-watched claims) for free-text facts, `alarm_if` claims as negative tests, LinuxCNC set of 10 rules, 4 more Haas rules; 11 of 20 pilot rules covered"
---

## CamCraftLabs#8 - nc-lint rules generated from ncfacts: claims rules and `alarm_if` negative tests

This is the second slice. The first is in [8-rules-from-ncfacts.md](8-rules-from-ncfacts.md).

**Decided.**

- A new spec rule type, `predicate = "claims"`, for facts whose object is free text (`alarm_if`, `same_block`, `limit`). The spec states the `check` (a TOML table: `kind` and its options) and lists the `claims` that the rule rests on (subject, qualifier, predicate, object, page). The generator refuses to write the rule when a claim is not in the data or is not verified. It writes each claim into `from_facts`, so the drift test watches it. The predicate-to-kind mapping of the first slice (`requires_word`, `needs_decimal_point`, `in_modal_group`) stays derived from the data.
- `alarm_if` claims are negative tests. The `fault` program of a rule that rests on an `alarm_if` claim is the program that should cause the alarm. The test `alarm_if_claims_are_negative_tests_that_fire_their_rule` checks that each such claim is in the data and that the rule fires on the program. The clean program must not fire it (the existing per-rule test).
- Spec rule fields added: `words` (take only claims with these words as object, for `requires_word`), `doc` (manual id when it differs from the one of the source title), `severity` (`warning` for a rule that the oracle does not confirm), `no_safe_suggestion`. The spec structs moved to `generate_spec.rs`; the claims shaping is in `generate_claims.rs` (`generate.rs` stays under 400 lines).
- `nc-lint gen --out <file>` writes the rule file. The lane workflow checks every file under `rules/generated/spec/` for freshness and drift, so a new control cannot be missed.
- New in the generated sets:
  - Haas NGC mill: 02 (one M code per block), 08 (no full circle with R), 09 (canned cycles need Z, derived from the `requires_word` claims with `words = ["Z"]`), 10 (M06 needs T). Now 9 of 10 hand-written rules.
  - LinuxCNC: 10 of 26 rules (01, 02, 05, 06, 07, 08, 09, 10, 22, 26), from 11 `alarm_if` claims and 3 `requires_word` claims.
- Coverage of the pilot controls is now 11 of the 20 hand-written rules (Haas 9 of 10, FANUC 0i-F 2 of 10), up from 7. The "Done means" item (cover all of them) is not met.

**Why.**

- Free-text claims cannot give a check by a rule of the generator, and a guess would be a wrong rule (the first slice dropped them for that reason). A spec check that is tied to a verified claim is honest about the split: a person chose the check, the data holds the evidence, and a change of either one is caught (the committed file test and the drift test).
- A fault program for each `alarm_if` claim is a test in the sense of the issue: it is the program that should cause the alarm. The existing coverage test already compares each generated check with the hand-written rule of the same id, so a wrong spec check fails CI.
- LinuxCNC has the most `alarm_if` claims among the controls that already have a hand-written rule set, so it shows the mapping at work. Grbl and PathPilot also have them.

**Dropped.**

- FANUC 0i-F rules 02 and 04 to 10. The data has no verified claim for them (the alarm numbers PS00xx are not in the data as `alarm_if` claims, and the `limit` claim of `O` says "4-digit or 8-digit", not 1 to 9999). Nothing was added to the data to force a match.
- Haas rule 07 (arc by R and I/J/K together): the only claim (G02 `same_block`, "only plane-specific I/J/K allowed") says something else.
- LinuxCNC rules 03, 04, 11 to 21, 23 to 25: left for a later slice. The claims exist for most of them (for example G2 radius format, G53 and G54 with cutter compensation), but each needs a reviewed fault program.
- Deriving the check from the text of an `alarm_if` claim: the objects are free text; a parser would be a guess.
- Moving the hand-written rules out of `rules/<control>.toml`: both sets stay, as in the first slice.
- New dependencies: none.

**Cost to change.** A `claims` rule is data: change the spec, run `nc-lint gen <spec> --out <file>`. A new claim field would need `deny_unknown_fields` structs of the spec to change, and every generated file to be regenerated.

**Remaining for CamCraftLabs#8.** The 8 FANUC 0i-F rules and Haas rule 07, which have no verified claim (they need data first); the rest of the LinuxCNC rules; Grbl, Mach4, PathPilot, grblHAL and Sinumerik sets; dropping covered rules from the hand-written files; and a run of the generated sets on CamCraft's goldens (the lane step does it in CI; it was not run here, because CamCraft's testdata is not used locally).
