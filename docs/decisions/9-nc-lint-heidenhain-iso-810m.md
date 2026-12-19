---
issue: 9
summary: "nc-lint Heidenhain TNC ISO (DIN/ISO) and Sinumerik 810M rule sets: an ISO block tokenizer the rule file selects, 9 Heidenhain and 13 810M rules from verified ncfacts, two new check kinds (`program_frame`, `param_range`), `same_group` reads M codes too, Klartext rule set dropped (the Klartext post has no golden under the lane roots)"
---

# CamCraftLabs#9 - Heidenhain TNC ISO and Sinumerik 810M rule sets

One file for the one PR that finished the remaining items of CamCraftLabs#9
(the list the audit of 2026-12 left on the issue, continued as CamCraftLabs#92).
CamCraftLabs#92 said "one PR each" for its items; both items went into this one
PR because they share the engine work (the `same_group` extension serves both
sets, and the two new check kinds are used by both), and that choice is
recorded here. Each choice below is its own section.

## CamCraftLabs#9 - the Heidenhain goldens are DIN/ISO, not Klartext

**Decided.** The Heidenhain item is done as a DIN/ISO (Heidenhain "ISO
programming") tokenizer and rule set, `rules/heidenhain-tnc640.toml`, named
after the ncfacts control the facts come from. A Klartext rule set is dropped.

**Why.** The issue and the audit named "Heidenhain Klartext", but every
`heidenhain/**` golden CamCraft writes is the TNC's documented DIN/ISO
programming mode: a `%VMC_3-AXIS G71 *` header, numbered blocks ending in `*`,
signed `X/Y/Z` words, and `G200`/`G206`/`G207`/`G247` cycle calls with `Q`
parameters (CamCraft's `heidenhain` post says so in its own header comment and
cites the TNC 640 ISO manual; the goldens match). The Klartext post
(`heidenhain-klartext.cps`) writes Klartext, but it has no golden under the
lane roots (`crates/app/tests/golden/nc`, `examples/catalog`), so a Klartext
rule set would have nothing in the lane to check and its "0 untriaged
findings" could not be shown. The Done means of the issue ("reads every
`heidenhain/**` golden with no parse error", "0 untriaged findings on the
`heidenhain/**` goldens") are met by the ISO set on the files that exist.

**Dropped.** A Klartext tokenizer and `rules/heidenhain-klartext.toml`: no
golden under the lane roots to read or to lint, and CamCraft's recorded
Klartext goldens live outside the lane roots. If CamCraft ever posts Klartext
into `crates/app/tests/golden/nc`, the tokenizer is the new work; the ISO
tokenizer here is not reusable for it (a different language).

**Cost to change.** Low: a Klartext set later is a new tokenizer, rule file
and lane row; nothing in the ISO set blocks it.

## CamCraftLabs#9 - a separate tokenizer, chosen by the rule file

**Decided.** A new module `crates/nc-lint/src/heidenhain.rs` tokenizes the
Heidenhain ISO block form; a rule file picks it with `dialect =
"heidenhain_iso"` (default `word_address`, the RS-274 tokenizer). `lint()`
dispatches on the rule set's dialect.

**Why.** The ISO block form differs from the word-address tokenizer in four
ways the goldens need: the `%` header and `N99999999 %` end block carry the
program name and unit, not machining words; the trailing `*` ends every block;
`;` and `( )` are comments; and a cycle block assigns its parameters as
`Q200=+2` (two numbers in one word). Bolted onto the word tokenizer, these
would be four more special cases in code every other control runs; a separate
tokenizer keeps both dialects simple, and the rule file names the dialect
explicitly, so a rule set can never be read with the wrong tokenizer.

**Dropped.** Extending `tokenize_with` with a `heidenhain` flag (same special
cases, one function); inferring the dialect from the text (a wrong guess would
silently change which rules fire).

**Cost to change.** Low: the dialect enum has two variants; another dialect
adds a variant, a tokenizer and a rule-file value.

## CamCraftLabs#9 - cycle parameters are words with a parameter number

**Decided.** `Q200=+2` is read as one word: letter `Q`, the assigned value as
its number, and the parameter number (200) in a new `Word::param` field. Two
new check kinds use it: `param_range` (the value of one parameter lies in a
range: Q201, Q206, Q239) and `program_frame` (the program opens with a `%`
header and closes with the `N99999999 %` end block). `same_group` was extended
to read M codes as well as G codes; the 810M set uses it for its M groups.

**Why.** The manual's cycle facts are per parameter (Q201 depth, Q206 feed,
Q239 pitch, Q339 preset row), so the rules need the parameter number, not just
the letter. Keeping the assignment a word makes the existing `requires_word`
kind work for "a cycle block carries Q parameters" with no new kind.
`program_frame` is a whole-program rule like `program_end`, so it runs as a
pass over the blocks, not per block. The `same_group` extension was needed for
the 810M M groups (M02/M17/M30, M03/M04/M05/M19); existing groups list only G
codes, so their behaviour does not change (verified by the full test suite).

**Dropped.** A separate `assignments` list on `Block` (the rules would need a
second word lookup); a generic "word with index" model for all dialects (only
Heidenhain ISO writes indexed assignments today).

**Cost to change.** Low: `param` is `None` for every word the word-address
tokenizer reads; the two check kinds are additive.

## CamCraftLabs#9 - the rule set is named after its ncfacts control

**Decided.** The rule file is `rules/heidenhain-tnc640.toml` with
`control = "heidenhain-tnc640"`, the control id of the ncfacts file the facts
come from, not `heidenhain` (the post id) or `heidenhain-iso`.

**Why.** The lane requires a rule file's `control` to equal its file name, and
the convention across the rule sets is that the control id is the ncfacts
file name (fanuc-0if-mc, sinumerik-840d, ...). The post writes the ISO
dialect described by the TNC 640 ISO manual, which is the manual our verified
ISO facts were extracted from; naming the set after that control keeps the
facts and the rules traceable together.

**Dropped.** A new `heidenhain` ncfacts control file duplicating the TNC 640
ISO rows (two files, one source of truth).

**Cost to change.** Low: renaming needs the file, the control field, the lane
row and the fold-in JSON together.

## CamCraftLabs#9 - Sinumerik 810M: modal-group rules on the word tokenizer

**Decided.** `rules/sinumerik-810m.toml`: 13 rules, all `error`, from the
verified facts of `data/ncfacts/sinumerik-810m.jsonl`: dwell G4 alone and with
a duration, one code per modal group (eight G groups and two M groups), and a
program end. No new tokenizer; the post's R-parameter definition lines stay
macro statements.

**Why.** The 810M dialect is word-address G code, which the existing tokenizer
reads; its facts that a check can express are the modal-group table (p223,
p224, p226), the dwell rules (p86) and the program end (p7). The goldens put
one code per group per block, so the rules fire on nothing there; every seeded
fault proves it fires on a violation. The R-parameter lines (`R05=0 R10=6`)
are assignment lines the 840D set also leaves to macro skipping; reading them
needs a parameter-assignment tokenizer for a dialect whose only use in the
goldens is cycle data the lane does not interpret.

**Dropped.** Rules for G36 rigid tapping, G92 spindle limit and G25/G26
limit stops: their codes appear in no golden, so a seeded fault would have to
invent the block, and their facts need state (rotary axis mode, setting data)
nc-lint does not track. The `L conflicts with M02/M30/M17` fact (p112): no
check kind expresses "word letter L with codes M02/M30/M17" without a new
kind, and no golden or plausible fault needs it yet.

**Cost to change.** Low: adding a dropped rule needs only a new check kind or
tracked state, not a rework.

## CamCraftLabs#9 - lint only, no read-back for either control

**Decided.** Both new families are linted, not read back: no `readback` and no
`grbl_sim` in their lane rows.

**Why.** rs274 reads LinuxCNC's dialect, not the Heidenhain or Sinumerik
dialects (as for the 840D set), and no independent Heidenhain or 810M
interpreter that we may run is known. The read-back goal of CamCraftLabs#9
was the rs274 comparison, which PathPilot and LinuxCNC cover.

**Dropped.** A CL-comparison read-back: out of scope here; it would need
CamCraft's cutter-location data and a new comparison, for one control family
at a time.

**Cost to change.** Low: a read-back job can be added per family later without
touching the lint rows.

## CamCraftLabs#9 - the fold-in crate mirrors the engine

**Decided.** `crates/camcraft-nclint` gets the same tokenizer, dialect field
and check kinds; its JSON rule files are generated from the two new TOML rule
files (`UPDATE_FOLDIN_RULES=1`), and the parity test count goes from 9 to 11.

**Why.** The fold-in crate is the form CamCraft takes; `foldin_parity` must
keep passing, so an engine change here is an engine change there, and the new
rule sets ship as built-in JSON with the other nine.

**Dropped.** Shipping the new sets only as Labs TOML (the fold-in would then
need a rewrite at fold-in, which CamCraft's AGENTS.md forbids).

**Cost to change.** Low: the mirror is mechanical; the parity test catches
drift.

## CamCraftLabs#9 - review fixes: the cycle facts cite the Cycles manual

**Decided.** Rules HEIDENHAIN-ISO-03 to -08 cite "HEIDENHAIN TNC 640 User's
Manual, Programming of Machining Cycles (ID 1303406-23)", the manual their
ncfacts rows come from, and rule -09 cites ISO Programming p634 (the `*`
end-of-block fact), not p130. The rule file header, the `heidenhain.rs`
provenance comment and `docs/pilot-report.md` name both manuals where they
are used.

**Why.** The review of 2026-12-07 found that the first version cited the ISO
Programming manual for every rule, while the rows behind 03-08 (the Q
parameters of Cycles 200/206/207, p78/80/133/137; M99, p52; Cycle 247 Q339,
p256) are in the Cycles manual, and no row exists on p130. AGENTS.md requires
each fact with its manual and page; a wrong citation breaks traceability.

**Dropped.** Re-extracting the rows: the rows and their pages were right;
only the citations in the rule file and the prose were wrong.

**Cost to change.** Low: the citations are data in the rule file plus three
prose places.

## CamCraftLabs#9 - review fixes: a `%` is a program marker only where one opens

**Decided.** The tokenizer treats a line as a program marker only when it
opens with `%`, or with `N99999999 %` before any comment starts; a `%` later
in the line (a `;` or `( )` comment from an operation or setup name) is text,
and the block is read normally.

**Why.** The review's probes: `N10 G200 ; 100% feed*` lost its whole block to
the old `contains('%')` test and HEIDENHAIN-ISO-03 did not fire; and a
program with no `%` header whose first line was `N5 ; STEPOVER 40%*` passed
the frame check, because the comment line counted as the header. Both are
false negatives that no golden shows. Each probe is pinned by a test in
`crates/nc-lint/tests/heidenhain.rs` and by the tokenizer's unit tests.

**Dropped.** Keeping `contains('%')` and special-casing comments: the same
false negative returns for any comment form not covered; the prefix rule is
what the goldens and the program structure actually show.

**Cost to change.** Low: one predicate in the tokenizer.

## CamCraftLabs#9 - review fixes: the 810M program end is M02/M30

**Decided.** SINUMERIK-810M-13 accepts M02 or M30 only; M17 left its end
codes.

**Why.** The review noted that a main program ending with a subroutine
return passed the rule. The facts say M02/M30 are the part program end codes
in the final block (p7) and that M17 ends an L subroutine and returns to the
caller (p111); all thirteen 810M goldens end with M30, so the tighter rule
changes no lane result. M17 stays in the M2 modal-group rule (-11), where
the group table (p226) puts it.

**Dropped.** Recording M17 as accepted: the facts do not support M17 as a
program end, and recording a wrong acceptance as a decision would mislead
the next reader.

**Cost to change.** Low: the code list in the rule file and its generated
JSON.

## CamCraftLabs#9 - the inferred checks are `error`

**Decided.** HEIDENHAIN-ISO-03, -07 and -08 say "Inferred" in their fact
text but stay `error`, unlike the 840D set, which uses `warning` where a
fact does not fully guarantee the check.

**Why.** The 840D warning is for the D word, where machine data can supply
the value the rule wants to see. Here the Q words and the axis word are
always written in the block itself, no hidden source can supply them, and
the cited facts are `verified`. The goldens are clean at `error`, and a false
positive would have shown in the lane before merge, not after.

**Dropped.** Downgrading to `warning`: the lane counts only `error` findings
and seeded faults, so a warning rule would escape the lane's check.

**Cost to change.** Low: the severity key in the rule file.

## CamCraftLabs#9 - review fixes: the file layout follows the 400-line rule

**Decided.** The `program_end` and `program_frame` passes moved from
`check.rs` into `crates/nc-lint/src/frame.rs` (mirrored in `camcraft-nclint`),
the `Dialect` enum moved to `token.rs`, and the lane fixture tests moved to
`lane_run_tests.rs`.

**Why.** The review found four files over the 400-line limit of AGENTS.md
(`check.rs` 420 and 416, `rules.rs` 410, `lane_tests.rs` 403). The moves put
every file under the limit without changing behaviour.

**Dropped.** Trimming doc comments to fit: the code was right, the file
layout was not.

**Cost to change.** Low: the modules are mechanical splits; the parity test
catches drift between the two crates.
