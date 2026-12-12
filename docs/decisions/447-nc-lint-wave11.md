## CamCraftLabs#447 - nc-lint rule sets, wave 11

**Decided.** Three controls get a generated rule set, 21 rules in all. Each rule names its verified `ncfacts` claims in `rules/generated/spec/<control>.toml`; the set is in `nc-lint`, the fold-in crate and the web page.

| Control | Rules | Errors | Warnings |
|---|---|---|---|
| `fanuc-16i-18i-tb` | 5 | 2 | 3 |
| `fanuc-20-ta` | 7 | 2 | 5 |
| `fluidnc` | 9 | 1 | 8 |

The issue says to start only after CamCraftLabs#435 is merged, and gives the check: `data/ncfacts/<control>.jsonl` exists on main. All ten files of the issue are on main (`b8b60e3d`), so this wave works on them; #435 and its PR #504 are still open, and the owner may merge or hold. Two of the ten, `fanuc-16i-18i-mb` and `fanuc-21i-mb`, already have their sets from CamCraftLabs#363, so the wave works on the other eight.

Five controls get no set:

- `heidenhain-millplus` (2142 verified claims): the claims describe the MillPlus conversational language - two-line blocks, parameter assignments such as `B4=`, `N1=`, `B5=` and `E` parameters, cycle calls - not word-address program text. nc-lint's tokenizers read RS-274 word blocks and Heidenhain ISO blocks; neither reads this language, so no sample program of it can be written honestly and a rule keyed on its plain G codes would fire on text the linter cannot represent. The motion group is also stated two ways ("G0, G1, G2, G3, G6" for G0 and G1, "group A" for G2 and G3), so no single same-group rule can be built from the claims.
- `heidenhain-tnc128` (947 claims): the Klartext conversational manual. The claims are about Klartext sentences and machine-function M codes; the two `conflicts_with` claims are conditions ("FU in inch programs", "M89 with free programming of contours") that nc-lint cannot read, and there is no `requires_word`, `same_block` or modal-group claim on a word-address code.
- `heidenhain-tnc135` (123 claims): the claims are `takes_word`, `is_a`, `limit` and `unit_of` only - no code conflict, required word, group or block claim. A set here would give no findings and look like a clean bill; skipping is honest, as in waves 3 and 9.
- `heidenhain-tnc415` (809 claims): the DIN/ISO manual gives one checkable claim - tool radius compensation must not be started or cancelled in a block with a circular path move (p.316, p.143). The M114 conflict ("programmed radius compensation with M114 triggers error SEQUENCE CN NOT PERMITTED", p.169) has no engine state for the tilted working plane, and a same-block reading could flag a program the control takes; the rest are mode-pair cancels (M101/M102, M107/M108, M112/M113, M114/M115, M103, M118) with no check. As in the wave 3 skip of FANUC 15-B cutting, a set with one checkable claim is too thin.
- `huazhong-hnc21m` (110 claims): the claims are machine-parameter limits, units and operating notes (`limit`, `unit_of`, `note`) only; nothing names a required word, a conflict, a block rule or a group.

Each set has a test in `crates/nc-lint/tests/generated_wave11.rs`: one good and one bad line per control, both engines giving exactly the expected finding. The generated-set tests read the spec folder, so no control list or rule count inside them changes; the fold-in parity floor stays a floor. Each shared list gets one line per control (`crates/nc-lint/src/builtin.rs`, `crates/camcraft-nclint/src/builtin.rs` of the fold-in crate, and the test list of `scripts/nclint-regen.sh`); the alarm-if count in `crates/nc-lint/tests/generated.rs` rises from 132 to 133 (the G93 claim of FLUIDNC-09). Everything else is a new file.

**Why.** A rule is an `error` only when a claim says the control alarms or refuses, and the check reads everything that it needs: the TB and TA M-code rules ("cannot be combined with other M codes", "must not be combined"), the TB polar-interpolation rule (G12.1 and G13.1 cannot start or end with compensation on), the TA compensation start-up rule (a circular command in the start-up block "raises an alarm") and the FluidNC inverse-time rule (error 22). It is a `warning` when:

- the claim says the block is taken or the mode is improper without saying that the control refuses it: the TB compensation start-up rule also fires when G41 or G42 is given again in an arc (the manual calls that improper, not an alarm), the TB rigid-tapping rule (a group 01 code in the block "cancels the cycle"), the TA threading rule (the cycle "ignores" the compensation), and the TB B-axis registration rule (the claim says the block holds no other codes at all, and the check reads the G codes only);
- no claim says the control refuses two codes of one modal group in a block: the TA group rules (the manual's group table does not say; the codes of the other G code systems are left out with `exclude`, as in wave 3) and the FluidNC group rules (the wiki gives the groups and says no two codes of a group share a line, but no claim says the controller rejects such a line);
- the claim is about the program form rather than the block: the TA unit codes G20 and G21 stand alone "at the start of the program", a form a post may write on one line, as in the other FANUC lathe sets.

Limits of the sets, on purpose:

- The TB set has no same-modal-group rule: the manual (p.64) says the last specified G code of a group in a block is valid.
- The TB and TA compensation start-up rules read the start-up side only (`comp_change`): a re-issue of G41 or G42 in an arc while compensation is on is not found, although the TA manual calls it improper.
- The TB and TA M-code rules pair the group codes with the usual M codes (M03, M04, M05, M06, M08, M09), as the 16i/18i-MB set does; an uncommon M code next to a group code is not found.
- The TB rigid-tapping rule carries G88 in the pairs as well as G84: the cited note names "G84/G88" together.
- The FluidNC inverse-time rule reads the block-local F word: the claim says the F word is missing "on a G1, G2, or G3 line", so an F set in an earlier block does not satisfy it.
- The rules have a `why` but no `impact` and no suggested fix, as in the 16i/18i-MB and 21i-MB sets of CamCraftLabs#363.

**Dropped.**

- TB G68.1/G69.1 alone in their block: the 3D conversion section (p.242) says no other G codes in their blocks, but the rotation section says G68.1 may start during G00 or G01 (p.316) and G69.1 may be placed with other commands (p.316); the two readings conflict, so no check.
- TB G68/G69 balance cut alone in its block (p.438): on a machine with the double-turret mirror option G68 is the mirror image on (p.227), and the claim cannot be told from the program which meaning holds.
- TB G68.1 `requires_word` R (p.239): the rotation section says parameter 5410 supplies the angle when R is omitted (p.316), and the two sections of the manual disagree about the block.
- TB G81 B-axis `requires_word` R (p.411): the claim is qualified B-axis and the generator reads every G81 block; the general claim would over-fire.
- TB G07.1 cylindrical-interpolation conflicts (G00 mode, G81 to G89 cycles, I/J/K against R) and the TB coordinate-rotation conflicts (G17 to G19, G27 to G30, G50, G59): the engines have no state for cylindrical interpolation or coordinate rotation.
- TB G92/G52 against G12.1 polar mode: no state for polar mode.
- TA G04 P decimal point: the claim says P does not allow a decimal point, and nc-lint has no check for a forbidden decimal point, as in wave 3.
- TA G20/G21 switching during a program: no check for the point in the program where the mode changes.
- FluidNC G2 "impossible arc geometry" and the G38.2/G38.4 probe alarms: no check for arc geometry or the probe state before the move.
- FluidNC G1 "errors if no F value has been set" (modal): only the G1 claim says the error; a rule for G1, G2 and G3 would over-claim G2 and G3, and a G1-only rule is too thin.

Also left out: rows in `lane/families.toml`, so the nightly lane does not use these sets yet; the new controls have no CamCraft post family, so there is no posted program to lint by hand. The README carries no control count to update.

**Cost to change.** `sh scripts/nclint-regen.sh` rewrites every set from its spec and the data, rewrites the fold-in JSON copies and runs the tests (CamCraftLabs#363); for one control, `nc-lint gen rules/generated/spec/<control>.toml --out rules/generated/<control>.toml` and `UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity` do the same. A new set needs its spec and one entry each in `crates/nc-lint/src/builtin.rs` and `crates/camcraft-nclint/src/builtin.rs`, and its sample test in `crates/nc-lint/tests/generated_wave11.rs`. An engine state for cylindrical interpolation, coordinate rotation or polar mode would let the dropped TB claims become rules.
