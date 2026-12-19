---
issue: 436
summary: "nc-lint wave 1: generated rule sets for Brother TC-S2D (15 rules), Charmilles ROBOFIL wire EDM (9), Cincinnati A2100Di (10) and Cincinnati CL laser (11), built in; ADTECH HC, Bridgeport DX32, Brother TC-225, Buildbotics, Carvera and Charmilles sinker are skipped (fewer than three rules rest wholly on verified claims); CL laser's same-group rule is a warning"
---

## CamCraftLabs#436 - nc-lint rule sets for ten more controls from ncfacts (wave 1 of 14)

**Decided.** Of the ten controls the issue names, four get a new generated rule set and six are skipped:

| Control | Result | Rules | Source of the claims |
|---|---|---|---|
| `brother-tc-s2d` | new set | 15 | Brother TC-32B/22B/S2C/31B/32BN/S2Cz/S2D/R2B NC programming manual 693205001 |
| `charmilles-wedm` | new set (ROBOFIL wire EDM) | 9 | ROBOFIL 240SL/440SL/240cc/440cc/380/X90 programming manual 205 976 110 and options manual 140 000 392 |
| `cincinnati-a2100di` | new set | 10 | A2100Di programming guide 91204426A001 |
| `cincinnati-cl-laser` | new set | 11 | CL-707, CL-7A and CL-800 laser programming manual EM-423 |
| `adtech-hc` | skipped | - | two usable claims, see Why |
| `bridgeport-dx32` | skipped | - | no claim a check can use |
| `brother-tc225` | skipped | - | conversational control, no G-code claims |
| `buildbotics` | skipped | - | no claim a check can use |
| `carvera` | skipped | - | no claim a check can use exactly |
| `charmilles-sinker` | skipped | - | one usable claim, see Why |

Every new rule is a `claims` or `requires_word` or `in_modal_group` rule of the existing generator (`nc-lint gen`, CamCraftLabs#8): it names the verified ncfacts claims it rests on (`from_facts`), the drift check watches them, and each rule has a clean and a faulty program that the tests run. `crates/nc-lint/tests/generated_wave1.rs` runs those checks for the four sets, checks that every code a check acts on has its own claim, and lints one good and one bad sample program per set. The four sets are built into `nc-lint` (`--control`) and into the fold-in crate `camcraft-nclint` (JSON copies written by `UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity`), and so into the nc-lint web page's control picker. The CI step of `nclint-lane.yml` that loops over `rules/generated/spec/*.toml` checks them for freshness and drift with no change. None of the four controls has a CamCraft post family, so `lane/families.toml` is unchanged.

**Why.**
- A set is made only when at least three rules rest wholly on verified claims and check a program, so that a picked control does not look checked when almost nothing is. The six skipped controls fall short:
  - `adtech-hc` (flame/plasma): G22 needs L (loop count) is usable; "G21 alone on its block" can be checked only in part (other G codes, not other words). The data spans four models (HC4200, HC4500, HC6500, HC8200, the last with ESSI codes).
  - `bridgeport-dx32`: its claims are code meanings, defaults and one permissive same-block claim (M6 may share a block with G0, G90 and T).
  - `brother-tc225`: a menu-driven (job-based) control; its claims are parameter limits and job rules, not G-code words.
  - `buildbotics`: code meanings, words a code takes (not needs) and configuration limits only.
  - `carvera`: the one block claim, G53 "alone or first G code in the block", has no exact check (`only_g_code` would flag the allowed `G53 G0 ...`).
  - `charmilles-sinker`: G30 needs an axis word is usable; "G00 conflicts with active radius offset" names no code that turns the offset on for this control.
- No same-modal-group error for `brother-tc-s2d` (p.73) and `charmilles-wedm` (ROBOFIL p.23): their manuals say that the last code of a group in a block wins. `cincinnati-a2100di`'s is an error: p.31 allows one code per modal group. `cincinnati-cl-laser`'s is a `warning`: the claims put the codes in groups (p.7, p.11) but no claim says two of a group in a block are an error.
- Where a claim needs several words ("G36 requires I, J, K, P", "G81 requires R and Z", the CL laser macros), each word is its own rule, because `requires_word` takes one word of a list.
- Where a claim forbids other G and M codes in a block (Brother G51, M02, M98, M99) or asks for an independent block (ROBOFIL G22/G23), the `only_g_code` check covers the G codes only; the rule is weaker than the claim and flags no good program.
- `requires_word` rules name the word (`words`), so a code with claims of other modes (ROBOFIL G10 P/R/B, M98 L/Q) cites only the claim that the rule rests on.
- `charmilles-wedm` rests on the ROBOFIL manuals; claims of the FI X40 and ROBOFIL 190-510P manuals are kept as extra references only where they say the same.
- `BROTHER-TC-S2D-01` and `CINCINNATI-A2100DI-09` use a new trigger value, `when = "arc"`: as `motion`, and also a block with no X, Y or Z that has the arc code written, or has it modal and has I, J, K, a radius P or a rotary axis. The Brother control cuts a full circle when the endpoint is left out (p.36); the A2100Di needs the endpoint in every circular block (p.37), also when G2 or G3 is only modal (p.36). With the arc code only modal, a block without X, Y or Z is not read as an arc when it has a G code outside a fixed list of codes that only set a mode and take no arc word (plane, units, distance, feed, spindle mode, cutter compensation, tool length, work offset, positioning, exact stop, corner override, diameter/radius programming, pallet coordinates, the scaling, macro and rotation cancels, and the acceleration codes G45/G46 with their velocity profiles, which the A2100Di applies to G1, G2 and G3 moves, pp.79-83). With any other G code the words belong to that code, for example A2100Di `G61.3 I J K P` and `G12 A`. P is not read as a radius while G43 is on: on the A2100Di it is then a compensation vector word. `motion` is unchanged, so the rules of the other sets are too.

**Dropped.**
- Rules whose codes have no claim of their own (the test of CamCraftLabs#125 needs one for each code a check acts on): Brother G03 with R and I/J/K (the claim names G02), G13 needs D (the claim names G12), M30 alone (the claim names M02); A2100Di G93 against the fixed cycles G81-G89; A2100Di G150/G151 while cutter compensation is on (no claim names the codes that turn it on).
- Claims no check kind expresses: a code with any word (A2100Di "no Z in an M6 block", "no F with G92"), "G53 is ignored in G91" (no incremental state), A2100Di G5 to G5.3 "no axis motion in the block", modal word requirements while a mode is active (A2100Di G43 PQR, G93 F in every block: only the block that turns G93 on is checked).
- A2100Di G2/G3 "P radius with I, J or K": the helical form takes I/J/K as the lead together with P, so the check would flag good helical blocks.
- Word ranges whose word other codes use too (Brother D, H, `G54.1 P`; ROBOFIL `G89 P` without a decimal point): `word_range` checks every such word of every block.
- Edits of the README and `docs/nclint-web.md` control lists: the open PR of CamCraftLabs#363 rewrites the same sentences; the counts there are updated when the waves merge.

**Cost to change.** A skipped control gets a set by adding its spec file once its data has the claims (one line each in `crates/nc-lint/src/builtin.rs` and `crates/camcraft-nclint/src/builtin.rs`). A rule is raised from `warning` to `error`, or added, by editing the spec and running `nc-lint gen`; the tests check the result.
