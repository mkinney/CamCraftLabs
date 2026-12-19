---
issue: 450
summary: "nc-lint wave 14: generated rule sets for Sinumerik 802D turn (8 rules), SYNTEC lathe (4) and SYNTEC mill (4) from verified ncfacts; Yasnac LX3 already has its set from CamCraftLabs#363; Traub TX 8F is skipped (course notes: optional word lists, next-block and geometry rules, no claim a check of one block can read); a rule is a warning where the claim text is only in its note, the claim is narrower than the check, or the consequence is silent"
---

## CamCraftLabs#450 - nc-lint rule sets, wave 14

**Decided.** Three controls get a generated rule set, 15 rules in all. Each rule names its verified `ncfacts` claims in `rules/generated/spec/<control>.toml`; the set is in `nc-lint` and the fold-in crate.

| Control | Rules | Errors | Warnings |
|---|---|---|---|
| `sinumerik-802d-turn` | 8 | 7 | 1 |
| `syntec-lathe` | 3 | 2 | 1 |
| `syntec-mill` | 4 | 3 | 1 |

The issue's fifth control with a set, `yasnac-lx3`, already has one on main: CamCraftLabs#363 built 10 rules from the same `data/ncfacts/yasnac-lx3.jsonl` claims (commit `2ae0cce4`). This PR leaves that set as it is and adds no second one, as wave 10 did for `fadal-cnc88` (CamCraftLabs#446). So the issue's list is complete: four controls with a set (three here, Yasnac from #363), one skipped.

One control gets no set:

- `traub-tx8f`: the 346 verified claims are course notes for the TX 8F. Most are `takes_word` lists of optional words ("ten optional words" for G0 and G1). The block rules are about the next block (a transition chamfer D or radius R "next block must be G1, G2 or G3"; a block with A only "must be followed by" X, Z and A), about geometry (R only for a tangential transition), or about program structure (sub-routine numbers 8000 to 8999, macro call-ups G251 to G299, generic subroutines end with M99). M17 and M18 "must be entered in a separate block", but only in the claim note, and no check kind refuses other words next to an M code. No claim gives a required word, a same-block conflict or a group that a check of one block can read, as sinumerik-840c in wave 8 (CamCraftLabs#443).

**Why.** A rule is an `error` when a claim says so and the check reads everything that it needs:

- a limit claim of a word: SINUMERIK-802D-TURN-02 and 03 (at most 5 M and 3 H functions in a block), 04 to 07 (T, D, P and X ranges);
- the group claims of the 802D (pp. 121 to 123), with the note on page 121 that a block holds one G code of each group: SINUMERIK-802D-TURN-01;
- a `requires_word` claim: SYNTEC-LATHE-01 (p. 192) and SYNTEC-MILL-01 (p. 169), M06 needs T. The T may stand in an earlier block (`scope = "modal"`), because the claim says only that M06 does not choose the tool;
- a `conflicts_with` claim that says "cannot" or names an alarm: SYNTEC-LATHE-02 (G12.1 and G13.1 with G41/G42 on), SYNTEC-MILL-02 (G40, G41, G42 only in G00 or G01, not G02 or G03), SYNTEC-MILL-03 (G43.4, G43.5 and G53.6 with G41/G42 on).

It is a `warning` when:

- the claim text that makes the rule is in the claim's note, not its object, so the drift test does not watch it: SINUMERIK-802D-TURN-08 (G4, G74 and G75 in their own block);
- the claim is narrower than the check: SYNTEC-LATHE-03 names taper and spiral threads in G96, and the check refuses each G33 in G96;
- the consequence is silent: SYNTEC-MILL-04, a group 01 code in a G73, G76 or G84 block cancels the cycle, no alarm is named.

Limits of the sets, on purpose:

- SINUMERIK-802D-TURN-01 leaves out group 2 (G4 and G74 have two different group texts, so neither has two verified codes) and group 3 (TRANS, ROT and the other frame keywords are not G codes). G97 has no group claim in this data, so group 15 is G94, G95 and G96.
- SINUMERIK-802D-TURN-04 lets T0 through: the claims start at T1, but no claim says that T0 is an error. SINUMERIK-802D-TURN-07 takes the X claim (±0.001 to 99999.999) as the span -99999.999 to 99999.999, so X0 stays clean.
- SYNTEC-MILL-04 is a `same_group` check of the group 01 codes with the three cycles: it also flags two group 01 codes, or two of the cycles, in one block. The claims say that each of those cancels the cycle too (pp. 105, 113, 130).

**Dropped.** Checks whose claims disagree, that depend on a machine parameter, or that no check kind can read:

- 802D: the S range (0.001 to 99999.999, and S0 is a common stop); the R parameter, H index, CYCLE93 to CYCLE98 parameter and name length limits (assignments and cycle calls, not words of a block); G94/G95 needs a new F (no check kind over two blocks); T, D, S, M and H together at most 10 (no check kind counts several letters); G41 needs G18 (no state for "this plane is active"); the block number limit has the subject `:` (main block), not N.
- Syntec lathe: G04 P "decimal point is not allowed" (no check kind refuses a decimal point); G12.1 with G92, G52, G53 or G54 to G59 (no state for polar interpolation); G78.1 A (a list of allowed values, not a range); G51.2 needs G50.2 first (a note); G02/G03 R under 180 degrees, so no full circle with R (p. 19): the `full_circle_r` check tracks only the X, Y and Z endpoints and starts in G17, so an incremental arc such as `G02 X20. W-10. R10.` and an arc in a program without a written G18 (the lathe starts in G18, p. 34) were flagged as full circles. The rule waits for a check that tracks U/W and the lathe's start plane.
- Syntec mill: the K range (pp. 100 and 101 disagree, 0 to 999 and 0 to 9999, and K is also the arc centre in G18 and G19); G43.4 and G43.5 with G43 or G44, G43.5 with G91, G53 in G43.4 or G43.5, G05 in RTCP, G05.1 under G61 or G63, G68.3 in RTCP (no state for those modes); the Pr parameter ranges (machine parameters, not NC text).
- Traub: see above.

Also left out: rows in `lane/families.toml`, so the nightly lane does not use these sets yet, as in waves 2 to 10. None of the controls of this wave has a post family in the lane, and no posted program was linted with these sets.

**Cost to change.** Edit the spec, run `nc-lint gen` for that control and `UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity`. A new set needs its spec and one entry each in `crates/nc-lint/src/builtin.rs` and `crates/camcraft-nclint/src/builtin.rs`; the wave test `crates/nc-lint/tests/wave14.rs` pins the rule count of each set, and `generated.rs` picks up every spec in the folder.
