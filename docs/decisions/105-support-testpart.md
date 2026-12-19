---
issue: 105
summary: "the standard support test part (LABS-TP1): one definition in mm and inch, one command makes the project and the posted program for any shipped post (unit follows the post's own `programUnits`, a refusal is a result), the committed reference run with the 770MX program, the four measurements with tolerance bands calibrated on the first real run (CamCraftLabs#107), `/report` in the Discord bot and the same four-field form on the evaluation page, both filling the report link; the grade and the link kept equal by a drift test"
---

## CamCraftLabs#105 - the standard test part: one definition, one command, per-post units

**Decided.** The part is one definition, `support/testpart/part.toml` (LABS-TP1): every
number carries its mm and inch reading, `support/testpart/profile.py` checks the two
readings agree (within 0.001 mm) and that the part fits its stock, and the generator
`support/testpart/make.py` writes, per shipped post, the CamCraft project (camscript),
the profile DXF, the posted program, plus one `SETUP.md` sheet and a `manifest.toml`
record of the run. One command makes the project and the program for any shipped post.
The tool is the owner's 770MX tool: T31, 1/4 in 3-flute carbide, 9500 rpm, F34, plunge
half of it (CamCraftLabs#107). G54 sits at the stock's front-left top corner.

**Why.** One physical part for every machine is the point of the issue: an owner
measures four numbers and sends them, and the numbers mean the same thing on every
machine. The mm-first reading is forced: CamCraft's internal unit is millimetres
whatever the document unit is (every number a camscript or MCP call carries is mm),
and the inch numbers are what an inch program posts and what the first real run
measured. The hashes of the post files are checked against `data/support/posts.toml`
before a program is posted, so the run can never be newer than the pin without saying
so; the post scripts are read with `git archive` only (the pattern of
`crates/review-card/scripts/collect.sh`), CamCraft is never changed, and its testdata
and models are never read.

**Dropped.** One part per unit (an inch part and a metric part): two definitions to
keep in agreement for no gain, since the physical part is one and only the posted
program differs. Committing the `.camproj` files: they are generated, one is ~1500
lines (over the file-size rule), and the camscript next to each program carries the
same setup in readable form. A fixed tool number for every machine's table: the sheet
says what to do when a table has no T31 (move the tool or renumber), which is what a
person does at the machine anyway.

**Cost to change.** Low: the part is data; a new size or tool is an edit of
`part.toml` and a re-run of the generator. The committed reference run
(`support/testpart/reference/`) names its CamCraft commit, so a later pin change shows
up as a stale manifest until the run is regenerated.

## CamCraftLabs#105 - the unit of each program follows the post, and a refusal is a result

**Decided.** Each program's unit comes from the post itself: `programUnits` in the
`.cps` says whether it writes inch, and a post that cannot write inch gets the metric
program of the same physical part (`make.py` `units_for`). CamCraft refuses to post a
milling setup with a post that does not serve milling (the wire EDM, laser, plasma,
sinker and lathe posts), and `make.py` records that refusal in the manifest and the
sheet and goes on with the other posts: a refusal is a result, not a crash.

**Why.** Of the 28 shipped posts, 17 post the part and 11 refuse it by design; the run
of 2026-12-08 (committed as the reference) records exactly that: 17 posted, 11 refused
with the reason CamCraft gave. A metric post that cannot write inch still gets a
runnable program of the same part, so an owner of a metric-only machine can cut the
standard part and report the same four numbers in mm.

**Dropped.** Posting every post regardless of what it serves: CamCraft blocks it and
the generator would have to fake success. Forcing inch everywhere: seven posts state
metric-only in `programUnits` and would write a program their control cannot read.
Stopping the run at the first refusal: the refusals are expected, and one wrong post
would hide the other 27 results.

**Cost to change.** Low: `units_for` is one function; the refusal handling is the
manifest's `status`/`refused` fields. A post that starts serving milling needs no
change here — the next run posts it.

## CamCraftLabs#105 - the tolerance bands, calibrated on the first real run

**Decided.** The four measurements (length X, width Y, bore diameter, bore depth) have
fixed nominal and band in both units, in `data/support/testpart.toml`: every
measurement in its band proposes Gold, any out of band proposes Silver, and the
deviations are listed. The band is +/-0.005 in (+/-0.127 mm, the inch band converted,
so a metric report on the same physical part grades the same). The bands are calibrated
on the owner's real run (CamCraftLabs#107, Tormach 770MX, 2026-12-07): width +0.007 by
both measurers is out of its band, the other three are in, and the run then proposes
the Silver the owner proposed. The tier is a proposal from the bands only — no extra
judgment — and Platinum and Native stay with a person (the rules cap a tier by
evidence: measured-part allows up to Platinum).

**Why.** The issue asks for a report that "gives a tier without extra judgment". A band
calibrated on the one real run is the narrowest criterion that still has evidence
behind it: it catches the gross faults a support report is for (a wrong offset,
deflection, a burr, a missing operation — each is far outside 0.005 in) and tolerates
normal caliper and machine variation (the run's other three numbers, measured by two
people, are all inside it).

**Dropped.** Tighter bands (e.g. +/-0.001 in): no evidence supports them — the real
run's own width deviates +0.007 and its other numbers up to 0.004 — and a band the one
real machine fails on every number would make every report Silver. A per-machine band
table: the point of the standard part is one criterion for every machine; machine-side
variation is what the report's notes and the person who accepts are for. Letting the
reporter pick the tier: that is the extra judgment the issue removes.

**Cost to change.** Medium: the bands are data (`testpart.toml`), but they are
calibration: a change needs measurements behind it. The bot, the sheet and the page all
read the same file, and the drift test keeps the Rust and Python grades equal, so one
edit moves all three at once.

## CamCraftLabs#105 - /report and the page form: the bot fills what it can know, a person does the rest

**Decided.** `/report <post> <machine> <x> <y> <bore> <depth> [notes] [units]` grades
the four numbers against the bands and answers with the proposal, the four numbers with
their bands, and the pre-filled report link: post, vendor, model, machine type,
control, feature, tier, evidence (measured-part), material, CamCraft release, post file
hash, tester and the notes carrying the measurements. The two fields a person must do —
the NC software version and the tick box — are left open, the row still goes through
`support/intake.py` in a pull request, and a person accepts each report. The evaluation
page carries the same four fields as a form whose script (a) grades against the same
bands embedded from `testpart.toml`, (b) writes the same notes text, and (c) builds the
same link; no backend, nothing sent until the reporter submits on GitHub. The old
`/report [post] [feature]` link-builder is replaced.

**Why.** The bot holds no GitHub token and no secret (the design of CamCraftLabs#44),
so it cannot file the report itself; the link is the most it can do, and the form still
needs the reporter's handle, NC software version and consent. Keeping the grade, the
notes text and the link in one shape across the bot (`cmd_report.rs`), the Python
module (`support/reportlib.py`) and the page (`build_page.py`) is what makes "the same
four numbers, the same proposal" true on all three; the drift test
(`drift_tests.rs`) runs the Python module and demands the same grade and the same link
parameters from the Rust, and the page's data is embedded from the same `testpart.toml`
at build time, so the page cannot drift from the data.

**Dropped.** A bot that files the report itself: it would need a GitHub token, which
#44 keeps out of the bot. Grading only in the bot and leaving the page form ungraded:
the tier would then be a pick-list choice on the page, which is the extra judgment the
issue removes. A third grading implementation with its own test: the page's comparison
is three lines over data embedded from the same file; the structural test pins the
section and the data, and the drift test pins the two implementations that carry real
logic.

**Cost to change.** Low: the command surface is the registry entry and `cmd_report.rs`;
a different field set is an edit of `link_params` (Rust), `link_params` (Python) and
`REPORT_JS`, with the drift test failing until all three agree.

## CamCraftLabs#105 - /report keeps the link inside one Discord message

**Chosen.** The bot's answer (`cmd_report_reply.rs`) puts the reporter's note in the
link only when the whole answer stays within Discord's 2000 characters for one message.
When it does not (a note of about 250 characters or more, or fewer non-ASCII ones, since
the note is percent-encoded into the one-line link), the link is made without the note
and the answer says so: the reporter adds the note in the form's Notes field. The fixed
text after the link is shorter, to leave room.

**Why.** The final review of PR #141 found that `reply::clip` cut at the last line end,
so a long note dropped the whole link line and the warnings after it: the command
accepted the input (notes up to 500 characters) and answered without the report link.

**Dropped.** Lowering the notes limit alone: the answer with no note was already 1973
characters, so no useful limit fits, and a non-ASCII note costs up to 12 characters each
in the link. The link as its own message or a button: more change than this fix needs;
left for later if the note-less link proves awkward.

## CamCraftLabs#105 - the committed reference run

**Decided.** `support/testpart/reference/` commits the record of the run of
2026-12-08 at the CamCraft commit `posts.toml` pins: `manifest.toml` (every shipped
post: units, status, program hash, or the refusal reason), `SETUP.md`, and the 17
posted programs under their post directory. `support/testpart/out` (generator scratch)
is gitignored. `test_testpart.py` checks the manifest against the part definition and
the pins: every post covered, every hash equal, every program in the unit its post
states (D0.25 for inch, D6.35 for mm), and the Tormach PathPilot program — the one the
owner's 770MX cuts — carrying the run's tool, speeds and feeds.

**Why.** The issue's first Done-means item is "the 770MX program is the one the owner
cut". The committed program is the evidence a reviewer can check without building
CamCraft, and the manifest makes the whole run reproducible: the same commit, the same
command, the same hashes. The generator itself is tested end to end with a stub
camcraft-cli and a throwaway data directory, so CI does not need a CamCraft build.

**Dropped.** Committing the `.camproj` files (generated, large, regenerable — above);
regenerating in CI (it would need a CamCraft build at the pinned commit, which the
Labs CI does not have); committing nothing and trusting the command (then the "the
owner cut this program" item has no artifact to point at).

**Cost to change.** Low: regenerate with the command and commit the new run; the
manifest names its commit, so staleness is visible.

## CamCraftLabs#105 - comparing the program that was cut with the reference

**Decided.** `support/testpart/compare.py` compares a program a machine cut with the
reference program of its post and answers with one of four verdicts, from the strictest
down. `identical`: the same bytes. `same-text`: equal once line ends, trailing blanks,
empty lines and lone `%` tape marks are set aside. `same-motion`: equal once comments
(`( ... )` and `; ...`) are also set aside. `different`: anything else, with each
differing line numbered in both files. The tool refuses to compare (exit 2) when the
reference program's SHA-256 is not the one `manifest.toml` records, when the post
refused the part, or when the file is not UTF-8 text. It only reads.

**Why.** The first Done-means item says "the 770MX program is the one the owner cut".
Until now the match was shown by tool, feeds, geometry and post hash only; a byte
compare was step 1 of #170 and needed the owner to diff by hand. With this tool, the
owner runs one command and pastes its answer. `same-motion` passes a program whose
comments differ. Comments do not move the machine, and the changed comment lines are
still listed, so a person sees each one. A word moved into a comment (for example `S9500
(M3)`) changes the words the control acts on and gives `different` (pinned by a test).

**Dropped.** One yes/no answer: a transfer that only changes line ends would then look
like a different program. Comparing parsed G-code words (so `X1.0` equals `X1.`): that
would need a G-code reader per control and could call two programs equal that a control
reads differently. The text compare is stricter and needs no reader.

**Cost to change.** Low: one file with its tests (`support/test_testpart_compare.py`).
