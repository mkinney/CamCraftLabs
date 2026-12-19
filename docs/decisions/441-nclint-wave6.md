---
issue: 441
summary: "nc-lint wave 6: generated rule sets for eight controls from verified ncfacts (Mitsubishi M800 mill and lathe, Miyano FANUC lathe, Okuma OSP-7000L, E100L, E100M, P200L and P200M; 122 rules); MAZATROL and MAZATROL T skipped (conversational unit programs, no checkable claims on NC text); same-group codes are a warning where the last code wins, Okuma rules skip variable and mnemonic blocks"
---

## CamCraftLabs#441 - nc-lint rule sets for ten more controls (wave 6)

**Decided.**

- Generate rule sets for eight of the ten wave 6 controls with the existing generator (`nc-lint gen`, specs in `rules/generated/spec/`). The sets hold 122 rules, and every rule names the `ncfacts` claims it rests on.

  | Control | Rules | Source of the claims |
  |---|---|---|
  | `mitsubishi-m800` | 15 | Mitsubishi M800V/M80V programming manual, machining centre system (IB-1501621) |
  | `mitsubishi-m800-lathe` | 8 | Mitsubishi M800/M80/E80/C80 programming manual, lathe system (IB-1501275) |
  | `miyano-fanuc-lathe` | 18 | Citizen Miyano BND-51SY2 (FANUC 0i-TD) instruction manual; Miyano LX-06/08 (FANUC 21i-TB / 18i-TB) programming chapter |
  | `okuma-osp-7000l` | 11 | NUMAC OSP-7000L lathe training manual; York Technical College CNC 501 (Okuma OSP lathes) |
  | `okuma-osp-e100l` | 19 | Okuma OSP-E100L programming manual 4283-E |
  | `okuma-osp-e100m` | 17 | Okuma OSP-E100M/E10M programming manual 4292-E-R3 |
  | `okuma-osp-p200l` | 17 | Okuma OSP-P200L/P20L programming manual 5238-E-R2 |
  | `okuma-osp-p200m` | 17 | Okuma OSP-P200M/P20M programming manual 5228-E-R9 |

- Two controls are skipped:
  - `mazak-mazatrol` (MAZATROL conversational, machining centre): a MAZATROL program is a table of units and sequences entered at the control, not word-address text. Almost all verified claims are about unit fields (`takes_word`, `word_meaning`, `parameter_controls`). The 3-digit G-format (G300 to G382) that writes units as text has only `takes_word` claims, which nc-lint has no check for. Left over are one `requires_word` claim on an EIA code (G10 needs L) and a handful of unit-field claims, which is too few for a useful set.
  - `mazak-mazatrol-t` (MAZATROL T-2 / T-3 turning primer): the claims are about the conversational unit screens (EDG, THR, LINEAR, TAPER fields and their limits). None is about a code or a word in NC program text, so nothing is checkable.
- The Okuma OSP sets read programs with the default word-address tokenizer. Blocks with variables (`VC1=...`), with multi-letter words (`CALL`, `NLAP1`, `GOTO`, `IF`) or with a `$NAME.MIN%` header are macro blocks to the tokenizer and are skipped, so no rule fires on them. Each Okuma set was linted on a typical OSP program (header, `G50 S`, LAP cycle, compensation, arcs, `CALL`, variables) with no finding.
- Same-group rules are warnings where the claim says the last code of a group wins (Mitsubishi mill and lathe, Miyano), and errors where no claim says the block is taken (Okuma E100M, P200M and the Okuma lathe pairs). Groups that the data contradicts are left out: Mitsubishi mill group 03 (G90 and G91 may share a block, one per axis); Mitsubishi lathe groups 03, 05, 09, 10 (they change with the G-code list), 15 (G68 has two meanings) and the groups of G07.1 (in two groups); Okuma P200M group 20 (G92 with G96, while G97 has a group of its own); the one-shot groups of every set.
- Okuma P200M one M, S and T per block are warnings (the claim says the rightmost code wins); Okuma E100M and the lathe sets give errors (the claim says at most one, or at most eight M).
- `conflicts_with` and `same_block` claims become state or same-block checks, as in waves 2, 4 and 5: a code that conflicts with compensation, a canned cycle or inverse time feed is refused in that state (`forbidden_while`), two codes that conflict must not share a block (`same_group`), "alone in its block" becomes `only_g_code`, and "not with these words" becomes `words_together`.
- Whole-number and range checks are kept only for O, N and M (and on the Miyano also T and P, whose claims give the digit count and forbid a decimal point on P). The M, T and P checks also act on a G65 macro argument of that letter; a fraction there is rare, and CamCraft posts write no G65 calls. This is the same choice as the Mazak set of wave 5.
- The Mitsubishi G93 claim (F on every feed move) becomes a `requires_word` check on G01, G02 and G03 moves while inverse time is on, not a check on the G93 block, as in wave 5.
- No claim is added to `data/ncfacts/`. Every rule rests on claims that are already there with a verified trust level.
- The fold-in crate gets the eight JSON copies and its built-in list one line per control. That list is now only the control ids (a macro adds the file names, as in wave 7), so `rules.rs` stays under 400 lines. The parity test asks for at least 26 sets, the number after wave 8 and this wave.
- The three Okuma lathe sets (OSP-7000L, E100L, P200L) have `continuation = "$"`: a line that starts with `$` adds its words to the block before it, as the manuals say (7000L p.154 and p.211, E100L p.126 and p.190, P200L p.190). So `G96 M03` with `$ S150` on the next line is one block with S. The engine support is the same code as in wave 7 (CamCraftLabs#442), so the two waves merge in either order. The two mill sets (E100M, P200M) do not have the mark: their claims name `$` continuation only for schedule programs (E100M p.230, P200M p.255).
- The shared test of `tests/generated.rs` (each code of a check is named by a claim) also accepts a claim whose subject is the code with a word letter (`G32 K`) and a `conflicts_with` claim that lists the code in its object (`fixed-cycle` conflicts with `G41`). The drift watch covers the whole claim, so such a code is watched too. Codes are compared whole.
- Each set has a test in `crates/nc-lint/tests/wave6.rs`: the committed file is what the generator writes, each rule fires on its faulty program and not on its clean one, there is no drift, the rule counts are pinned, every code that a `claims` rule checks is named by a claim, and a sample program of each control (one good line, one bad line) gives exactly the expected finding.

**Why.**

- The generator, drift test and clean/fault programs are the same proof that CamCraftLabs#125 and waves 2 to 5 use; this wave adds specs only.
- Same-block and code-only checks never fire on a block that the claim allows, so they cannot refuse a good program for a reason the facts do not give.
- A set for a conversational program form that nc-lint cannot read would give no findings and look like a clean bill; skipping it is honest.

**Dropped.**

- Range checks on letters that other codes use too (S, T, H, D, P, Q, R and L on the Mitsubishi and Okuma sets; S on the Mitsubishi lathe, where the tokenizer reads the tap-retract `,S` as S; the Okuma LAP extended addresses): `word_range` checks the first word of that letter in every block and would flag good programs. F and axis ranges depend on the unit system.
- Claims that need a check kind nc-lint does not have: a word forbidden on one code (Miyano G50 with T, Okuma E100L Q in G185 to G188), a code that needs another code (Okuma G33 L with M23, M203 with G00), axis words forbidden in a block (Okuma P200M G97 and G39), word order, a block that holds only an O word, two-block cycle formats (G71 to G73 P and Q), and modal states nc-lint does not follow (G96 constant surface speed, tool centre point, G44, G43.7).
- Okuma P200L G178/G179 R with the bottom level (was `OKUMA-OSP-P200L-09`): the bottom is Z in the face form and X in the side form, and the other word is the hole position (p.166), so a check of R with Z or X refuses the normal R form of both. Mitsubishi mill arc with R and I, J or K (was `MITSUBISHI-M800-11`): an arc also takes `,R` for corner rounding (p.604), and the tokenizer reads `,R` as R. The two ids stay unused.
- Okuma G50 needs S: G50 is also the zero shift, so the rule would fire on `G50 X.. Z..`. Okuma P200L G75/G76 one axis only: the claim holds in one mode only.
- Okuma G10/G11 alone in a block: the data's own note says later examples show `G17 G11`. Mitsubishi G69 alone: G69 also cancels a 2D G68, so a good program could be flagged. Mitsubishi lathe G12.1/G13.1 alone: the claim holds for some G-code lists only. Mitsubishi G92.1 alone: depends on a parameter.
- Miyano and Mitsubishi lathe X with U and Z with W: the claims say the last word wins, and G10 takes both, so a motion check would flag good G10 blocks.
- The README count of controls and the lane family table: the README is shared by every wave, and the new controls have no CamCraft post family.

**Cost to change.** A rule change means editing its spec, running `nc-lint gen rules/generated/spec/<control>.toml --out rules/generated/<control>.toml`, `UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity`, and the count pin in `tests/wave6.rs`. A reader for the MAZATROL 3-digit G-format and a `takes_word` check would let the MAZATROL claims become rules.
