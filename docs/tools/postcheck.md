# camcraft-postcheck: check a posted program against its control's facts

`camcraft-postcheck` reads a posted G-code program the way its control would and reports where
the control would refuse it, or where it depends on a state that a setting of the machine
decides. Each finding cites the [ncfacts](../ncfacts.md) claim it rests on: document and page.
CamCraftLabs#663; the decisions are in [663-post-checker.md](../decisions/663-post-checker.md).

It is a library built to CamCraft's rules, with a page for the browser, a command-line example and a
harness that compares it with LinuxCNC `rs274`.

## Use

```sh
cargo run -p camcraft-postcheck --example postcheck -- --control tormach-pathpilot program.nc
cargo run -p camcraft-postcheck --example postcheck -- --control linuxcnc --limits limits.json --json program.nc
```

Controls: `tormach-pathpilot`, `linuxcnc`, `haas-ngc-mill`, `fanuc-0if-mc`. Exit code 0 when
there is no error finding and each line was checked, 1 when a program has an error finding, 2 on a
usage or input error, 3 when there is no error finding but a part of a program was not checked (each
one is listed) or a program has no block. Kinds of check with no cited rule for the control do not
change the exit code; they are in the "not covered" line.

A dash reads a program from standard input; see [piped input and literal filenames](postcheck-stdin.md)
for shell examples and input-selection rules.

`--limits` takes the machine limits of one job, with their source:

```json
{"units": "in", "source": "your machine manual, page", "x": [-6, 6], "y": [-3, 3], "z": [-4, 0.5],
 "spindle_max": 10000, "feed_max": 100}
```

The travel is in the work coordinates of the job (machine travel minus the work offset). The
numbers come from you; the checker has none of its own.

They belong to the first work offset that the program selects, as the operator set it. After a code
that selects another offset or changes the coordinates (G52, G92, G10 with a work offset, a write to
an offset parameter, parameter input with G10 L50, L52 or L70), the same X is another place on the machine: each later move is listed as "travel
limits not applied", until the program is back in the coordinates of the job. After G92 and after a
write to the offset of the job it never is. A move that names an axis whose end point is not known
(for example an incremental move at the start) is listed too.

Travel endpoints must be finite and ordered from minimum to maximum. Spindle and feed maxima
must be finite and nonnegative. Equal travel endpoints and zero maxima are allowed and enforced;
an omitted limit is not checked. Invalid limits are an input error, so no check report is produced.
This also applies to `Limits` constructed or deserialized directly by Rust callers: `check`
validates them before reading the program.

Library:

```rust
let binding = camcraft_postcheck::Binding::builtin("linuxcnc")?;
let report = camcraft_postcheck::check(&program_text, &binding, None)?;
for f in &report.findings { println!("{}: {} ({})", f.line, f.message, f.cite); }
```

## In the browser

[labs.craftydevs.org/postcheck-web/](https://labs.craftydevs.org/postcheck-web/): pick the control, then
drop a program file or paste the program. The checker runs in the page as WebAssembly; the program is
not sent anywhere. "Load a program with seeded faults" shows four findings for PathPilot.

- **Findings**: the line and its text, the severity, the manual and page, and the fact in our words. At
  most 500 are shown, errors before warnings; the counts are of all.
- **What was checked, and what was not**: the kinds of check with no cited rule for the control, each
  machine limit that is not typed in, and the lines that the checker could not follow. A result with
  no findings still shows these.
- **Machine limits** (optional): the travel in work coordinates, the highest spindle speed and the
  highest feed, as in `--limits`. A number that is not clear, or a travel with one end, stops the check.

A program may have at most 64 MB. One with very many short blocks can need more memory than a page can
have; the page then says so and gives no result.

Build and test it alone (needs the Rust target `wasm32-unknown-unknown` and Node 22; the last line needs
Chrome or Chromium):

```sh
sh crates/postcheck-web/build.sh target/postcheck-web
cargo test -p postcheck-web
node crates/postcheck-web/web/test.mjs target/postcheck-web
node crates/postcheck-web/web/smoke.mjs target/postcheck-web
```

The module has no wasm-bindgen: `input_buffer(n)`, `controls()`, `check(control_len, limits_len,
program_len)` and `output_ptr()` (`crates/postcheck-web/src/abi.rs`); `web/glue.js` wraps it. The page is
part of the [Labs site](../evaluation-site.md), which CI builds and deploys from `main`.

## What it checks

| Category | Checks | PathPilot | LinuxCNC | Haas NGC | FANUC 0i-F |
|---|---|---|---|---|---|
| modal groups | two codes of one group in a block | yes | yes (groups with facts) | yes | not covered: no fact (FANUC keeps the last code) |
| unknown G codes | a G code that the control does not have ([guide](postcheck-g-codes.md)) | nine codes that its pages exclude (warning) | yes | not covered | not covered |
| M codes in a block | how many one block holds ([guide](postcheck-m-codes.md)) | 4 | 4 | 1 | 1, or 3 with a parameter set |
| canned cycles | required Z/R/Q kept through a cycle run, Q > 0, R not below Z, an axis word, no cycle under cutter comp or in G93, axis words after G80, a repeat count L that is a positive integer, no negative dwell P in G82, G86, G88, G89, no A, B or C word, no X, Y, Z with U, V, W | yes, except A, B, C and U, V, W | yes | Z required; Z of G74, G76, G77 and G150, Q of G150, an axis word on G174 and G184 (warnings, [guide](postcheck-needed-words.md)) | Q present and not zero, no G27 to G30 while a cycle is active |
| state before motion | units, plane, distance mode, work offset set before the first move; the P of G10 L2 and L20 present and an integer in the control's range; an axis word on G92, G52, G53, G33, G33.1 and G10 L10, L11 and L20 ([guide](postcheck-needed-words.md)) | warning, all four; P of L2 from 0 to 500, of L20 from 0 to 9; G92; G53, G33, G33.1 (warning) | work offset (#5220 picks it); P of L2 and L20 from 0 to 9; G92, G52, G53, G33, G33.1, G10 L10 and L11; G53 with G0 or G1 and G10 L20 (warning) | units (Setting 9 picks it) | plane, distance mode (P3402 picks them) |
| tool change | M6 with no T, M6 under comp, G43 after M6 before the first cut | G43 after M6 (warning) | T before M6, no comp | T before M6, G43 after M6 (warning) | not covered |
| spindle at cuts | G86 needs the spindle; G33 and G33.1 need the spindle; feed move in G96 with the spindle stopped | yes (G33, G33.1: own rule only) | yes | not covered | not covered |
| arcs | centre format start and end radius, radius format end point, size given, R with I/J/K, centre words of the plane | radius (warning, 24R manual), end point | radius, end point, size | end point, R with I/J/K, plane words | size given |
| feed | a feed move with F unset or zero, F on each block in G93, a new F after a switch to G94 or G95 | yes | yes | F set, G93 | F set and not zero |
| dwell, offset, speed and tool words | G4 with no time or a negative one, an H of G43 that is negative or not a whole number, G43 with no H, G96 with no S, a negative S or T, M61 with no Q or a negative one | yes, also T above 1000; G43 needs no H | yes; G43 needs no H | G4, G154 or M96 with no P, G43 or G44 with no H, G10 with no L (warnings) | G4 with no P or X (warning) |
| tool numbers | the P of G10 L1, L10 and L11 present and a tool number other than 0, the D of G41 and G42 a tool number; T, H, D and P in the tool table that you list ([guide](postcheck-tool-numbers.md)) | yes, also no D0; no tool table | yes, the tool table with `--limits` | not covered | not covered |
| probe moves | a G38.2 to G38.5 move that has a length, is not in G93, turns no rotary axis and names X, Y or Z; a G31 block with its own F and an axis word | yes, at least 0.01 in (0.254 mm); a rotary turn in G91 only | length only | G31: F and an axis word | not covered |
| machine moves | a G53 move in a mode other than G0 and G1, or with cutter comp on | yes | yes | not covered | not covered |
| cutter compensation | G41 or G42 while it is on, its plane, a change of plane, codes refused while it is on, an arc as the lead-in or lead-out move | yes | yes | yes, but not G41 while it is on (a change of D or side in an arc is checked) | change of plane, codes refused, arcs |
| rotation (G68) | while a G68 rotation in the plane is active: no G27 to G30, no change of the coordinate system (G52 to G59, G54.1, G92), no change of plane, no scaling (G51) or mirror image (G51.1) that starts; no G68 with scaling and cutter comp both on; an absolute first move after the G69 | not covered | not covered | change of plane, scaling | yes |
| words of a block | G5: P and Q, I and J on the first of a series, never one of I and J alone; G5.1: I or J other than zero; both: X and Y only, in G17; G43.2: H or axis words, not both; M66: one input, a wait mode other than 0 with a time Q, and not for an analog input; a K in each block of a G33 or G33.1; a cycle with G0 to G3 in its block | the time Q of M66; K (warning) | yes, except the cycle | not covered | the cycle: G74, G76, G84 and G85 |
| O-word subroutines, branches and loops | each `endsub`, `return`, `else`, end, `break` and `continue` has its block, a label names one block, each block has its end (warning), a subroutine stands above its call, fewer than ten calls inside each other ([guide](postcheck-o-words.md)) | yes (call, ten calls: warning) | yes | not covered | not covered |
| saved modes (M70 to M73) | an M72 has a state that M70 or M73 saved at its call level; the modes that it brings back count from there ([guide](postcheck-saved-state.md)) | the modes; an M72 with no save is listed | yes | not covered | not covered |
| parameters (`#5`, `#<name>`) | a local name has a value where it is read, no value for a read-only name or an INI entry, one name in `EXISTS`, a number from 1 to 5602 ([guide](postcheck-parameters.md)) | a name with no value, read-only names (warning) | yes | not covered | not covered |
| end of the program | M2, M30 or M99, and a second `%` line after a first one ([guide](postcheck-program-end.md)) | end code (warning, own rule) | yes (`%`: warning) | end code (warning, own rule), `%` (warning) | end code |
| soft limits | end points, arc extremes, hole depth and R plane against the travel; spindle and feed maximum | with `--limits` | with `--limits` | with `--limits` | with `--limits` |
| I/O words (M62 to M68) | required words in the same block: P for M62–M65; P or E for M66; E and Q for M67/M68 | M64/M65 P only | yes | not covered | not covered |

A category with no fact for the control is reported as "not covered" in every report, never
checked by a guess. Two own rules have no control fact and are only ever a warning: a feed move with
the spindle stopped, once per tool, not for a tool that has probed (G38, G31), and a program with no
end code on Haas and PathPilot.

I/O findings use the check id `io-words` and cite each code's `requires_word` fact. LinuxCNC
Documentation 2.9.7, pp. 982–984, supports all seven codes; the Tormach Programming 1100MX facts
on p. 21 support M64/M65. A previous block's P, E or Q cannot supply the word. Zero is a value,
so `M64 P0` and `M68 E0 Q0` meet the presence check. Channel ranges, HAL connections and whether
a queued output actually executes are outside this check. M66 selector exclusivity and wait-time
rules are separate from word presence. Expressions and malformed blocks remain listed as not checked.

A block with a word that cannot be read is listed as not checked, with the word: an address with no
number (`X`), two decimal points (`X1..2`), a number with no address (`X1 2`), an address other
than G and M given twice (`X1 X5`), or a comment that is not closed (`X1 (cut Y5`). What it can
change is unknown after it. This also lists a numbered block skip (`/2`). The checker does not call such a line an error, because it has no cited
fact for it on every control.

On Haas and FANUC `;` ends the block, and text after it on the line is read as the next block. On
PathPilot and LinuxCNC it starts a comment.

A block with `/` is read as if it runs (block delete off). With block delete on, the control skips
it, and a state that only this block sets or cancels (`/G69`, `/G10 L2 P1 R0`) is then different.

What it does not follow: macro statements, the inside of O-word branches and loops, and subprogram calls
(reported as "not checked"; what they can change is unknown after them, and no finding rests on
it), the position after a tool change, a change of work offset, G28, G30, G53 or a probe move
(unknown until the next absolute move), and canned cycles in incremental mode. In G18 and G19 the
depth and R of a canned cycle are checked on the drilling axis of the plane (Y, X) for PathPilot and
LinuxCNC. For Haas (no fact) and FANUC (parameter 5101#0 picks the axis) they are listed as not
checked; the travel of the axis words still is. A block with axis or arc words and a G code that
the checker does not know (for example G5, G12, G74, G76) is listed as not checked, and the
position and the motion mode are unknown after it: it is never read as a move of the mode before
it. The same holds when such a code stands alone and its words come in the next block. While a
coordinate transform is active (rotation G68, scaling G51, mirror image G51.1 or G101, polar
coordinates G16, tool centre point control G43.4, G43.5 or G234, and the others in the
[decision](../decisions/663-post-checker.md) [files](../decisions/663-tool-centre-point.md)), each
move is listed as not checked, until the code that cancels it; feed, spindle and cycle words are still checked. The same holds while a
work offset has a rotation (G10 L2 with R, or a write to #5230, #5250 ... #5390), until G10 L2 R0
for that offset. A code that FANUC or Haas refuses in a G68 rotation is listed, not refused, where the
rotation is not certain ([decision](../decisions/663-codes-in-rotation.md)). On FANUC an incremental move in the block of the G69, or along the tool axis only, is listed too ([decision](../decisions/663-rotation-order.md)). A rotation that the control already has before the program starts is not seen. A
subprogram in another file that leaves a transform on is not seen: the call is listed. G43.1 with axis words is an offset on LinuxCNC; on the other controls (no fact) it is listed.
After a rigid tap (G33.1) the position of its axes is unknown. With `--limits`, a
program that sets no G20 or G21 is listed as not checked against the travel. The feed maximum is a
feed per minute: each feed move in G95 (feed per revolution) or G93 (inverse time), or with an F or
a feed mode that is not known, is listed as not checked against it. So is each G33 and G33.1 move,
whose feed comes from the lead and the spindle speed. The spindle maximum is in rpm: an S in G96 (a
surface speed), or after a line that may have changed G96 or G97, is listed as not checked against
it.

PathPilot and LinuxCNC refuse a G53 move when the motion mode is not G0 or G1 (for example after
G80), or while cutter compensation is on: both are errors. Haas and FANUC have no such fact, so a
G53 move in another mode is listed as not checked there. On every control, a G53 move is listed
when the program has set no motion mode, or a line before it (a call, a branch) may have changed
it. A G53, G28 or G30 move is in machine coordinates and is not compared with the travel, which is
in work coordinates; the report does not list these.

A probe move stops where it touches, so the position after it is unknown. The length of the next
absolute probe move is then listed as not checked, unless the axes that are known already make it
long enough. In G91 the words are the length, so it is always checked. On FANUC, G27, G28, G29 and G30
are errors until G80 or another motion code ends the drilling cycle; after a call, or after G74 or G76
(which the checker does not follow), the line is listed. These checks are in
[663-probe-and-cycle-return.md](../decisions/663-probe-and-cycle-return.md).

On PathPilot a probe move must name X, Y or Z, and must not turn A, B or C. In G91 an A, B or C
word other than zero is the turn, so it is an error. In G90 the word is allowed when the axis is
already there; the checker does not follow the rotary position, so such a line is listed as not
checked. See [663-probe-axis-words.md](../decisions/663-probe-axis-words.md).

A spline (G5, G5.1) is checked for its words and its plane only. Its path is not followed: the line is listed as not
checked, and the position after it is unknown. A G5 with no I and J is an error only when it is certain that no G5
came just before it; after a call, a branch or a code that the checker does not follow, it is not reported. See
[663-block-words.md](../decisions/663-block-words.md).

On FANUC 0i-F a G0, G1, G2 or G3 in the block of a G74, G76, G84 or G85 cancels the cycle, so
`G84 G01 X1 Y1 Z-5 R1 F50` is an error: `G84 with G1 in the same block`. The other drilling cycles
have no such fact for this control yet and are not checked. See
[663-fanuc-cycle-group-01.md](../decisions/663-fanuc-cycle-group-01.md).

The codes refused while cutter compensation is on are the work offsets, G28, G30 and a change of the
tool table (G10 L1, L10 and L11, not G10 L2 or L20) on PathPilot and LinuxCNC, also G47 on PathPilot
and G38.2 to G38.5 on LinuxCNC; M0, M1, M2, M30, M96, G31, G35,
G36, G103 and G136 on Haas; and G45 to G48 on FANUC. A FANUC program that ends (M2, M30) with
compensation on gets a warning. G41.1 and G42.1 count as compensation on PathPilot and LinuxCNC
only: on FANUC they are normal direction control. The first move in the plane after G41, G42 or G40
must not be an arc; where the control has no fact for it (a lead-in arc on LinuxCNC), or where it is
not known which move carries out the switch, the arc is listed as not checked. The length of the
lead-in and lead-out is not checked: the tool radius is not in the program. On Haas, an arc block
that changes the D word or the side (G41 to G42) while compensation stays on is an error; where the
active D or side is not known (after a call, or a D with an expression), the block is listed. Each control's checks are
in [663-cutter-comp.md](../decisions/663-cutter-comp.md).

A word that its code needs, and a value that the control refuses, are in
[663-dwell-offset-speed-words.md](../decisions/663-dwell-offset-speed-words.md). Haas G10 also warns when its own block
omits the P entry selector (96-8210, PDF p. 367); selector values are not validated.
Whether a tool is in the tool table is checked on LinuxCNC only, and only when you list your tools:
the table is not in the program. See [tool numbers and the tool table](postcheck-tool-numbers.md).

Each report also says what it checked (feed moves, arcs, radius pairs compared, cycle blocks,
tool changes), so that a clean report shows its coverage.

## The bindings

`crates/camcraft-postcheck/bindings/<control>.json` name, for each rule, the exact ncfacts key,
object, document and page it cites, and the numbers it uses (the arc tolerance). The test
`every_cited_fact_is_in_the_data` checks every citation against `data/ncfacts`, and every
modal-group code against an `in_modal_group` fact of that group. A wrong page fails the test.
A binding also cites what the control does between the rules: whether M6 stops the spindle, which
cycle words stay when the cycle code changes, whether a cycle drills along the axis perpendicular
to the active plane, whether the X of a G4 block is a time, whether G41.1 and
G42.1 are cutter compensation, and whether the axis words of G43.1
are offset values.

## rs274 cross-check

`harness/postcheck-rs274/run.sh <programs-root> <list> <out-dir> <control> [<ssh-host>|-]` runs the
checker and LinuxCNC `rs274` (in its own throwaway container, through `lane/nc-sim-rs274.sh`) on
the same programs and prints, per program, the errors that both found, that only rs274 found,
and that only the checker found. rs274 is GPL: it runs as a separate program only, nothing of it
is linked or copied. The `postcheck_lane` job of `ci.yml` (CamCraftLabs#860 folded it from `postcheck-lane.yml`) runs it over CamCraft's public Tormach and
LinuxCNC goldens; it reports and does not block.

Choose a new `<out-dir>` for each run, for example `out/check-001`. The harness creates its
parent directories, but refuses any existing output path (even an empty directory) before
running either checker. A failed run keeps its partial evidence; retry with a new path.
This prevents a later run from reusing or overwriting an earlier run's reports. Differences
between the tools remain non-blocking; reusing an output path exits with status 2.
The comparator also [refuses blank interpreter evidence](postcheck-blank-interpreter.md)
with status 2 before publishing any comparison.
Agreement requires the block text to identify exactly one source line. If the text is repeated
or absent, the rs274 error is printed as **unlocated** and written to `rs274_unlocated` in
`compare.json`, with a reason (`ambiguous-block` or `block-not-found`), the number of candidate
lines and a preview of the first five. These errors do not suppress any checker findings.
Those findings remain in `postcheck_only`, meaning that no line agreement was established,
including when an unlocated interpreter error might refer to the same line.
`rs274_errors` counts `both`, `rs274_only` and `rs274_unlocated` together. Agreement means that
both tools report an error on that line; it does not establish that they found the same fault.
The location regressions run without Docker:

```sh
python3 -I -m unittest discover -s harness/postcheck-rs274 -p 'test_*.py' -v
```

rs274 does not read Haas or FANUC programs. For these the lane runs the checker alone: the test
`tests/goldens.rs` checks CamCraft's goldens of all four controls, and an error fails the lane. To
run it on a CamCraft checkout:

```sh
CAMCRAFT_GOLDENS=<camcraft>/crates/app/tests/golden/nc \
  cargo test -p camcraft-postcheck --test goldens -- --nocapture
```

Haas G70 bolt-circle I/L presence checks and their limits are described in
[the bolt-circle guide](postcheck-haas-bolt-circle.md).
