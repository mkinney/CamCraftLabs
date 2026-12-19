---
issue: 9
summary: "nc-lint Sinumerik 840D sl / 828D mill rule set: 9 rules from verified facts, rule-file `keywords` so `G41 NORM` blocks are read, lint only, 810M and Heidenhain left"
---

## CamCraftLabs#9 - nc-lint: Siemens Sinumerik 840D sl mill rule set

Fourth slice of CamCraftLabs#9, after PathPilot and LinuxCNC ([9-nc-lint-pathpilot-linuxcnc.md](9-nc-lint-pathpilot-linuxcnc.md)) and Mach4 ([9-nc-lint-mach4.md](9-nc-lint-mach4.md)). The "Done means" of the issue (PathPilot and LinuxCNC, merged in PR #16) was already met; this slice takes one of the controls that the issue lists after them. Results: the section "Siemens Sinumerik" in [`docs/pilot-report.md`](../pilot-report.md).

### Scope: Sinumerik 840D sl mill; the 810M and Heidenhain stay open

**Decided.** This PR adds `rules/sinumerik-840d.toml` (9 rules; control id `sinumerik-840d`, the name of its ncfacts file, so `nc-lint drift` finds the facts) for the `sinumerik` post of CamCraft (`sinumerik/`, `inch/sinumerik/`, `synth_sinumerik.nc`: 20 programs). Left on CamCraftLabs#9: Heidenhain (Klartext and ISO). The `sinumerik-810m` post gets a family row with no rule set.

**Why.** The two Sinumerik posts are two controls. The 810M is an older word-address control with its own facts (`data/ncfacts/sinumerik-810m.jsonl`, 451 facts); mixing its programs into the 840D rules would test the wrong control. Heidenhain Klartext is a conversational language (`L X+10 Y+5 FMAX`), so it needs a real parser, not the word-address tokenizer: a separate, larger piece.

**Dropped.** The 828D: only `sinumerik-840d.jsonl` was read, `sinumerik-828d-mill.jsonl` was not compared, so the title and rule set say 840D only. Doing the 810M in the same PR (its own facts to read and rules to choose). Heidenhain here (new parser).

**Cost to change.** None: each further control is one rule file, one family row and its faults.

### Rules come only from verified facts that a check can express

**Decided.** Nine rules, each from `verified` rows of `data/ncfacts/sinumerik-840d.jsonl`, in our own words, with the manual and the PDF page of the row: G4 alone in its block (Fundamentals p393) and with a duration F/S, or X/P/U in ISO mode (p393, ISO Milling p68); G110-G112 alone (p183); Q on G73 and G83 (ISO Milling p94, p103); D with G41/G42 in the block or earlier (ISO p72); an axis word in the G41/G42 block (p266); no G17-G19 while compensation is on (p273); a drilling cycle and G00-G03 do not share a block (ISO p96, group table p519); program end M2, M30 or M17 (p42). Eight are `error`. SINUMERIK-05 (D with G41/G42) is a `warning`: verified rows say a tool change can activate an edge with no D word (Fundamentals p98, `MD20270`; ISO Milling p71, `$MC_CUTTING_EDGE_DEFAULT`), and the cited row (ISO p72) says only that G41/G42 take a D, so an error would be a false positive on valid programs. It has no lane fault (the lane counts only errors); the Rust test seeds it.

**Why.** Same method as the earlier slices: a rule must be a fact the manual states and a check kind that nc-lint has. Two rules are inferred, not stated: SINUMERIK-02 (dwell needs a duration) and SINUMERIK-04 (G73/G83 need Q) read a `takes_word` row as "requires"; their fact text says so. SINUMERIK-06 is weaker than its rows (G0/G1 active, axis of the active plane): it accepts any of X, Y, Z in the block, and its text says so. SINUMERIK-08 lists the cycles with a verified `conflicts_with G00-G03` row (G73, G76, G82, G84-G89); G81 and G83 have none and are in by their group, noted in the TOML. Two manuals are used because CamCraft's post writes both native words (`G41 NORM`, `G4 F`) and ISO-mode cycles (`G73`, `G83`, `G84`); a fact is taken from the manual that defines the word. The ISO-mode facts were not confirmed on a machine.

**Dropped.**
- G40 needs a G0/G1 block with an axis word (Fundamentals p266). the row says G40 requires G0 or G1 with an axis of the plane (ISO Milling p73, an activation or deactivation block). CamCraft's post writes `G40` in the first block of every program with no axis word, so the rule would be a finding on every golden; that is why it was dropped.
- G74 alone (p383): in ISO mode G74 is left-hand tapping with axis words, so the same code has two meanings.
- G90/G91 in one block: the ISO manual says the last one wins (p61), so it is not a fault.
- Spindle speed limits G25/G26 (three S words at most), `TRANS` alone, the cycle parameter lists of `CYCLE81`/`CYCLE83`: no check kind for them, and CamCraft's post does not write them.
- A `D` range, and any fact marked by the extractor as a note: not stated as a rule.

**Cost to change.** Low: each rule is a short TOML table.

### One engine addition: `keywords` in the rule file

**Decided.** A rule file may have a top-level `keywords = [...]`: bare words of more than one letter that the tokenizer skips instead of making their block a macro statement. The Sinumerik file lists `NORM`, `KONT`, `KONTC`, `KONTT` (G group 17, approach and retract of cutter compensation, Fundamentals p524). A listed word followed by `=`, `[` or a digit is not a keyword. The same change is in `camcraft-nclint` (`token.rs` is the same file in both crates, and the parity test now covers a program with these words).

**Why.** The first lane run missed three seeded faults on `G1 G41 NORM X5 ...`: the tokenizer reads any word with two letters as `IF`, `GOTO` and the like, and rules skip macro blocks. That means the rules for G41 and G42 would have passed every golden without reading one of its compensation blocks. A finding that cannot be seen is worse than a rule that is not there, so the keywords are data of the control, as the codes are.

**Dropped.** Teaching the tokenizer the whole Sinumerik language (`IF`, `MSG`, `MEAS=1`, `$AC_...`, `R50=...`): those lines stay macro statements and no rule reads them. That is stated in the pilot report. Skipping every multi-letter word for all controls: it would turn off the macro detection of the Fanuc, Haas and Mach4 sets.

**Cost to change.** About 20 lines in `token.rs`, `rules.rs` and `check.rs` of each crate (`tokenize_with`, one field), with a unit test.

### Lint only: no rs274 read-back

**Decided.** The family row has no `readback`. `synth_sinumerik.nc` joins the family; the generic `synth_*` row came first and had no rules, so the row for Sinumerik is put before it.

**Why.** rs274 reads LinuxCNC's dialect, not Sinumerik's (`CYCLE81`, `$AC_...`, `G710`); its errors would say nothing about the post. No independent Sinumerik interpreter is known that we may run in a container.

**Dropped.** A read-back with a noise list that explains every error.

**Cost to change.** A key in `lane/families.toml`, once an independent reader exists.

### Seeded faults: eight on real goldens, nine in Rust

**Decided.** `lane/seeded-faults-sinumerik.toml` (a new file; the workflow gets its own `--faults`) holds one fault per `error` rule on `sinumerik/drill_peck.nc` and `sinumerik/contour_control_comp.nc`. `crates/nc-lint/tests/sinumerik.rs` seeds the same into a clean program, and checks that the keywords do not hide a block but an unlisted word does. The lane unit test fails when an `error` rule has no lane fault.

**Why.** The lane fault shows that a rule fires in real post output; the Rust test runs with no checkout.

**Dropped.** Faults on other goldens: one golden shows the rule fires.

**Cost to change.** None.
