---
issue: 448
summary: "nc-lint wave 12: generated rule sets for all ten controls (KND K100Ti, KSE PCA, LNC-MILL, MatCam waterjet, Mazak PREVIEW laser, SmoothG lathe and SmoothX, Milltronics Centurion 7, Mitsubishi M700V lathe and machining center; 68 rules, none skipped); errors only where a claim states the need, an alarm or alone-in-block, same-group codes and address ranges are warnings; SmoothX leaves G90/G91 out of the group rule"
---

## CamCraftLabs#448 - nc-lint rule sets, wave 12

**Decided.** All ten controls of the issue get a generated rule set, 68 rules in all; none is skipped. Each rule names its verified `ncfacts` claims in `rules/generated/spec/<control>.toml`; the set is in `nc-lint` and the fold-in crate.

| Control | Rules | Errors | Warnings |
|---|---|---|---|
| `knd-k100ti` | 12 | 7 | 5 |
| `kse-pca` | 2 | 1 | 1 |
| `lnc-mill` | 3 | 1 | 2 |
| `matcam-waterjet` | 5 | 0 | 5 |
| `mazak-preview-laser` | 5 | 0 | 5 |
| `mazak-smoothg-lathe` | 9 | 8 | 1 |
| `mazak-smoothx` | 12 | 8 | 4 |
| `milltronics-centurion7` | 7 | 2 | 5 |
| `mitsubishi-m700v-lathe` | 6 | 0 | 6 |
| `mitsubishi-m700v-mc` | 7 | 2 | 5 |

Three sets are thin on purpose rather than padded: `kse-pca` (the data is mostly word meanings of a short reference manual: a group rule and the G04 dwell word), `lnc-mill` (the groups, G20/G21 alone and the H range; the many takes_word claims do not say a word is needed) and `matcam-waterjet` (most claims are about the operator screens and the HPGL input; the rules come from the G code table on p. 202).

**Why.** A rule is an `error` only when a claim says so and the check reads everything that it needs, as in waves 8 and 10 (CamCraftLabs#443, #446):

- a `requires_word` claim, which states the need and not only that the code takes the word: KND M98 P, M91 P, G70 P and Q, G36 X, G37 Z; KSE G04 X or F; Mazak SmoothX G35 K and G37.1 P and K (not zero: the claims say zero alarms), G71.1/G72.1 Q (not zero), G06.2 K, G02.2/G03.2 R; SmoothG G06.2 K, G02.2/G03.2 R and the punch tapping words; Milltronics G71 (mirror) X, Y or Z; Mitsubishi M700V MC G120.1 P. Where a claim lists several words, there is one rule for each word, because `any_of` is met by one word of its list;
- the claim documents the control reaction: KND G31 while tool nose compensation is on (alarm), Milltronics and SmoothX F on every motion block in G93 (error, alarm);
- an alone-in-block `same_block` claim, as the Fagor set does (CamCraftLabs#437), checked as "no other G code in the block": LNC G20/G21, SmoothX G07.1, G117, G118, G12.1, G13.1, G53.1, G68.3, G68.4, SmoothG G110, G111, G112, G12.1, G13.1, G50.2, G51.2, M700V MC G07.1, G12.1, G13.1, G120.1, G121, G54.4, G61.1.

It is a `warning` when:

- the rule is a modal group bundle and the manual says the last code of the group wins (KND p. 24, SmoothX p. 44, SmoothG p. 35) or the data names no reaction (KSE, LNC, PREVIEW laser, both M700V sets);
- the range or the integer form has no documented reaction: the N, O, M, S, T and H ranges of KND, LNC, PREVIEW laser, Milltronics and both M700V sets (the M700V lathe claims say a decimal point is "invalid" for N, O, M, S and T, not what the control does then);
- the manual says the last word wins: SmoothX D and H, M700V MC H (one per block);
- the claim gives no reaction: Milltronics G92 while cutter compensation is on, SmoothX G54.1 with G49, PREVIEW laser G40 on an arc block;
- the need is inferred from the notation of a table: the five MatCam rules (words written outside brackets on p. 202); their `why` says "Inferred".

Limits of the sets, on purpose:

- Group bundles leave out group 00 (one-shot codes) everywhere, and also: KND group 03 (the data puts G54 to G59 and G98/G99 in it together); SmoothX group 03 (the manual lets G90 and G91 alternate in one block to qualify single axis words, p. 48; the wave test checks that such a block lints clean); SmoothG group 09 (G90, G92 and G94 are turning, threading and facing cycles there, other codes in other G code lists); M700V lathe groups 15 and 19 (G68 is both mirror image and balance cut, G63/G64 are put in "13/19").
- "Alone in block" is checked as "no other G code": a block with an alone code and an M code is not found. That reads less than the claim, never more, so the check cannot refuse a good program.
- The G93 rules trigger on G01 to G03, the motion codes the tool tracks.
- The punch tapping F rule (SmoothG) accepts an F of an earlier block, because F is modal; the Z/X, R and I rules ask for the word in the cycle block.

**Dropped.** Checks whose claims disagree, that depend on a machine parameter or option, or that no check kind can read:

- KND: S 0 to 9999 (another claim gives S1 to S8 for the two-digit S); the decimal point claims (they depend on parameter P013 POD).
- Mazak SmoothX: G68 I, J and K (without them G68 is the 2D rotation, a good program); G68.2 alone (true for Type A only, Type B allows G00, G01, G90, G91 and F); G09 "with G01 to G03" (no check kind asks for another code in the block); G10 and G54.1 with P-word codes (the claim lists examples, not a closed set).
- Mazak SmoothG: G109 alone (two claims disagree: alone on p. 379, non-group-0 codes allowed on p. 371); G74 Z/W and G76 X(U)/Z(W) (the claims say the cycle starts on the block that has these words, pp. 202 and 212, so a G74 or G76 block without them is allowed and a rule would flag good programs).
- Mazak PREVIEW laser: D range (two claims disagree: 0 to 32 on p. 14, 01 to 64 on p. 32); G09 with G01 to G03 (as SmoothX).
- Milltronics: D 0 to 99 (G73 uses D as the clearance gap, p. 289, so the range would flag good cycles); M (the range depends on inch or metric input); S 1 to 99999 and K 1 to 1000 (K is also the arc center word).
- Mitsubishi M700V MC: G68 3D I, J, K (as SmoothX); G05 P0 to P2 and G54.4 P0 to P7 (word_range has no trigger code). M700V lathe: the needs_decimal_point claims of the address words say "valid for", which the generator does not take as a need (only the "invalid" ones became the integer rules).
- KSE: the subroutine conflicts with M02, M03 and M17 and the L limit (no check kind names the call).

Also left out: rows in `lane/families.toml`, so the nightly lane does not use these sets yet, as in waves 2 to 10. No posted program was linted with these sets.

**Cost to change.** Edit the spec, run `nc-lint gen` for that control and `UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity`. The wave test `crates/nc-lint/tests/wave12.rs` pins the rule count of each set, and `generated.rs` picks up every spec in the folder.
