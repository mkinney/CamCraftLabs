---
issue: 442
summary: "nc-lint rule sets, wave 7: 135 generated rules for Okuma OSP-P300, OSP-U100L, OSP5000L-G and OSP5020M, ProtoTRAK SMX and Sinumerik 801T; PlanetCNC, RichAuto and the two Ruida controls skipped (no usable program claims); both engines gain a line continuation mark (`$`) and the state G96"
---

## CamCraftLabs#442 - nc-lint rule sets, wave 7

**Decided.** Six of the ten controls get a generated rule set, 135 rules in all. Each rule names its verified `ncfacts` claims in `rules/generated/spec/<control>.toml`; the set is in `nc-lint`, the fold-in crate and the web page.

| Control | Rules | Errors | Warnings |
|---|---|---|---|
| `okuma-osp-p300` (lathe) | 31 | 26 | 5 |
| `okuma-osp-u100l` (lathe) | 33 | 27 | 6 |
| `okuma-osp5000l-g` (lathe) | 25 | 18 | 7 |
| `okuma-osp5020m` (mill) | 28 | 20 | 8 |
| `prototrak` (`.GCD` files only) | 4 | 1 | 3 |
| `sinumerik-801t` (lathe) | 14 | 9 | 5 |

Four controls get no set. A set needs at least three rules that rest on verified claims:

- `planetcnc`: one usable claim, the P word of G54.1. The other claims are the meanings of codes, the order of execution and settings.
- `richauto`: the claims are the meanings of codes and the settings of the controller. The only program limit is the tool range T1 to T4 of one model.
- `ruida-rdc6445g` and `ruida-rdc644xg`: the claims are parameters of a laser panel. None names a code or a word of an NC program.

Two additions to both engines, which the Okuma claims need:

- `continuation` in a spec and a rule file: a line that starts with this mark belongs to the block before it. Okuma programs write long cycles on two lines with `$`; without it, each such cycle is a false "word is missing". It is off by default, because Grbl uses `$` for its commands.
- The state `constant_surface_speed` of `forbidden_while` (G96 on, G97 off), for threads that raise an alarm in G96.

**Why.** A rule is an `error` only when a claim says so and the check reads everything that it needs. It is a `warning` when:

- the claim says that a code takes a word, not that it needs it (G04 on the 5000L-G and 5020M, all word rules of the ProtoTRAK);
- it rests on a modal state. nc-lint skips a block that holds a variable or an assignment, so a G01, G40 or G97 in it is not seen;
- no claim says that two codes of a group in one block are an error;
- a valid program can look the same: an optional 3-D arc on the 5020M takes R and I, J, K together, and a subprogram ends with RTS or RET, which the check does not read.

Limits of the sets, on purpose:

- The claim counts in the issue are from before the export audit. The committed data has fewer claims for each of the ten controls (for example 156 for the P300, not 1618). The sets use only what is committed and verified.
- Words with `=` (HP=, SB=, XA=) and names with letters (NLAP1, OSHAFT) make a block unreadable for nc-lint. So G20/G21 with HP has no rule, and a LAP call with a name in letters is not checked.
- A LAP call with its own N number but no contour name is not found, because both use the letter N.
- An "own block" rule checks other G codes only, not M codes or axis words.
- T0 is not flagged on the ProtoTRAK and the 801T: their claims start at 1, and no claim is about T0.
- M17, M30 and M70 on the 801T are "reserved, do not use" in the claims. The rule is a warning, because no claim says what the control does.
- There is no rule on the list of codes of the ProtoTRAK: the data has no G90 and no G91, so the list is not complete.

**Dropped.** Checks whose claims disagree or whose word has a second meaning: S, M and T ranges of the U100L (two manuals give different limits), M 0 to 253 of the P300 (the same manual names M321 and M421), R with X or Z in the U100L drilling cycles, X and Z in each G31 to G33 block (needed in the first block only), and G31 to G33 in nose radius compensation (no claim names these codes).

Also left out: rows in `lane/families.toml`. CamCraft main `988a6064b` has no posted program for an Okuma, ProtoTRAK or 801T control, so no set was run on a real program; the good programs of the tests are our own.

The rules have a `why` but no `impact` and no suggested fix, as in every set but Fanuc and Haas.

**Cost to change.** Edit the spec, run `nc-lint gen` for that control and `UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity`. A new set needs its spec and one entry each in `crates/nc-lint/src/builtin.rs` and `crates/camcraft-nclint/src/rules.rs`. The rule counts are also in `crates/nc-lint/tests/generated_wave7.rs`. To take a mark or the new state out again, remove the rules that use it first: an unknown key or state is an error.
