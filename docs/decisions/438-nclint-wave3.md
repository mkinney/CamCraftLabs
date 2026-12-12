## CamCraftLabs#438 - nc-lint rule sets for ten more controls (wave 3)

**Decided.**

- Generate rule sets for eight of the ten wave 3 controls with the existing generator (`nc-lint gen`, specs in `rules/generated/spec/`), unchanged. The sets hold 88 rules, and every rule names the `ncfacts` claims it rests on.

  | Control | Rules | Source of the claims |
  |---|---|---|
  | `fagor-8055t` | 13 | Fagor CNC 8055 T programming manual |
  | `fagor-8065` | 10 | Fagor CNC 8065 programming manual and canned cycles (T model) |
  | `fagor-8070` | 11 | Fagor CNC 8070 programming manual |
  | `fanuc-0id` | 14 | FANUC 0i-D / 0i Mate-D operator's manual B-64304GE/02 |
  | `fanuc-0if-lathe` | 7 | FANUC 0i-F and 0i-F Plus lathe operator's manuals B-64604EN-1/01 and B-64694EN-1/01 |
  | `fanuc-15b-mc` | 15 | GE Fanuc 15/150-B machining centre operator's manual GFZ-62564E/02 |
  | `fanuc-30i-lathe` | 5 | FANUC 30i/31i/32i-A lathe user's manual B-63944EN-1/02 |
  | `fanuc-30i-mc` | 13 | FANUC 30i/31i/32i-A user's manuals B-63944EN/02, B-63944EN-2/02 |

- Two controls are skipped:
  - `fanuc-0md` (221 claims): about two thirds are parameter descriptions and notes. It has no `requires_word`, no `in_modal_group`, no word range and no code-alone claim. Left over are the G40/G41/G42 "standalone" claims, whose meaning is set by a machine parameter (0062#2), and the G43/G44 reset claims, which are parameter bits. Too few checkable claims for a useful set.
  - `fanuc-15b-cutting` (178 claims): mostly signal names and a function list (`is_a`), parameter limits and one `takes_word` (G43 with H). One checkable claim is too few for a useful set.
- The FANUC lathe sets use only the modal groups whose codes are the same in the three G code systems (A, B, C). The lathe groups hold codes with other meanings in another system (G20 and G21 are group 01 cycles in system C, G70 and G71 are finishing cycles in A and B and units in C, G90, G92 and G94 are cycles in A). Those codes are left out with `exclude`, and the unit group (G20, G21) is its own rule so that its `exclude` does not touch group 01.
- The FANUC 0i-D set covers a lathe and a machining centre in one manual. The mill-only groups that the lathe side does not reuse (group 05, 09, 10, 01 with G90, G92 and G94) are left out or restricted, so no good lathe program is flagged.
- The same-group rules are warnings: the manuals say that the last code of a group wins when two share a block (and in the 0i-D manual that same-group codes in a block are prohibited), so a control that does not refuse the block must not be called wrong in an error. The "must be alone" rules are errors, as in waves 2, 4 and 5, except the unit codes G20 and G21 (a warning: the claim is "alone at the start of the program", a program form that a post may write on one line without the control rejecting it).
- The `requires_word` rules use a claim only where the code needs the word in every block that has the code (G65, G66, G54.2, M96, G05.1, G08, M29 with S, G36 with X, G37 with Z; the Fagor G04 K, G33 L, G34 K and L, G36 to G39 R, G51 E, G159 N). Cycles whose first block has no P and Q (G71 to G73 on the lathe: block 1 holds only the depths) are not checked.
- The Fagor 8065 and 8070 have almost no `requires_word` claim with a single letter as object (the 8065 has two with a list of letters, G09 and G31), but they have `conflicts_with` claims between G codes. These become `same_group` checks built from pairs of codes that a claim says conflict, not from a whole list (G10 conflicts with G11 to G13, but G11 and G12 may be written together, so only pairs with a claim are groups).
- The reference return and skip rules of FANUC (G27 to G30, G31, G53) become `forbidden_while` checks on cutter compensation or a canned cycle. The 0i-D rule for a canned cycle names only G27 and G30: the claim reads "G27 through G30" and no other claim names G28 and G29, and the test of this wave pins that each code of a check is named by a claim.
- No claim is added to `data/ncfacts/`. Every rule rests on claims that are already there with a verified trust level.
- The fold-in crate gets the eight JSON copies and its built-in list one line per control. As in waves 2, 4 and 5, the built-in array of the fold-in crate becomes a slice and the parity test asks for at least 11 sets, so the waves add their own lines without a count to change.
- Each set has a test in `crates/nc-lint/tests/wave3.rs`: the committed file is what the generator writes, each rule fires on its faulty program and not on its clean one, there is no drift, the rule counts are pinned, every code that a `claims` rule checks is named by a claim, and a sample program of each control (one good line, one bad line) gives exactly the expected finding.

**Why.**

- The generator, drift test and clean/fault programs are the same proof that CamCraftLabs#125 and the other waves use; this wave adds specs only.
- Same-block and G-code-only checks never fire on a block that the claim allows, so they cannot refuse a good program for a reason the facts do not give.
- A set with one or no checkable claim would give no findings and look like a clean bill; skipping it is honest.

**Dropped.**

- `needs_decimal_point` rules for the FANUC lathe: the claims say a decimal point is forbidden on one address of one cycle (G74 P and Q, G76 Q, G32 Q), which nc-lint has no check for (`decimal_point` checks that a whole value has a point).
- Range checks on a word that other codes use too (G10 P, G30 P, G54.1 P, M98 P and L): `word_range` checks every word of that letter in every block.
- FANUC G93 needs F: as in waves 4 and 5, F goes on each inverse-time move, not on the G93 block, and the claim does not name the move codes, so no check can be tied to it.
- G68 and G69 on the 15-B and 30i-mc (rotation with R, 3D with I, J, K and R in one claim): the same code has two forms with different words, so a single check would flag a good block.
- The lathe G70 to G73 cycles with P and Q, G74 to G76 with tool nose compensation, G92 with tool nose compensation: they depend on the G code system (A, B or C) of the machine and nc-lint does not know the system.
- Fagor claims where the word meaning is not stated in the data (G20, G21, G22 with K and S; G60 to G63 with many words): a rule would need a reading of the manual that the claim does not give.
- Cutter compensation start-up and cancel in an arc mode for the 30i lathe: the claims are about G02 and G03 as the subject, and the test of this wave pins that the checked codes (G40, G41, G42) are named by a claim.

**Cost to change.** A rule change means editing its spec, running `nc-lint gen rules/generated/spec/<control>.toml --out rules/generated/<control>.toml`, `UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity`, and the count pin in `tests/wave3.rs`.
