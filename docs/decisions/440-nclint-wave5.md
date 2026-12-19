---
issue: 440
summary: "nc-lint wave 5: generated rule sets for seven controls from verified ncfacts (Heidenhain TNC7 ISO, Hurco WinMax ISNC, KND 10M and K0T, MASSO G3, Mazak EIA/ISO mill and lathe; 76 rules); Hypertherm EDGE Connect and Phoenix and Makino EDAF skipped (process parameter tables; EDM macro calls); Hurco and KND 10M same-group codes are a warning, Mazak refuses `G40` with another G code and a decimal point on S, T, M, N and D"
---

## CamCraftLabs#440 - nc-lint rule sets for ten more controls (wave 5)

**Decided.**

- Generate rule sets for seven of the ten wave 5 controls with the existing generator (`nc-lint gen`, specs in `rules/generated/spec/`; its only change is the `cycles` and `motions` keys below). The sets hold 76 rules, and every rule names the `ncfacts` claims it rests on.

  | Control | Rules | Source of the claims |
  |---|---|---|
  | `heidenhain-tnc7` | 3 | TNC7 user's manual, programming and testing (ID 1358773-24), ISO programming chapter |
  | `hurco-winmax` | 14 | Hurco WinMax Mill v9.1 & v10.1 programming manual v469 |
  | `knd-10m` | 12 | KND-10M user manual C06B-T00N-0004 |
  | `knd-k0t` | 9 | KND-K0T user manual B11B-T00N-0003 |
  | `masso-g3` | 10 | MASSO documentation (masso.com.au) |
  | `mazak-eia-iso` | 17 | Mazak MAZATROL MATRIX machining centre EIA/ISO programming manual H740PB0041E |
  | `mazak-eia-iso-lathe` | 11 | Mazak MAZATROL turning EIA/ISO programming manual C734PBT018E |

- Three controls are skipped:
  - `hypertherm-edge-connect` and `hypertherm-phoenix` (plasma and waterjet cutting controls): nearly all of their verified claims are process parameter ranges (the G59 V5xx and V6xx table values, the T timers of M codes) whose word nc-lint cannot tie to its code, because `word_range` checks every word of a letter in every block. The EDGE Connect claims also name their codes as `EIA G01` and `EIA G96`, not as codes. Only two or three plain word ranges (O, W and the kerf D) could be checked, which is too few for a useful set.
  - `makino-edaf` (sinker EDM, fine hole machining): its programs are mostly calls of maker macros (`G137 O8021` with mode words M1 to M7), and the claims about required words are claims about those calls, not about a code. Left over are a modal-group rule and two words of two rarely used codes, which is too few for a useful set, and a sinker EDM program is not what a CamCraft post writes.
- The TNC7 manual is mainly about conversational (Klartext) programs, which nc-lint cannot read. Its ISO chapter has three checkable claims: the program frame (`%` header and `N99999999` end block), R on chamfer G24 and rounding G25, and L on label G98. The set reads programs with the `heidenhain_iso` tokenizer, as the TNC 640 and iTNC 530 sets do. It is small, but the frame check alone catches a file that the control does not take as an ISO program.
- The Hurco set is for NC programs in the industry-standard (ISNC) mode. Claims that hold only in the basic NC (BNC) mode are not used, and G74 and G75 are left out of the modal groups (the data puts them in group 01 for BNC and G74 in group 09 for ISNC).
- No claim is added to `data/ncfacts/`. Every rule rests on claims that are already there with a verified trust level.
- The same-group rules of the Hurco WinMax and the KND 10M are warnings: their claims say the last code of a group wins when two share a block, so the control does not refuse the block. The KND K0T claim allows codes of different groups in one block only, so its rule is an error, as are the MASSO and Mazak rules (no claim says the block is taken).
- The Mazak mill leaves group 03 (G90, G91) out of the same-group rule: the claim says both may be in one block, one per axis. The Mazak lathe uses only the groups whose codes are the same in its G-code systems A, B and C, and leaves the threading codes G32 and G33 out of group 01.
- The Mazak mill refuses G40 with another G code in its block (`G40 G01 X2.`): the claim says G40 is written alone without other G codes. A post that cancels compensation on the departure move gets an error on this control. G05 and G07.1 are refused with other G codes for the same reason.
- Mazak S, T, M, N and D words (mill) and N, S and M words (lathe) must be whole numbers: the claims say a decimal point is not valid on these addresses and its fraction is dropped. `S1200.` and `T12.5` are errors.
- `conflicts_with` claims become state or same-block checks, as in waves 2 and 4: a code that conflicts with compensation, a canned cycle, inverse time feed or an arc mode is refused in that state (`forbidden_while`), and two codes that conflict must not share a block (`same_group`). A "must be in a block of its own" claim becomes `only_g_code`.
- Every code that such a check acts on has a claim of its own in the spec, as `tests/generated.rs` asks for each set. Two codes have none in the data and are left out, although the text of a conflict claim covers them: G32 in inverse time feed on the Mazak mill (`MAZAK-EIA-ISO-05`) and G81 under nose radius compensation on the Mazak lathe (`MAZAK-EIA-ISO-LATHE-06`).
- The Mazak lathe claim ignores a hole cycle that shares its block with any code of group 01, so `MAZAK-EIA-ISO-LATHE-07` names every hole cycle (the synchronous tapping cycles G84.2 and G88.2 too) with every code that the claims put in group 01: G00 to G03, G01.1, G34, and the threading codes G32 (system A) and G33 (systems B and C). The same two tapping cycles are refused under nose radius compensation (`MAZAK-EIA-ISO-LATHE-06`): they are hole cycles inside the claim's range G81 to G89.
- MASSO compensation works in G17 only, so both orders are refused, one rule each, as in the UCCNC set of wave 8: G18 or G19 while compensation is on or in its block (`MASSO-G3-07`), and G41 or G42 while an earlier G18 or G19 is active (`MASSO-G3-10`, state `not_xy_plane`).
- The KND 10M G87 and G99 conflict holds across blocks, because G99 stays active until G98. `KND-10M-08` uses a new check kind, `cycle_return_r`, in both engines: it finds G87 under an earlier G99, and G99 while G87 is active. The EMCO mill sets of wave 2 make the same claim a same-block check only; they are not changed here.
- The KND 10M and Mazak lathe claims forbid a *change* of plane while compensation is on, so the code of the plane that is already active is allowed (`plane_change`, as for the EMCO mills). The Mazak lathe starts in G18 (its own claim), not in the G17 of a mill, so its rule names that plane (`start_plane`, a new optional key in both engines).
- "A canned cycle is active" follows every drilling cycle that the claims of these controls give. G88, G84.2 and G84.3 join the cycles that both engines know on every control. The Mazak mill chamfering and boring cycles (G71.1, G72.1, G75, G78, G79) and the Mazak lathe side tapping cycle (G88.2) are other functions on other controls (G88.2 is a pocket cycle on the Allen-Bradley 9/Series), so their specs name them in `cycles`, a new optional set-level key in both engines. The turning cycles of the lathe (G70 to G72, G75, G77 to G79, G90, G92, G94) are not added: several change their meaning between the G-code systems A, B and C, and the claims give only their modal group, not that they stay active after their block.
- The KND K0T threading code G32 is a modal motion code (its claims put it in group 01 and say it is modal), so its spec names it in `motions`, a second optional set-level key in both engines: G32 then starts, replaces and ends a motion mode as G00 to G03 do, and `KND-K0T-06` and `-07` hold on it. It is not a motion code on every control (on the Fagor 8035 T it shares a group with G94 and G95), so it does not join G00 to G03 for all sets. The path of such a move is not followed.
- A rule file is refused when a rule looks for a code in the active motion mode (`when = "motion"`, `cycle_return_r`) that the modal state does not follow. Such a rule could never fire, and the set would look like a clean bill.
- The MASSO G93 claim (F on every G01, G02 and G03 block) becomes a `requires_word` check on feed moves while inverse time is on, not a check on the G93 block, so a G93 block without F is not flagged.
- The fold-in crate gets the seven JSON copies and its built-in list one line per control. As in waves 2 and 4, the built-in array of the fold-in crate becomes a slice and the parity test asks for a least number of sets, so the waves add their own lines without a count to change.
- Each set has a test in `crates/nc-lint/tests/wave5.rs`: the committed file is what the generator writes, each rule fires on its faulty program and not on its clean one, there is no drift, the rule counts are pinned, every code that a `claims` rule checks is named by a claim, and a sample program of each control (one good line, one bad line; the TNC7 sample has the program frame around them) gives exactly the expected finding.

**Why.**

- The generator, drift test and clean/fault programs are the same proof that CamCraftLabs#125 and waves 2 and 4 use; this wave adds specs only.
- Same-block and G-code-only checks never fire on a block that the claim allows, so they cannot refuse a good program for a reason the facts do not give.
- A set for a program form that nc-lint cannot read, or with one or two checks, would give few findings and look like a clean bill; skipping it is honest.

**Dropped.**

- Range checks on a word that other codes use too (KND 10M H, which G65 uses for macro arguments; KND K0T and MASSO P; Hurco G10 P and G54.1 P; Mazak lathe T, whose tool and offset digit form is not clear; MASSO S and G68 R): `word_range` checks every word of that letter in every block and would flag good programs.
- Claims that need a check kind nc-lint does not have: a word that must not have a decimal point on one code only (KND 10M and Mazak G04 P), a word forbidden on an arc in one plane (Hurco G17 with K), words that must not be in a block (Mazak G17/G18/G19 without axis words), word order in a block (Hurco and KND G65), M03 to M04 without M05, nesting depths, memory and parameter limits.
- Hurco and Mazak G93 needs F: as in wave 4, F goes on each inverse-time move, not on the G93 block, so a block check would flag good programs.
- Hurco G68.2 and G68.3 with M128: M128 is a modal state that nc-lint does not follow, so only a same-block check would be possible.
- KND 10M and K0T F ranges: the claims give mm/min only, and an inch program has other limits.
- The README count of controls and the lane family table: the README is shared by every wave, and the new controls have no CamCraft post family.

**Cost to change.** A rule change means editing its spec, running `nc-lint gen rules/generated/spec/<control>.toml --out rules/generated/<control>.toml`, `UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity`, and the count pin in `tests/wave5.rs`. A Klartext tokenizer would let the conversational TNC7 claims become rules.
