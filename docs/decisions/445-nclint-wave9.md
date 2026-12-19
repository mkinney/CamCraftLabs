---
issue: 445
summary: "nc-lint wave 9: generated rule sets for eight controls from verified ncfacts (Allen-Bradley 9/Series, Brother TC-31A and TC-32B, Beckhoff TwinCAT CNC, ANILAM 5000M, 6000M and 4200T, Bosch CC 100 M; 70 rules); agie-agievision is skipped (0 exported facts: message manual only, by the batch 1 audit) and ANILAM 3000M is skipped (conversational cycle blocks, nothing checkable); a rule is a warning where the claim is inferred, the block is taken, or the check reads less than the control does"
---

## CamCraftLabs#445 - nc-lint rule sets, wave 9

**Decided.** Eight controls get a generated rule set, 70 rules in all. Each rule names its verified `ncfacts` claims in `rules/generated/spec/<control>.toml`; the set is in `nc-lint`, the fold-in crate and the web page.

| Control | Rules | Errors | Warnings |
|---|---|---|---|
| `allen-bradley-9series` | 9 | 8 | 1 |
| `brother-tc31a` | 16 | 10 | 6 |
| `brother-tc32b` | 11 | 8 | 3 |
| `beckhoff-twincat-cnc` | 8 | 7 | 1 |
| `anilam-5000m` | 9 | 3 | 6 |
| `anilam-6000m` | 5 | 3 | 2 |
| `anilam-4200t` | 3 | 3 | 0 |
| `bosch-cc100m` | 9 | 6 | 3 |

The issue says to start only after CamCraftLabs#435 is merged, and gives the check: `data/ncfacts/<control>.jsonl` exists on main. That export is finished (CamCraftLabs#435, PR #504). Nine of the ten files are there; `agie-agievision` exports no facts on purpose, so it has no file. The issue lets a control with too few verified facts be skipped with its reason here, so the ten controls are all settled: eight sets and two skips.

Two controls get no set:

- `agie-agievision`: 0 exported facts, so there is nothing to generate from. Its only source is a message manual. The 249 facts that the issue counts are those extracted into the private knowledge graph: the batch 1 audit dropped 48 as unverified, held the other 201 as a bulk message list and exported none (`docs/ncfacts-audit/batch-1.md`), and `docs/ncfacts.md` lists the control among the three that export nothing on purpose.
- `anilam-3000m`: the claims describe conversational cycle blocks (subjects such as "Arc" and "Basic Drill Cycle" and their parameter fields), not word-address program text. Almost every claim is `takes_word` or `note`; the four code-like subjects carry only `takes_word`, and nothing says a word is required, a block forbidden or two codes in conflict. As with the MAZATROL skip of wave 6, a set here would give no findings and look like a clean bill; skipping is honest.

Each set has a test in `crates/nc-lint/tests/generated_wave9.rs`: one good and one bad line per control, both engines giving exactly the expected finding, and a shared mill program that stays clean under all eight sets. The generated-set tests read the spec folder, so no control list or rule count inside them changes; the fold-in parity floor stays a floor. Each shared list gets one line per control (`crates/nc-lint/src/builtin.rs`, `crates/camcraft-nclint/src/builtin.rs` of the fold-in crate, and the test list of `scripts/nclint-regen.sh`); everything else is a new file.

**Why.** A rule is an `error` only when a claim says the control alarms or refuses, and the check reads everything that it needs. It is a `warning` when:

- the claim says the block is taken or the modes are mutually exclusive without saying which one holds: the Allen-Bradley group rule (p.299: the codes of a group execute sequentially, left to right), the Brother TC-31A G43/G44/G49 group (p.65: the last code wins), Bosch G90 with G91 (p.126: activating one cancels the other) and Bosch G93, G94 and G95 (p.129: no claim says which the control runs). The Brother TC-31A G54-G59, G68/G69/G168 and G90/G91 groups and the Beckhoff groups are errors: no claim says the last code wins for them (TC-31A p.65 says it only for G40-G42 and G43/G44/G49), and the Beckhoff G90/G91 claim (p.124) says the combined block is an error in the default exclusive mode;
- the claim says every word of a cycle is required, but nc-lint can only check that at least one is present (Brother TC-31A G36 to G39, TC-32B G36, G38 and G39, ANILAM 5000M G73, G75, G77, G79, G178 and G179, 6000M G79 and G179). These say "Inferred" and fire only when the block holds none of the words;
- the claim does not say the block fails: Brother G54.1 (p.54: it selects with P1 to P48), Beckhoff G96 (p.624: the mode stays off without an S) and Bosch G92 (p.128: "should not" be used, with no alarm).

Limits of the sets, on purpose:

- The Brother TC-32B interpolation rule reads only the compensation side of its claim: nc-lint has no rotation state for G68 and G168.
- The Bosch G92 rule reads only the radius side (no tool-length state).
- The Allen-Bradley group rule leaves out group 00, which is non-modal.
- The Beckhoff M-code spindle groups have no G-code claims; the M03, M04 and M05 rule rests on the same-block claims of p.609.
- The plane-change rules (ANILAM 6000M, Bosch) name G17, G18 and G19 by their own `is_a` claims, because the conflict claim names the plane as a range or names only G17. The claims refuse a *change* of plane, so both use the `plane_change` flag of `forbidden_while`: a block that re-commands the plane already active is not flagged, as in the EMCO WinNC sets of CamCraftLabs#437.
- The rules have a `why` but no `impact` and no suggested fix, as in every set but Fanuc and Haas.

**Dropped.** Checks whose claims name ranges, conditions or a second meaning, or a state the engines do not have:

- Allen-Bradley G16.1: R is required "in the initial activation block", which nc-lint cannot tell from a later re-command, and its conflict lists are ranges and conditions (home-return codes, I/J/K arcs in G02 and G03, work-offset changes). G68: its block may hold only some other G codes (the plane and mode codes), so the alone-in-block check would refuse good blocks, and "no circular move immediately following" has no state. G31 and G37 carry the same "immediately following block" claim. G40, G41 and G42 forbid an arc only on the compensation entry and exit move, while an arc during compensation is fine, so the state check would over-fire. G15 refuses axis words in its block, and no check forbids a word letter on one code.
- Brother TC-31A: the range groups (G00-G03, G40-G42, G73-G89, G177-G189) have no single-code claims, so the generator cannot build them; G22 and G23 have no modal-group claim of their own (their conflicts name ranges in the object). TC-32B has no single-code modal-group claim at all, so it gets no same-group rule.
- Beckhoff: the "path interpolation" group is left out, because its claims say G331 and G332 are deselected by modal motion blocks, so their coexistence is not a contradiction.
- ANILAM 5000M G49 (elbow milling): the B, C and K words are "Required" only as `takes_word` claims, so no rule asks for them. Its conflict with cutter compensation is checked (rule 09, with G5, G6, M700 and M701, as on the 6000M).
- ANILAM 4200T: M98 "alone on its block" (the alone-in-block check reads G codes only), the compensation-start claim that G41 and G42 must include a G00 or G01 move (no check requires another code's presence), and the arc-in-the-compensation-block claims (an arc during compensation is allowed, so the state check would over-fire).

Also left out: rows in `lane/families.toml`, so the nightly lane does not use these sets yet; the new controls have no CamCraft post family, so there is no posted program to lint by hand. The README carries no control count to update (wave 8 made it point at `rules/generated/`).

**Cost to change.** `sh scripts/nclint-regen.sh` rewrites every set from its spec and the data, rewrites the fold-in JSON copies and runs the tests (CamCraftLabs#363); for one control, `nc-lint gen rules/generated/spec/<control>.toml --out rules/generated/<control>.toml` and `UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity` do the same. A new set needs its spec and one entry each in `crates/nc-lint/src/builtin.rs` and `crates/camcraft-nclint/src/builtin.rs`. An engine state for rotation would let the dropped rotation claims become rules. If a later audit exports program facts for `agie-agievision`, it can get a set the same way; the test `every_control_of_the_issue_has_a_set_or_a_reason` then fails as a reminder.
