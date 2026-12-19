---
issue: 437
summary: "nc-lint wave 2: generated rule sets for ten controls from verified ncfacts (Cincinnati Hawk, CNC46208 lathe, four EMCO WinNC Fanuc, four Fagor; 100 rules, none skipped); conflicts become same-block checks, \"alone in block\" becomes no other G code, the CNC46208 \"last wins\" rules are warnings, Fagor refuses `G90 G54` in one block"
---

## CamCraftLabs#437 - nc-lint rule sets for ten more controls (wave 2)

**Decided.**

- Generate rule sets for all ten wave 2 controls with the existing generator (`nc-lint gen`, specs in `rules/generated/spec/`), itself unchanged. None is skipped: each has enough verified claims for a set. The sets hold 100 rules, and every rule names the `ncfacts` claims it rests on.

  | Control | Rules | Source of the claims |
  |---|---|---|
  | `cincinnati-hawk-fanuc` | 4 | Cincinnati Hawk supplement 91203597B001 |
  | `cnc46208-lathe` | 10 | CNC46208 lathe programming manual |
  | `emco-winnc-fanuc0-mc` | 10 | EMCO WinNC Fanuc 0-MC, EN 1801 |
  | `emco-winnc-fanuc0-tc` | 9 | EMCO WinNC Fanuc 0-TC, EN 1802 |
  | `emco-winnc-fanuc21-mb` | 9 | EMCO WinNC Fanuc 21 MB, EN 1901 |
  | `emco-winnc-fanuc21-tb` | 9 | EMCO WinNC Fanuc 21 TB, EN 1902 |
  | `fagor-8035t` | 12 | Fagor 8035 T programming manual |
  | `fagor-8037m` | 12 | Fagor 8037 M programming manual |
  | `fagor-8037t` | 12 | Fagor 8037 T programming manual |
  | `fagor-8055m` | 13 | Fagor 8055 M programming manual, ref. 1310 |

- No claim is added to `data/ncfacts/`. Every rule rests on claims that are already there with a verified trust level.
- `conflicts_with` claims between two codes become `same_group` checks: the two codes must not share a block. That is the narrow, same-block part of the claim. A conflict with a state that the tool does not track (for example G12.1 with a later G00) is not checked.
- A "must be alone in its block" claim becomes `only_g_code`: no other G code in the block. Other words in the block are not checked.
- The Fagor sets refuse G54 to G59 (and G159, G74 and others) with another G code in the block, because the verified claims say these codes are programmed alone. A post that writes `G90 G54` on one line gets an error on these controls.
- The CNC46208 lathe rules on two codes of one group, two M codes and two T codes in a block are warnings. The claims say the last one wins, not that the control alarms, so the program runs but drops the earlier code without a message.
- The two EMCO mill sets refuse a *change* of plane while cutter compensation is on. The claims forbid the change, so repeating the code of the active plane (G17 at power-on, by the `power_on_default` claims) is accepted. The check has a new option for this, `plane_change = true` on `forbidden_while`, in both engines; it is off by default, so the rules of the earlier sets do not change. The rule also names the `is_a` (plane selection) claim of G17, G18 and G19, so the drift watch covers each code it fires on.
- The advice for G41 with G42 in one block names the two sides (left and right of the contour, seen in the feed direction). It does not say which side climbs: that depends on the hand of the cutter and the spindle direction, which the rule does not read.
- Codes whose modal group depends on the G code system (claims with a `system-*` qualifier, and the EMCO lathe group 01 codes G20, G21 and G24) are left out of the `same_group` rules.
- The fold-in crate gets the ten JSON copies and its built-in list one line per control. The built-in list of the fold-in crate is in its own file (`crates/camcraft-nclint/src/builtin.rs`, so `rules.rs` stays under 400 lines) and the parity test asks for a floor, not a count, so a later wave adds its own lines without a count to change.
- Each set has a test in `crates/nc-lint/tests/wave2.rs`: the committed file is what the generator writes, each rule fires on its faulty program and not on its clean one, there is no drift, the rule counts are pinned, every code that a `claims` rule checks is named by a claim, and a sample program of each control (one good line, one bad line) gives exactly the expected finding.

**Why.**

- The generator, drift test and clean/fault programs are the same proof that CamCraftLabs#125 uses; this wave adds data, specs and one check option.
- Same-block and G-code-only checks never fire on a block that the claim allows, so they cannot refuse a good program for a reason the facts do not give.
- A warning is the true level where the control itself goes on.

**Dropped.**

- Range checks on a word that other codes use too (Fagor `G159 N` 1 to 20, `G20 K` 1 to 4, `G41 N`, `G51 A`; EMCO `G04 P` without a decimal point; CNC46208 `M88 P` 0 to 23, the F ranges of G98 and G99): `word_range` checks every word of that letter in every block and would flag good programs.
- Rules from claims with a qualifier that the program cannot show (Fagor `G04[dwell]` needs K, but `G04` alone is the block-preparation stop; `G92[spindle-limit]` needs S; `G72[general]` needs S).
- EMCO lathe G72 needs P and Q: the two-block form has no P in its first block.
- EMCO G85 with Q, EMCO 0-TC plane change during compensation (the claim names no code), the Fagor N limits (N is both a block number and a repeat count) and the Cincinnati C-axis and polar-mode conflicts: no check kind expresses them today.
- The README count of controls and the lane family table: the README is shared by every wave, and the new controls have no CamCraft post family.

**Cost to change.** A rule change means editing its spec, running `nc-lint gen rules/generated/spec/<control>.toml --out rules/generated/<control>.toml`, `UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity`, and the count pin in `tests/wave2.rs`. A control that gets a post family needs a row in `lane/families.toml`.
