---
issue: 449
summary: "nc-lint wave 13: generated rule sets for eight controls from verified ncfacts (NUM 1060M 12 rules, NUM 1060T 3, Okuma OSP-U100M 21, OSP5020L 12, OSAI 10 6, ROMI FANUC 0i-TD lathe 9, SINUMERIK 801 2, 802D mill 20; 85 rules); num-760t and renishaw-okuma are skipped (no facts: their only sources were dropped for the clean room in CamCraftLabs#435); a rule is a warning where the claim is inferred or states no reaction"
---

## CamCraftLabs#449 - nc-lint rule sets, wave 13

**Decided.** Eight controls get a generated rule set, 85 rules in all. Each rule names its verified `ncfacts` claims in `rules/generated/spec/<control>.toml`; the set is in `nc-lint` and the fold-in crate.

| Control | Rules | Errors | Warnings |
|---|---|---|---|
| `num-1060m` | 12 | 3 | 9 |
| `num-1060t` | 3 | 0 | 3 |
| `okuma-osp-u100m` | 21 | 4 | 17 |
| `okuma-osp5020l` | 12 | 2 | 10 |
| `osai-10` | 6 | 4 | 2 |
| `romi-fanuc-0itd-lathe` | 9 | 0 | 9 |
| `sinumerik-801` | 2 | 1 | 1 |
| `sinumerik-802d-mill` | 20 | 10 | 10 |

Two controls of the issue get no set, because `data/ncfacts/` has no facts for them on purpose (CamCraftLabs#435, `docs/decisions/435-ncfacts-coverage.md`):

- `num-760t`: its only source is the NUM 720T/750T/760T probing-cycle manual, which was dropped whole for the clean room (`docs/decisions/435-ncfacts-batch-11.md`).
- `renishaw-okuma`: its only source is a probe vendor's tool-setting software manual, also dropped whole (`docs/decisions/2-ncfacts-batch-6.md`).

A rule needs a verified claim, so neither can have one. `crates/nc-lint/tests/wave13.rs` checks that neither has a facts file or a set; when a facts file arrives, that test fails and asks for the set.

**Why.** The severity policy is the one of wave 10 (`446-nclint-wave10.md`). A rule is an `error` only when a claim documents a refusal or an alarm, is a `requires_word` claim, is an alone-in-block claim, or is an explicit group rule of the manual. Otherwise it is a `warning`: a need that is inferred from a `takes_word` claim or a note, a conflict with a silent result, or a range with no reaction named.

- **NUM 1060M** (programming manual vol. 1, fr-938819/5).
  - Errors:
    - 01: G51 alone with its axis arguments (p.356, `only_g_code`).
    - 02: G85 needs Z (p.196).
    - 03: G52, G49, M00, M01 and M02 only in the G40 state, "otherwise an error" (p.157).
  - Warnings:
    - 04: G18 while G41 is active (p.58).
    - 05: G92 under radius compensation (p.306).
    - 06: G78 with M00/M01/M02 (p.548).
    - 07: the G40 block must be a line (p.161).
    - 08: G92 R with axis moves (p.142).
    - 09 and 10: the N (0 to 32767) and D (0 to 255) ranges. D0 is the cancel (p.152), so the range is the one of the word meaning on p.544.
    - 11 and 12: the G and M codes that cancel one another.
- **NUM 1060T** (operator manual, summary tables, fr-938822/2). Its 355 claims are word lists, modal flags and cancels, with no `requires_word`, conflict, same-block or alarm claim, so all three rules are warnings:
  - 01 and 02: the G and M pairs that cancel one another.
  - 03: G04 without F, from `takes_word`.
  - The set stays thin rather than padded.
- **Okuma OSP-U100M** (programming manual 4186-E-R1). Uses `continuation = "$"`.
  - Errors:
    - 01: G15/G16 need H (p.60).
    - 02: G30 needs P (p.38).
    - 03: G10/G11 take no other G code (p.94).
    - 04: G62 alone (p.59).
  - Warnings:
    - 05: the G group table (pp.259-261). No claim names an alarm.
    - 06: G90 with G91.
    - 07 to 09: R or Q with centre words. Q wins and the other words are ignored.
    - 10 to 12: codes during compensation, a fixed cycle or arc mode.
    - 13 to 15: one M, S and T per block (p.160).
    - 16 to 20: the G, M, S, T and O ranges.
    - 21: a main program ends with M02 or M30 (p.15).
- **Okuma OSP5020L** (One-Touch IGF operation manual 3441-E-R2, the only source). Uses `continuation = "$"`.
  - Errors:
    - 01: G96 and G97 need S (p.430).
    - 02: a G code outside 0 to 199 raises an alarm (p.422).
  - Warnings:
    - 03 to 06: the S, P, T and J ranges.
    - 07 to 12: the words that the G71/G72, G85/G86/G88 and G181 cycles need. The need is stated only in the `takes_word` notes.
- **OSAI 10** (programming manual 45004457K).
  - Errors:
    - 02 to 04: claims that a code "cannot be programmed" while compensation or a cycle is on (pp.69, 182, 236). 02 and 04 use `plane_change`, so stating the active plane again is no fault.
    - 05: every G01 to G03 block in G93 needs F (p.95).
  - Warnings:
    - 01: the modal group table (pp.29-30), which names no alarm.
    - 06: the N range (p.21).
- **ROMI G/GL/GLM, FANUC 0i-TD** (T51169B). The data has no `requires_word`, decimal-point or group claim, and no alarm claim, so all nine rules are warnings:
  - 01: G74 with X and U.
  - 02 and 03: G70 needs P and Q.
  - 04 and 05: G78, G84 and G85 need F and Z.
  - 06: G78 under G96.
  - 07: the modal sets from the cancels claims.
  - 08 and 09: the N and O ranges.
- **SINUMERIK 801** (diagnostics manual, 33 claims, the only source).
  - Error, 01: G25/G26 in a block of their own (p.38).
  - Warning, 02: G40 to G42 only in G0 or G1 (pp.27-28).
  - Two rules is a thin set on purpose. Wave 10 kept a one-rule set too.
- **SINUMERIK 802D mill**.
  - Errors:
    - 01 and 03 to 05: G4, G74/G75, G110 to G112 and G25/G26 in a block of their own.
    - 02 and 07 to 10: the word needs of G4, G33, G331 and G332. Each word list is its own rule, because `any_of` is met by one word of its list.
    - 06: "at most one G function per G group per block" (p.202), with the groups of pp.202-206. Only the G members are kept.
  - Warnings:
    - 11: G40 to G42 only in G0 or G1.
    - 12 to 19: the M count and the M, T, D, F, N, P and L ranges.
    - 20: the program end. A subroutine may end with RET, which no check reads.

**Limits.**

- The block-of-its-own rules (`only_g_code`) find only another G code. An axis word, an M code or a keyword in the same block is not flagged.
- The state rules read one block at a time. A block with a variable or an assignment is not followed (NUM L and E variables, Okuma V variables, Sinumerik `CHF=`), so the state can be wrong after such a block. This is why the state rules without a documented alarm are warnings.
- NUM two-letter words (ER, EH, ES, ED, EB) are read as a letter with no number. A block that has one is not checked. That can miss a fault, but it never flags a good block.
- For the Okuma OSP-U100M and OSP5020L ranges, only the first G code of a block is range-checked.
- The OSP-U100M group rule takes only G codes. The manual's M groups share numbers with the G groups.
- The Romi G71 to G73 required words are split over two blocks, so these cycles have no one-block rule.
- The OSAI 10 rule 03 lists the cycle codes that have claims (G81 to G86, G89). G87 and G88 have none in this data.

**Dropped.** Checks whose claims disagree, depend on a machine parameter or option, are not NC text, or that no check kind can read:

- **NUM 1060M:**
  - G51 "at least one axis argument": NUM writes `G51 X-`, which the word checks cannot read.
  - G75 needs N: the leading block number meets the check.
  - G83 P or ES: ES is a two-letter word.
  - G06 with F, S or T.
  - G94/G95 need F: only on a switch, and the F can come later.
  - G93 in arcs: no claim names G02 or G03.
  - G91/G92 in PGP mode: there is no PGP state.
  - The "generally explicit" decimal claim.
  - The block length, `%` program numbers, L/E variables, `$` messages, the G46 pocket sizes and the machine-dependent digit counts.
- **NUM 1060T:** the `takes_word` lists (the word can come in another block), the L variable digit limit, and the G92 S/R cancels.
- **Okuma OSP-U100M:**
  - The mnemonic commands (CALL, MODIN, GOTO, IF, COPY, the area-machining and VSET forms) and the variables.
  - M201 to M210 alone: the subject is a range string.
  - The G44, G11, G15/G16/G92 conflicts, the cycle plane change, F1-digit with G95, G87 with M54, G56 and G41 look-ahead: no state or no check kind for them.
  - The A/B/C, D/H, G15 count and F ranges: they depend on options or parameters.
  - The N range: p.23 gives five digits, p.253 gives four.
  - Q, the axis words and the 158-character block length.
- **Okuma OSP5020L:**
  - G185 to G188 in G94, G91 during conversion, and QA only in G00/G01: no state, and QA is two letters.
  - The LAP and fixed-cycle ranges.
  - R with X and Z in G181 to G189, and G80 closing LAP: no check kind.
  - The B-turret and ATC limits: machine configuration.
  - The bar-puller and IGF set-up values: not NC text.
  - The I, K and L ranges: no reaction and no real fault.
- **OSAI 10:**
  - The three-letter commands (IPB, SSL, DPA/PAD/PAE/UAO/UTO, MIR/ROT/SCF), the variables (E, L, SC, SN, `@`, `!`), and the label and block formats.
  - The lower-case h, u, v and w addresses.
  - G27/G28 with M, S and T: G27 is the power-up default, so the rule would flag ordinary programs.
  - G61 with TCP, no axis motion in a cycle definition block (the depth is Z), and the expedite M codes.
  - The T sub-field, the G91 rotary, VEF and MDA ranges.
- **ROMI 0i-TD:**
  - G40 to G42 inside a G71 profile: it needs the P to Q range.
  - Corner R in a thread block.
  - M85, M19 and M29 before another code: no check kind.
  - The re-reference, RPM and direct-input limits: operator or physical limits.
  - The P5101/P5114/P5115/P6800 claims: they depend on parameters.
- **SINUMERIK 802D mill:**
  - The S claims of G25/G26 (the working-area form takes axis words) and of G33/G63/G331 (S is modal).
  - M3/M4 with G33/G63, and G331 against M3/M4: no code-against-code check.
  - The multi-letter addresses, assignments and keywords: CHF/CHR/RND/RNDM, ANG, FXS, LIMS, the R/H parameters, the cycle parameters, GOTOF/GOTOB/IF/RET/MSG, the frame keywords, TRACYL, TANG, STOPRE, MCALL and the L call.
  - The axis, centre and S ranges with a minimum of 0.001: they would refuse a zero value.
  - The reserved characters, the name lengths, nesting, the five-block comp limit, the M timing and the EXTCALL bans.
- **SINUMERIK 801:**
  - "One syntactic G function per block (groups 1-4)": the data names no group members.
  - The CHF/RND alarm 16500: multi-letter assignments.
  - G331/G332 need S: only in a note, and S is modal.
  - LCYC95, labels and nesting.
  - MD34030: a machine datum.

Also left out: rows in `lane/families.toml`, as in waves 2 to 10, so the nightly lane does not use these sets yet. No posted program was linted with them.

**Cost to change.** Edit the spec, run `nc-lint gen` for that control, then `UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity`. A new set needs its spec and one entry each in `crates/nc-lint/src/builtin.rs` and `crates/camcraft-nclint/src/builtin.rs`. The wave test `crates/nc-lint/tests/wave13.rs` pins the rule count of each set.
