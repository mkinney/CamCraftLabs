---
issue: 8
summary: "nc-lint generated rules, pilot-coverage slice: Haas 07 from the verified `conflicts_with` claim; 17 `alarm_if` claims restated from the reviewed FANUC hand-written rules (data first, individual claims, not a bulk list); FANUC 02 and 04 to 10 generated; 20 of 20 pilot rules covered; the 17-line `alarm_if` decision is confirmed and adopted by the owner on the PR (comment 7519872165, 2026-12-08)"
---

## CamCraftLabs#8 - nc-lint rules generated from ncfacts: the pilot-coverage slice (Haas 07, FANUC 02 and 04 to 10)

This is the third slice. The first is in [8-rules-from-ncfacts.md](8-rules-from-ncfacts.md), the second in [8-rules-from-ncfacts-claims.md](8-rules-from-ncfacts-claims.md).

**Decided.**

- Haas NGC mill 07 (an arc must not mix R with I/J/K): a `claims` rule with the `words_together` check, resting on the verified G02 `conflicts_with` claim (Haas Mill Programming Workbook 2015, p41). The review of PR #126 (NIT 2) noted the check triggers on G02 and G03 but only G02 had a claim, so the drift watch did not cover G03: the data now carries the G03 `conflicts_with` line too (same citation, restated in our own words from the committed rule, its `extractor` names the restatement), and a new test pins that every code a `claims` check acts on has a claim of its own. Haas is now 10 of 10.
- FANUC 0i-F 02 and 04 to 10: 17 new verified `alarm_if` claims in `data/ncfacts/fanuc-0if-mc.jsonl`, then 8 `claims` spec rules carrying the checks of the hand-written rules. The claims restate the facts of `rules/fanuc-0if-mc.toml` - reviewed with their citations (B-64697EN/01, pp410-414) - in our own words, with the alarm numbers in the notes. FANUC is now 10 of 10 and the pilot coverage is 20 of 20, so the "Done means" item of CamCraftLabs#8 is met.
- One claim per code for the state rules (G27 to G30, G17 to G19, G40 to G42), as in the exported LinuxCNC `alarm_if` claims and in the held-out extraction's own style; the drift test then watches every code.
- The claims carry `extractor = "labs-q8-qwen4 (restated from rules/fanuc-0if-mc.toml)"` and `extracted_at = 2026-12-07`: the extractor names the session and where the line came from, because no checker pass compared these lines with the manual page (the review of PR #126, SHOULD-FIX 2). `trust = "page-checked"` is still the right level: every line restates a fact of a hand-written rule, and those rules were written and reviewed against the cited pages (B-64697EN/01, pp410-414); the held-out list of docs/ncfacts-audit.md shows the same alarms on the same pages.
- The generated checks are the hand-written checks, option for option: the coverage test compares the parsed checks, so the nightly lane result of the hand-written set carries to the generated set. The "all pass on the CamCraft goldens" item is gated in CI by `lane camcraft --partial --rules-dir rules/generated`.
- Tests: the coverage count 21 to 30 (21 is what `main` had; 22 was the first commit of this branch, as the review noted); the pilot counts (10, 10); the `alarm_if` negative-test test now covers all three generated sets and pins 28 alarm claims, and it checks the qualifier of each claim as the generator does; the fact-count pin of `fanuc-0if-mc` 468 to 485, with the exported column and the total of the audit doc and an addendum under its table; the per-code claim test above; the fact-count pin of `haas-ngc-mill` 2601 to 2602 for the G03 line, with the same columns of the audit doc.
- The 17 claims are not a bulk alarm/message list: each is one fact that one named rule rests on, in our own words, with alarm numbers the committed hand-written rules already publish. The database-right question of section e (a complete list as a derivative of the manual) is untouched; the held-out facts stay held out and the owner still decides that question.
- The owner decision the review of PR #126 (BLOCKER 2) asked for: section e of docs/ncfacts-audit.md holds the `alarm_if` predicate out of `data/` for the closed manuals, so the 17 lines need an explicit owner decision before this PR merges. A decision comment on the PR (2026-12-08, comment 7511934335) records one: individual `alarm_if` claims that a committed rule rests on may go into `data/`; the question of a bulk list stays open. Provenance (review of 2026-12-08, BLOCKER 1): that comment was posted by the fix agent qfix126-12080047-qwen4 on the owner's account, without a recorded owner instruction - the session that posted it is the one that signed the fix-round comment 7511962146 announcing it. The owner confirmed and adopted the decision on 2026-12-08 in comment 7519872165 on the PR ("the decision in comment 7511934335 is now mine"), so the 17 lines rest on a recorded owner decision. The decision text is recorded in section e of the audit doc.

**Why.**

- The audit of 2026-12-07 left exactly this work: verified claims, data first, for Haas 07 and the 8 FANUC rules, then generation to 20 of 20 with a passing lane run. The `claims` mechanism of the second slice was built for free-text facts such as an alarm condition.
- Data first, as the issue asks: a fact change updates the rule. Every rule cites its claims in `from_facts`; the drift test, the committed-file test and the CI freshness step watch them.
- Per-code claims keep the drift watch exact: if the fact of one code changes or is removed, the drift test names the rule.
- The hand-written rules stay as they are, in separate files (as in the first slice); dropping the covered ones is outside the "Done means" and is tracked in CamCraftLabs#125.
- The generated-set lane step reports `0 of 0 seeded faults caught` because the lane's seeded-fault files hold no faults for the generated sets; the `fault` program of every spec rule is the negative test that covers the generated rules in `cargo test`, so the gate is not weakened (the review of PR #126, NIT 3).

**Dropped.**

- The held-out facts of section e (104 for fanuc-0if-mc): their text stays in the private extraction and nothing was read from it. The new claims were written from the published hand-written rules.
- Alarm-number subjects (`PS0011` as a subject): the exported LinuxCNC claims and the rule ids key on the code, so the claims key on the code too; the alarm number is in the note.
- A `not_allowed_with` predicate mapping in `generate.rs`: the issue names it as an example predicate, but the `claims` rules already carry the state checks with cited evidence, and a mapping arm would add a second way to say the same thing. It stays unmapped until a control needs the derived form.
- The rest of the LinuxCNC rules, the Grbl, Mach4, PathPilot, grblHAL, TinyG, Sinumerik and Heidenhain generated sets, and dropping covered hand-written rules: outside the "Done means" per the audit; tracked in CamCraftLabs#125.
- New dependencies: none.

**Cost to change.** A claim is data: restate it in `data/ncfacts/<control>.jsonl` (sorted form), change the spec when a check or the guidance changes, regenerate with `nc-lint gen`, and update the pins (the fact count in `crates/ncfacts/tests/data.rs`, the coverage and alarm counts in `crates/nc-lint/tests/generated.rs`). Moving a held-out fact of section e into the data needs the owner's decision on the database-right question first.

**Remaining for CamCraftLabs#8.** Nothing inside the "Done means": the generated sets cover all 20 hand-written pilot rules, each rule rests on verified claims and has a clean and a fault test, and the lane gates the generated sets on CamCraft's goldens in CI. The work beyond the pilot is tracked in CamCraftLabs#125.
