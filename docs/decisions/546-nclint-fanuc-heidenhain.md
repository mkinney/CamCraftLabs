---
issue: 546
summary: "nc-lint rule sets for seven controls of the CamCraftLabs#539 export (FANUC 21i-MA 18 rules, FANUC 16i/18i-TA 20, Heidenhain TNC 320 ISO 17, TNC7 basic ISO 15, Weihong NcStudio 11, WinNC Sinumerik Operate turn 4, Flow FlowCUT 1; 86 rules); Heidenhain TNC 310 and TNC 406 and the Mazak Integrex Matrix are skipped (Klartext only; machine parameter tables); no Heidenhain set asks for M2 or M30, because a called program must not have them"
---

## CamCraftLabs#546 - nc-lint rule sets: FANUC, Heidenhain and other controls of the CamCraftLabs#539 export

**Decided.** Seven of the ten controls get a generated rule set, 86 rules in all. Each rule names its verified `ncfacts` claims in `rules/generated/spec/<control>.toml`; the set is in `nc-lint` and the fold-in crate.

| Control | Rules | Errors | Warnings |
|---|---|---|---|
| `emco-winnc-sinumerik-operate-tc` | 4 | 1 | 3 |
| `fanuc-16i-18i-ta` | 20 | 10 | 10 |
| `fanuc-21i-ma` | 18 | 6 | 12 |
| `flow-flowcut` | 1 | 0 | 1 |
| `heidenhain-tnc320` | 17 | 1 | 16 |
| `heidenhain-tnc7-basic` | 15 | 1 | 14 |
| `weihong-ncstudio` | 11 | 4 | 7 |

Three controls get no set:

- `heidenhain-tnc310`: the facts are about conversational (Klartext) programs only, and the tokenizer reads ISO programs.
- `heidenhain-tnc406`: the same, for a die-sinking control.
- `mazak-integrex-matrix`: the facts are machine parameters (F, TC and similar tables) and their ranges. No claim gives a required word, a conflict, a block rule or a group on NC text. An F rule from these facts would be wrong, because F10 there is a parameter number and not a feed.

**Why.** A rule is an `error` when a claim says that a word is required, that two things cannot meet, that a code stands alone in its block, or that the control gives an error, and the check reads everything that it needs.

It is a `warning` when:

- the last code of a group wins (21i-MA p. 42), or no claim names a reaction (FlowCUT groups);
- the control drops a canned cycle without an alarm (21i-MA cycles with G00 to G03);
- the word "required" or "not together" stands only in the note of a claim. The drift test does not watch a note;
- an address range or a Q parameter range has no named reaction;
- claims leave room for a legal use: G53 during compensation (21i-MA p. 86 refuses it, pp. 252 to 256 describe it) and G96 without P (p. 108 gives a default for P0).

Limits of the sets, on purpose:

- Neither Heidenhain set asks for M2 or M30. No claim requires them, and a called program must not contain them (TNC 320 p. 261). The TNC 640 set has such a rule; it is not changed here.
- The TNC7 basic set does not check the program frame: its facts require the end block N99999999 (p. 622) but do not name the `%` header line.
- The Q ranges are the widest of the cycles. Some cycles are narrower (Q201 not above 0 in the OCM cycles), so a value that only such a cycle refuses passes.
- "Alone in its block" rules see other G codes, not other words.
- FANUC-21I-MA-03 and WEIHONG-NCSTUDIO-01 read G40, G41 or G42 with an arc in one block only.
- FANUC-16I-18I-TA-02 and -03 (X with U, Z with W) read G0 and G1 moves only, because U and W have another meaning in the turning cycles.

**Dropped.** Checks whose claims disagree or that no check kind can read:

- 21i-MA: G107, the other form of G07.1, during compensation (the conflict claim names G07.1 only); codes refused while scaling, mirror image, rotation or cylindrical interpolation is on (no state for them); the P range 1 to 48 of G54.1 (no range check for one code); the G range 0 to 99 (p. 58 and p. 286 have G107 and G150); G04 without X or P (it is an exact stop, p. 79).
- 16i/18i-TA: work offsets and G0 while G112 or G107 is on (no state); X or Z required with G0 and G1 (a block with only U, W or C is a move too); G28 C0 alone (the check cannot tell it from G28 U0).
- NcStudio: G28, G29, G53 and G92 while scaling is on (no state); G76, G87 and G88, which the control does not support (no check kind for a list of refused codes); whole numbers for P in a cycle (P of G51 has decimals).
- Sinumerik Operate turn: cycle parameters (they are read by position in the call).
- TNC7 basic: M120 with M128 (only while compensation is on and M120 is active).

**Cost to change.** Edit the spec, run `sh scripts/nclint-regen.sh`. The test `crates/nc-lint/tests/generated_546.rs` pins the rule and error count of each set.
