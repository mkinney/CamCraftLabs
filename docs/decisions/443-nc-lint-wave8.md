---
issue: 443
summary: "nc-lint wave 8: generated rule sets for Sinumerik 808D mill (12 rules), 808D turn (13), 828D mill (6) and ONE (19), Sodick wire EDM (6), UCCNC (9) and WinPC-NC (6); Sinumerik 840C and Weihong NcStudio plasma are skipped (no claim that a check of one program can use); a rule is a warning where the claim is inferred or the check reads less than the control does"
---

## CamCraftLabs#443 - nc-lint rule sets, wave 8

**Decided.** Seven controls get a generated rule set, 72 rules in all. Each rule names its verified `ncfacts` claims in `rules/generated/spec/<control>.toml`; the set is in `nc-lint`, the fold-in crate and the web page.

| Control | Rules | Errors | Warnings |
|---|---|---|---|
| `sinumerik-808d-mill` | 12 | 10 | 2 |
| `sinumerik-808d-turn` | 13 | 11 | 2 |
| `sinumerik-828d-mill` | 6 | 3 | 3 |
| `sinumerik-one` | 19 | 15 | 4 |
| `sodick-edm` | 6 | 3 | 3 |
| `uccnc` | 10 | 7 | 3 |
| `winpcnc` | 6 | 4 | 2 |

Two controls of the issue's list get no set:

- `sinumerik-840c`: the claims come from a guide to its measuring and machining cycles only. No claim says that a code needs a word, its own block or a group, or that two codes conflict. The inputs of a cycle are R parameters that an earlier block may set, so "R is missing" would flag good programs.
- `weihong-ncstudio-plasma`: the claims are mostly machine parameters and operation. None names a required word, a conflict, a block rule or a group, and every limit is the range of a parameter, not of a program word.

The issue's title says ten controls; its list has these nine.

**Why.** A rule is an `error` only when a claim says so and the check reads everything that it needs. It is a `warning` when:

- the claim says that a code takes a word, not that it needs it (Sodick G41/G42, G04/G104; UCCNC G33 and G4; WinPC-NC G98). One exception: the dwell rule SINUMERIK-ONE-02 is an error and says "Inferred", as the 840D rule does;
- the check can miss a valid form. nc-lint skips a block that holds an assignment such as `CHF=`, so a G1 or a D in it is not seen (compensation in an arc, D of SINUMERIK-ONE-08), and it does not read `RET` (program end);
- no claim says that two codes of a group in one block are an error (828D, UCCNC).

Limits of the sets, on purpose:

- The Siemens sets check the native language, not the ISO dialect after G291.
- The 828D claims come from a manual of one machine builder (ROMI D line). Limits of that machine, such as its tool count, are not rules. G9 and G53 are left out of its groups, because the other Siemens controls keep them in groups of their own.
- An "own block" rule checks other G codes only, not M codes or axis words.
- SINUMERIK-ONE-09 checks G18 and G19 only: a repeated G17 is no plane change.
- T0 on the 808D lathe is not flagged: its claim gives 1 to 32000, but the mill's claim names T0 as "no tool".
- UCCNC compensation outside the XY plane is two rules, one per order: UCCNC-06 finds a G18 or G19 while G41/G42 is on (or in its block), UCCNC-10 finds a G41 or G42 while an earlier G18 or G19 is active. UCCNC-10 needs a new `state` value of `forbidden_while`, `not_xy_plane`, in both engines. The plane at program start is read as G17.
- UCCNC G80 is left out of the motion group, because it gives back the earlier motion mode.
- UCCNC-05 (an F on every G1, G2 and G3 block in G93) does not read the axis words of an offset, scale, dwell, macro call, reference return or probing block (G92, G52, G10, G51, G4, G65, G27 to G30, G31, G38.2 to G38.5) as a move of the modal motion. This is in both engines, so it holds for each rule with `when = "motion"`, in the older sets too. A G53 block and a block that writes its own G1, G2 or G3 are still checked. The cost: a probing block with no F in G93 is no longer found by the G1, G2, G3 rule of any set. Those rules' claims do not name probing moves (TinyG has its own rule that G38.2 cannot run in G93).

**Dropped.** Checks whose word has a second meaning or whose claims disagree: Siemens S, H and P ranges and M 0 to 99; 808D lathe G331/G332 with M3/M4; Sodick signed axis in G80 and four-digit P; UCCNC G43 H range (its claims disagree), G10 P ranges, and G31 pairs without X or Y; M6 of WinPC-NC in the program header.

Also left out: rows in `lane/families.toml`, so the nightly lane does not use these sets yet. A run by hand on CamCraft main `eb7017803` gave no finding: its 12 Sodick wire programs with `sodick-edm`, and its 21 Sinumerik mill programs (840D and 810M posts) with `sinumerik-808d-mill`, `sinumerik-828d-mill` and `sinumerik-one`. Copies with a seeded fault gave the expected findings. No posted program was linted with the 808D lathe, UCCNC and WinPC-NC sets.

The rules have a `why` but no `impact` and no suggested fix, as in every set but Fanuc and Haas: a report labels their findings `note`, and an `error` still makes the command exit 1.

**Cost to change.** Edit the spec, run `nc-lint gen` for that control and `UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity`. A new set needs its spec and one entry each in `crates/nc-lint/src/builtin.rs` and `crates/camcraft-nclint/src/builtin.rs`. The tests read the spec folder, so no test list or count changes.
