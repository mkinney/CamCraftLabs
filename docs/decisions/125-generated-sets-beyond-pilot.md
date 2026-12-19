---
issue: 125
summary: "generated rule sets for all 11 controls and 140 rules; the former hand-written files become empty pointers; seeded-fault files retire because every generated rule has a clean/fault test; the generator carries dialect and keywords; only individual rule-tied claims enter ncfacts, while bulk lists stay held out and the database-right question remains open for the owner; no split needed"
---

## CamCraftLabs#125 - generated rule sets beyond the pilot

**Decided.**

- Generate rule sets for all 11 controls that had hand-written rules: FANUC 0i-F, Grbl, grblHAL, Haas NGC, Heidenhain TNC 640 ISO, LinuxCNC, Mach4, Sinumerik 810M, Sinumerik 840D sl / 828D, TinyG and Tormach PathPilot. The generated sets hold 140 rules and every rule names the `ncfacts` claims it rests on.
- Keep every `rules/<control>.toml` file as an empty pointer with its original control and title. The family table and existing callers keep working, while `rules/generated/<control>.toml` is the only place a rule is defined. The lane's default rules directory is `rules/generated`.
- Point the other repository consumers at `rules/generated`: the fold-in JSON parity test, the Discord bot loader, the review-card nc-lint test, recording script and guide. This keeps a retired pointer from turning a real finding into a false pass.
- Retire the `lane/seeded-faults*.toml` files. Every generated rule has a reviewed clean program and faulty program in its spec, and `every_rule_has_facts_and_a_test_that_fires_it` checks that the rule stays silent on the first and fires on the second. The generated nightly lane still lints CamCraft's goldens and catalog and keeps one end-to-end golden-copy fault that must fail through the lane exit code.
- Extend the generator with set-level `dialect` and `keywords` so generated Heidenhain and other non-default tokenization sets reproduce their hand-written behavior.
- Regenerate the fold-in crate's JSON copies from the generated TOML. The JSON schema does not carry the generator's internal `from_facts` list, so the parity test removes that field before comparison and still checks that both engines return the same findings.
- Add only individual claims that named generated rules rest on, restated in our own words with their public source and page. This adds 51 claims across Grbl, grblHAL, Heidenhain TNC 640, LinuxCNC, Mach4, Sinumerik 840D and TinyG; Sinumerik 810M and PathPilot needed no new claim.
- Finish the remaining code items of #125 in this PR: the work is one coherent change to generator support, generated specs and rules, retirement pointers, tests and the generated lane.
- This PR refers to #125 and does not close it. #125 stays open because it also tracks the database-right question in section e of the ncfacts audit, which needs the owner and has no other issue (review of PR #152 at 3e44b7c, BLOCKER 1).
- The pilot scripts (`pilot/run-pilot.py`, `pilot/seeded-faults.py`, `pilot/controls/seeded-faults.py`) lint with `rules/generated`, so a retired pointer cannot make them report zero findings.

**Why.**

- #8 proved the generator on the 20 pilot rules. #125 extends that proof to the rest of the published control rules without duplicating the same check in a hand-written file.
- Data-first keeps each check tied to cited evidence. The committed-file test, drift test and CI freshness check make a claim change regenerate the rule in the same change.
- Clean and faulty spec programs give every rule the same negative-test gate; the deleted fault files were a second representation of the same guarantee and could drift from the rules they named.
- Empty pointers preserve the one-file-per-family contract and let existing consumers keep their file names while the generated directory becomes the source of truth.
- Individual rule-tied claims stay inside the decision already recorded for #8. They are not a bulk alarm or message list, so this PR does not decide the separate database-right question in section e of the ncfacts audit; that question remains open for the owner.

**Dropped.**

- Keeping duplicate hand-written rules next to generated ones. The comparison was done before retirement, and the files now contain pointers only.
- Rebuilding `lane/seeded-faults*.toml` for generated rules. Their clean/fault programs already cover every rule, and duplicating them would add another file that must stay in step.
- Parsing free-text alarm objects into checks. Each such rule still states its reviewed check in the spec and names its claim; the generator does not guess a check from prose.
- Publishing held-out bulk alarm or message lists. They stay held out until the owner decides the database-right question.
- A new dependency. The generator uses the existing TOML and `ncfacts` support.

**Cost to change.** A rule change means editing its spec, adding or restating the tied claim in `data/ncfacts/<control>.jsonl`, running `nc-lint gen`, and updating the count pins in the tests. Adding a control means adding a spec and generated file, extending `CONTROLS` and the family table, and rerunning the generated-freshness and drift checks. Moving a held-out bulk list into `data/` would need the owner's database-right decision first.
