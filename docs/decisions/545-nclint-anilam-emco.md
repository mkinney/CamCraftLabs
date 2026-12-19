---
issue: 545
summary: "nc-lint rule sets for six ANILAM and EMCO controls of the CamCraftLabs#539 export (ANILAM 5300M 29 rules, 6000i 45, EMCOTRONIC TM 02 11, F1-CNC 19, EMCOTRONIC M2 10, WinNC FANUC 31i turn 12; 126 rules); agie-agievision, ANILAM 3300M and both WinNC Fagor 8055 sets are skipped (script functions; conversational programs and cycle screens); a cycle word that only a claim note marks as required is a warning"
---

## CamCraftLabs#545 - nc-lint rule sets: ANILAM and EMCO controls of the CamCraftLabs#539 export

**Decided.** Six of the ten controls get a generated rule set, 126 rules in all. Each rule names its verified `ncfacts` claims in `rules/generated/spec/<control>.toml`; the set is in `nc-lint` and the fold-in crate.

| Control | Rules | Errors | Warnings |
|---|---|---|---|
| `anilam-5300m` | 29 | 7 | 22 |
| `anilam-6000i` | 45 | 19 | 26 |
| `emco-emcotronic-tm02` | 11 | 6 | 5 |
| `emco-f1-cnc` | 19 | 5 | 14 |
| `emco-winnc-emcotronic-mc` | 10 | 5 | 5 |
| `emco-winnc-fanuc31i-tb` | 12 | 4 | 8 |

Four controls get no set:

- `agie-agievision`: the claims are about SBL script functions, catalogue fields and name lengths. On NC text they give only two pairs of modal codes (G70/G71, G90/G91). G01 to G03 must be repeated in each block, and no check kind reads that.
- `anilam-3300m`: conversational programs with French text instructions, not word-address blocks, as `anilam-3000m` in wave 9 (CamCraftLabs#445).
- `emco-winnc-fagor8055-mc`: conversational cycle screens. No claim gives a required word, a conflict, a block rule or a group on NC text.
- `emco-winnc-fagor8055-tc`: the same as the mill version.

**Why.** A rule is an `error` when a claim says so and the check reads everything that it needs: a `requires_word` or `needs_decimal_point` claim, a `conflicts_with` claim that refuses the codes, a code alone in its block, or a claim that names the alarm (F1-CNC alarms A03, A04, A05 and A15).

It is a `warning` when:

- the last code of a group wins (TM 02 p. 26, EMCOTRONIC M2 p. 35), or two codes only cancel each other (F1-CNC G90/G91 and G40/G45 to G48);
- the word "required" stands only in the note of a `takes_word` claim: the cycle words of both ANILAM controls, of the F1-CNC pocket G72 and of the ManualGuide i cycles of the 31i. The drift test does not watch a note;
- an address range has no named reaction;
- an axis word of G28 is missing: the control then does not move, and gives no alarm.

There is one rule for each required word, because `any_of` is met by one word of its list. This makes the 6000i set long.

Limits of the sets, on purpose:

- ANILAM-5300M-06 checks G40 with G2 or G3 in one block only, because G40 alone after an arc is allowed there (p. 256). The 6000i gives an alarm for it (p. 264), so ANILAM-6000I-05 reads the modal arc too.
- "Alone in its block" rules (G4, G72, G1000, G7.1) see other G codes, not other words.
- The F1-CNC ranges are the metric ones, which are wider than the inch ones. A value between the two passes on a machine that is set to inch. F below 2 passes, because F0 to F4 is a switch in the M06 block.
- EMCO-WINNC-EMCOTRONIC-MC-03 asks for F with G01 and G02. The data has no such claim for G03.
- The 31i cycle rules cover the words that set a feed, a depth or a distance (F, E, V, L, B, C). Other required words, for example the cutting direction, have no rule.

**Dropped.** Checks whose claims disagree or that no check kind can read:

- 5300M: G53 while compensation is on (p. 60 refuses it, p. 259 permits it); D and F of G49 (each is required only with the other); a G22 axis word (G22 alone cancels).
- 6000i: a T word while the scaling G72 is on (no state for it); the angle C of G68 (G68 alone cancels); H of G181 and X, Y of G175 (they have a default); pocket limits that depend on the tool diameter.
- TM 02: the O range (p. 17 and p. 25 disagree); a T change during compensation (no check for "any T"); a direct change from G41 to G42 here and on the EMCOTRONIC M2 (the check state does not hold the side).
- F1-CNC: the X range (the data has only the radius range of X); A06, M03 missing (a drawing program needs no spindle).
- EMCOTRONIC M2: both axes of G84 to G86 (the claim does not say which two); G92 while G59 is active (no state).
- 31i: R with G99 (G99 is also feed per revolution in G code group A); the blocks next to a chamfer or radius; E of G1525 (no range check for one code).

**Cost to change.** Edit the spec, run `sh scripts/nclint-regen.sh`. The test `crates/nc-lint/tests/generated_545.rs` pins the rule and error count of each set.
