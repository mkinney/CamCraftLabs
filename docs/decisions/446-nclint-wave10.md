---
issue: 446
summary: "nc-lint wave 10: generated rule sets for seven controls from verified ncfacts (FANUC 0i-MA 5 rules, FANUC 15i-MB 10, DynaPath Delta 3, Doosan PUMA lathe 5, EMCO WinNC Sinumerik Operate mill 4, Doosan PUMA MX TT 2 and PUMA TT 31i 1; 30 rules); Cincinnati Acramatic 2100E and EMCO WinNC 810 T are skipped (operator-panel tables; conversational cycle parameters); Fadal CNC88 already has its set from CamCraftLabs#363; group bundles are errors on the two Fanuc sets, warnings elsewhere, and a rule is a warning where the claim is inferred or states no reaction"
---

## CamCraftLabs#446 - nc-lint rule sets, wave 10

**Decided.** Seven controls get a generated rule set, 30 rules in all. Each rule names its verified `ncfacts` claims in `rules/generated/spec/<control>.toml`; the set is in `nc-lint` and the fold-in crate.

| Control | Rules | Errors | Warnings |
|---|---|---|---|
| `doosan-puma-lathe` | 5 | 0 | 5 |
| `doosan-puma-mx-tt` | 2 | 0 | 2 |
| `doosan-puma-tt-31i` | 1 | 1 | 0 |
| `dynapath-delta` | 3 | 0 | 3 |
| `emco-winnc-sinumerik-operate-mc` | 4 | 3 | 1 |
| `fanuc-0i-ma` | 5 | 1 | 4 |
| `fanuc-15i-mb` | 10 | 4 | 6 |

The issue's tenth control, `fadal-cnc88`, already has a generated set on main: CamCraftLabs#363 merged 13 rules built from the same `data/ncfacts/fadal-cnc88.jsonl` claims (commit `9eb4003b`, merged with the wave 3 work). This PR leaves that set as it is and adds no second one, so the control is covered and the issue's list is complete: eight controls with a set (seven here, Fadal from #363), two skipped.

Two controls get no set:

- `cincinnati-acramatic-2100e`: its claims describe the operator panel. The Fixture, Pallet, Multiple Setup, Process Control and Tool Offsets tables have field lists and value ranges, and the `$` system variables have their own limits; the only block-level claims are the colon-block D and H cancels, whose subject is not a program code. No claim says that a G code needs a word, its own block or a group, or that two codes conflict, as sinumerik-840c in wave 8 (CamCraftLabs#443).
- `emco-winnc-sinumerik810-tc`: the takes_word claims are the R parameter lists of the conversational cycles (L93 to L99 name which R parameters each cycle reads, and which of them a machine uses is parameterised) and the alternative word forms of G1, G2 and G3 (a line by angle and endpoint or by two angles, a chamfer or a radius at the corner). Requiring any one of them would flag good programs. The only limits are program structure: fourfold subroutine nesting, P 1 to 99 (maximum subroutine runs) and L90 to L100 reserved for the cycles. No claim of a required word, a conflict, a block rule or a group on NC text.

**Why.** A rule is an `error` only when a claim says so and the check reads everything that it needs:

- the claim documents the control reaction: an alarm, "cannot be executed", an error message. FANUC-15I-MB-02 (the plane switch while compensation is on raises an alarm and stops the tool), FANUC-15I-MB-03 (G31 with compensation on alarms), DOOSAN-PUMA-TT-31I-01 (G68 or G69 with another command raises an alarm);
- a `requires_word` claim, which states the need and not only that the code takes the word: EMCO WinNC Operate G4 (F or S) and G33 (Z and K: one rule for each word, because `any_of` is met by one word of its list);
- an alone-in-block `same_block` claim, as the Fagor set does (CamCraftLabs#437): FANUC-15I-MB-09 (G51 programmed in a block of its own);
- the group bundle of the two Fanuc sets, FANUC-0I-MA-01 and FANUC-15I-MB-01, as the cincinnati-hawk-fanuc set does (CamCraftLabs#437): the group tables of those two manuals are explicit, and the rule says the control alarms or keeps only one.

It is a `warning` when:

- the claim says that a code takes a word, not that it needs it, or the need is inferred: the `why` says "Inferred". FANUC-0I-MA-04 (F on a G01 to G03 move, modal), DYNAPATH-DELTA-03 (F on every G01 block in G93, which the manual holds for one block), the five DOOSAN-PUMA-LATHE rules (D for G41/G42, H for G43, P for G54.1, S for G96/G97, P for M03 to M05 on this lathe);
- the conflict has a silent consequence: FANUC-0I-MA-02 (G02 with R and I J K: R takes priority, I J K are ignored), FANUC-0I-MA-03, FANUC-15I-MB-04 to FANUC-15I-MB-08 and FANUC-15I-MB-10 (a cycle or a mode is cancelled or ignored, an M code is dropped without a message), EMCO-WINNC-SINUMERIK-OPERATE-MC-03 (G25 and G26 in separate blocks, no reaction named);
- the range has no documented reaction: the two DOOSAN-PUMA-MX-TT rules (N 1 to 99999, O 1 to 8999).

Limits of the sets, on purpose:

- FANUC-15I-MB-06 and FANUC-15I-MB-08 read one block. A G54 in a later block while G68 is still active is not found, so the suggested fixes of rules 07, 08 and 09 never move a forbidden code behind G68 or G51 without the cancel (G69 or G50) first.
- The FANUC-0I-MA-01 group list leaves out group 00, whose codes are not modal, and group 03, which has no claim in this data. FANUC-15I-MB-01 bundles the twenty groups the manual's table names; G92 has no group claim in the 15i-MB data, so the G92 pairs come from the conflict claims of rules 06 and 08.
- The M code pair rules (FANUC-0I-MA-05, FANUC-15I-MB-10) pair only the seven codes the claims name. M03 with M08 in one block is common and no claim forbids it; the general claim says M codes are "normally 1 per block, up to 3 on some machines", which is not absolute, so there is no max-per-block M rule.
- The DynaPath set has no same_group rules: two codes of one modal group in a block are two G codes in a block, which DYNAPATH-DELTA-01 already refuses. DYNAPATH-DELTA-03 triggers on G01 blocks only: the tool tracks G00 to G03 as the motion codes, and G21 (in-position interpolation), which the claim also names, is not one of them.
- DOOSAN-PUMA-TT-31I-01 is the whole set: the other G code claims of that control are `is_a` and takes_word notes, and one claim says different groups can share a block, so there is no group rule to make. The set stays thin rather than padded.

**Dropped.** Checks whose claims disagree, that depend on a machine parameter, or that no check kind can read:

- Cincinnati: the panel table field lists and `$` system variable ranges (not NC text), the colon-block D and H cancels (the subject is not a program code).
- WinNC 810 T: the cycle R parameter lists and the G1/G2/G3 alternative word forms (see above); the L, P and nesting limits are program structure, not a check of one block.
- DynaPath: the G10 mode claim ("error on other G code while active", rule 01 already refuses two G codes in a block); G04 alone ("cannot contain other axis motion", no check kind, and the same file says G04 takes X); M02 and M30 "no motion allowed in block" and M06 "no G code or motion allowed" (no check kind for motion); the G93 F range (.006 seconds to 10 minutes is a physical time, not the F word value; word_range has no mode condition, and F means another thing in G94 and G95).
- Doosan MX TT: G96 with M03 or M04 for spindle rotation, no check kind asks for another code, and M03 is modal, so a same-block rule would flag good programs.
- EMCO WinNC Operate: M6 with the T call, the claim holds only for standard non-random tool changers, and without the machine configuration the rule would flag good programs.
- Fanuc: 0i-MA G53 requires_word "G90 IP_" and 15i-MB G53 takes_word "IP", a compound or two-letter object the word checks cannot name; 0i-MA B and 15i-MB G93/G94/G95 F needs_decimal_point "depends on P3450#0" or "P2400#0", which needs the machine parameters; 15i-MB I, J, K and E decimal claims say "no" or "optional", and the generator takes only "yes".

Also left out: rows in `lane/families.toml`, so the nightly lane does not use these sets yet, as in waves 2 to 8. None of the controls of this wave has a post family in the lane (the Doosan family there is the DNM post, a different control), and no posted program was linted with these sets.

The rules have a `why` and most have a suggested fix; a report labels a finding by its severity, and an `error` still makes the command exit 1.

**Cost to change.** Edit the spec, run `nc-lint gen` for that control and `UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity`. A new set needs its spec and one entry each in `crates/nc-lint/src/builtin.rs` and `crates/camcraft-nclint/src/builtin.rs`; the wave test `crates/nc-lint/tests/wave10.rs` pins the rule count of each set, and `generated.rs` picks up every spec in the folder.
