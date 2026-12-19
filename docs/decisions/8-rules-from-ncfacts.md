---
issue: 8
summary: "nc-lint rules generated from ncfacts, first slice: spec per control, three predicate kinds, `from_facts` kept in each rule, drift and staleness tests, partial lane over generated sets; 7 of 20 pilot rules covered, alarm_if left"
---

## CamCraftLabs#8 - nc-lint rules generated from ncfacts: first slice

**Decided.**

- A spec per control (`rules/generated/spec/<control>.toml`) says which verified ncfacts claims become rules. `nc-lint gen <spec>` writes `rules/generated/<control>.toml`. The predicate-to-kind mapping lives in `crates/nc-lint/src/generate.rs`: `requires_word` to `requires_word`, `needs_decimal_point` to `decimal_point`, `in_modal_group` to `same_group`. The spec holds what the facts do not: check options (`when`, `scope`, `nonzero`), the user guidance (`impact`, `why`, `suggest`), and a clean and a faulty program for each rule.
- Each generated rule keeps `from_facts`: the claims it was made from (subject, qualifier, predicate, object, page). Its `source` is the manual id and page, taken from the claim. Rule ids are the ids of the hand-written rules they replace (for example `HAAS-NGC-MILL-04`).
- Drift: `drift()` (and `nc-lint drift`) fails when a claim named in `from_facts` is gone, unverified, or changed in object or page. `cargo test` also fails when the committed generated file differs from what the generator writes now, so a fact change forces a regenerated file in the same PR. The nightly lane runs both checks as well.
- Each generated rule has a test: the spec's `fault` program fires it and its `clean` program does not (`crates/nc-lint/tests/generated.rs`). A second test checks that every generated rule covers the hand-written rule of the same id (same check; a `same_group` rule may hold more codes, never fewer).
- Lane: `nc-lint lane --partial --rules-dir rules/generated` lints CamCraft's goldens and catalog with the generated sets of the controls that have one; families without a generated file are skipped. It runs as a second gate step in the nc-lint lane workflow.
- Hand-written rules stay as they are, with their citations. Generated and hand-written files are separate; the generated one replaces a hand-written rule only when a later PR drops that rule from `rules/<control>.toml`.

**Pilot coverage.** Haas NGC mill: 5 of 10 hand-written rules are covered (01 decimal point, 03 modal groups, 04 G01 needs F, 05 G43/G44 need H, 06 G41/G42 need D). FANUC 0i-F mill: 2 of 10 (01 decimal point, 03 G01 needs F). That is 7 of 20, so the "Done means" item "cover the hand-written rules or more" is not met. The rest have no verified claim of the kind the mapping can read (the FANUC alarm rules cite alarm numbers that the data does not hold as `alarm_if` claims; `max_per_block`, `full_circle_r`, `words_together` and `canned-cycle Z` have no matching claim). Nothing was added to the data to force a match.

**Why.**

- A spec rather than "every claim becomes a rule": the data holds thousands of `requires_word` and `in_modal_group` claims across its controls, and many are note-like or contradict each other (for example Haas G154 is listed in modal groups 09 and 12, and G61/G64 in 13 and 15). A rule that fires an error on a program needs a reviewed choice, and the generator reports the contradiction as a spec `exclude` with a reason, not as a silent pick.
- Ids kept, so a rule can move from hand-written to generated without changing a finding's name or a seeded-fault file.
- The check is a derived-file test plus a drift test, because the first alone passes when a fact is deleted and the rule is regenerated unnoticed, and the second alone passes when the data changes in a way that a rule's text does not show. Together, a fact change must come with a rule change in the same PR.
- `--partial` and a separate directory, so the lane can gate on generated rules without touching the six hand-written files or the families table.

**Dropped.**

- `alarm_if` negative tests. The pilot controls have no verified `alarm_if` claims, and an alarm condition is free text; turning it into a faulty program needs a per-claim program that a person writes, which is the spec's `fault` field. A mapping from `alarm_if` to rule kinds is left for a later slice.
- `conflicts_with` and the non-letter `requires_word` objects ("P or X", "at least one axis"): the objects are free text. Not guessed.
- Generating modal groups for FANUC 0i-F: the claims are sparse (no G40 in group 07, G94 alone in group 05), so a rule would pass what the control rejects. Left until the claims are complete.
- Modal groups 00 (non-modal codes), 12 and 13/15 for Haas: group 00 codes may share a block with other groups only, and the data lists conflicting groups for G154, G61 and G64.
- A generated file that also holds the hand-written rules: it would hide which rules have a claim behind them.
- New dependencies: none. `nc-lint` now depends on the workspace crate `ncfacts`.

**Cost to change.** A new predicate mapping is one arm in `generate.rs` plus spec entries. Moving a hand-written rule over is: add it to the spec, regenerate, delete it from `rules/<control>.toml`, and move its seeded faults if the lane has any. The `from_facts` key is part of the rule format (`deny_unknown_fields`), so renaming it needs every generated file regenerated.

**Remaining for CamCraftLabs#8.** More mapped predicates and spec rules until the generated sets cover all the hand-written rules of the pilot controls (or the missing ones get a verified claim first); `alarm_if` negative tests; the four other rule sets (Grbl, LinuxCNC, Mach4, PathPilot); dropping covered rules from the hand-written files.
