---
issue: 46
summary: "nc-sim step 1 (Tormach 770MX): rules from ncfacts (unknown code = not simulated), machine values marked unconfirmed, rs274 comparison on goldens and seeded faults"
---

## CamCraftLabs#46 - nc-sim step 1: interpreter and limits from ncfacts, rs274 comparison, seeded faults

**Decided.** A new crate `nc-sim` (library and CLI) simulates the Tormach 770MX with
PathPilot. The rules come from `data/ncfacts/tormach-pathpilot.jsonl` through
`Rules::from_facts`; the machine comes from `machines/tormach-770mx.toml`. A lane
(`lane/nc-sim.sh`, workflow `nc-sim-lane.yml`) runs the CLI on CamCraft's tormach goldens
and the one tormach catalog program, compares each with LinuxCNC `rs274`, and checks 18
seeded faults, also against `rs274`.

**Why.** The issue asks for an engine that is data, not code, per control, checked by an
independent reader and by seeded faults. The first run on CamCraft `main` gives 32 of 41
programs with the same path as `rs274` (one more is an explained harness difference), 8
honestly "not simulated", and 18 of 18 faults caught.

### Code support is read from facts, and a code without a fact is not simulated

A code is *documented* when facts describe it and none says it is unsupported,
*unsupported* when a note says so for the machine kind (`not supported`, or `supported on
lathe only`), *in conflict* when notes disagree (`G88`: one page says supported, one says
not), and *unknown* when no fact names it. Only the first is run, the second is refused
with the cited page, the others end the run as "not simulated" with the reason.
**Dropped:** treating an unknown code as accepted (a guess, against the issue: "a missing
fact means not simulated"); treating a conflict as the newer fact (no basis to rank them).
**Cost to change:** one function (`Rules::from_facts`); new facts change the result without
code changes.

### Alarm texts are matched, not parsed

`alarm_if` objects are free text. The interpreter asks for the alarm of a code by a short
phrase (`rules.alarm(code, "negative or zero")`) where it implements the check, and
cites the fact that matches. A phrase that no fact contains gives a refusal without a
page, never a wrong page. **Dropped:** a grammar for alarm texts (the extractor's wording
varies, and a wrong parse would hide a rule). **Cost to change:** a new check is one
function plus one phrase; renaming a fact text breaks the citation silently (a unit test
covers the G73 case).

### Reuse of nc-lint's tokenizer and rs274 reader, no new dependency

`nc-sim` depends on the workspace crates `ncfacts`, `findings` and `nc-lint` (for
`token` and `canon`), and on `serde` and `toml`, which nc-lint already uses. No new
external crate. **Dropped:** copying the tokenizer (two readers of the same word format
would drift). **Cost to change:** at fold-in, the tokenizer and `canon` move to a shared
crate.

### Machine values are CamCraft's numbers, marked unconfirmed

The 770MX travel (28 x 15 x 26.5 inch), spindle (175 to 10000 rpm), feed maximum (300 in/min)
and 10 changer pockets are copied from CamCraft's own `tormach-770mx.mch`, with that
source written in the machine file. They are not from the operator manual and are likely
rough (the travels look generous). The file says so; a finding that rests on them is
"to confirm". Step 2 (the owner's runs) replaces them. **Dropped:** values from memory of
the manual (no citable page).

### Travel is checked by span, because the work offsets are not known

Positions in the program are work coordinates; the position of the work zero on the
machine is the operator's. The check is that the extent of the program in an axis does not
exceed the length of travel (necessary, not sufficient). Moves in machine coordinates
(G53, G28, G30) are left out. **Dropped:** an absolute soft-limit check (needs offsets).

### Work offsets and stored home positions are zero

Same as the `rs274` harness's default parameters, so the two paths compare directly. The
assumption is printed with each run. **Cost to change:** an `[offsets]` table in the
machine file and a tracked G10/G92 (both are "not simulated" now).

### Canned-cycle details that the facts do not give come from rs274 and are marked

The G73 rise and G83 re-entry gap (0.010 inch) are read from `rs274` 2.9.4 output and
recorded in the machine file with that source. The cycle order of moves (preliminary
traverse, feed, retract by G98/G99) follows the public NIST RS274NGC description. If
PathPilot differs, the owner's air-cut runs will show it.

### An own rule is marked as an own rule

`NS-TOOL-NONE` (a feed move with no tool loaded) has no manual page. Its finding names
"nc-sim own rule" as its basis, severity `costly`, and does not fail the lane. The other
machine-limit rules (`NS-TRAVEL`, `NS-RPM-*`, `NS-FEED-MAX`, `NS-TOOL-POCKET`) name the
machine file and its source.

### The facts and stock rs274 disagree in two places, and both are kept visible

`G0` with no axis word and `G41 D0` are alarms by the PathPilot facts and accepted by
`rs274`. The simulator follows the facts. The fault file records `reader = "accept"` with
the reason, so the lane stays green and the difference is listed in every report, for the
owner to settle on the real machine. **Dropped:** changing the rules to match `rs274`
(the issue makes the real control the judge).

### The lane fails on unexplained differences, with the explanations as data

`lane/nc-sim-lane.toml` holds `[[explained]]` entries (file, kind, text, reason), and
`lane/nc-sim-faults.toml` holds the seeded faults, one anchor each, in the same style as
nc-lint's lane. A fault whose anchor is gone, or whose rule already fires on the original,
is an error, not a pass. The lane is a separate workflow (like nc-lint's), nightly against
CamCraft `main`; it is not part of `cargo test`, which has its own tests on small inline
programs and on the real facts.

### Not simulated in step 1

Macros (the 7 probing programs), `G10 L2/L20`, `G92`, rigid tapping, G37, cycles outside
the XY plane, in incremental mode or with sticky Z/R, and the arc end-point radius check
(no fact gives a tolerance). Collision, trajectory and time are steps 3 and 4.

## Review round 1 (independent review at 81a9aac)

- Impossible R-format arc (R shorter than half the chord): not simulated, not clamped (never guess).
- CLI JSON carries the outcome, the not-simulated reason, move count and final modal state; `--format markdown` dropped, unknown formats rejected. The path stays library-only; said in `docs/nc-sim.md`. `serde_json` added to nc-sim (already used by findings and ncfacts).
- Travel: values kept, marked in the machine file and docs as probably 2x; no public source checked, so not halved.
- Fixed: G54.1 check with G41/G42 in the same block, travel span across a G20/G21 change.
- F word in a unit-changing block: not simulated. Dropped: reading it in the old or the new units (no fact, not checked against `rs274`).
- Harness tool table is now T1 to T1000, so the `harness-tool-table` explained difference is removed.
