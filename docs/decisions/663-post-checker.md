---
issue: 663
summary: "Post checker `camcraft-postcheck`: a stateful walk in Rust with per-control JSON bindings whose every citation (key, object, source, page) a test checks against `data/ncfacts`; no fact means \"not covered\", never a borrowed or guessed rule; errors for alarms and setting-dependent state, warnings for recommendations and PathPilot's 24R arc tolerance; one own rule (feed with the spindle stopped, warning, not for probes); soft limits only from user-given limits; rs274 as an external program through `lane/nc-sim-rs274.sh`, non-blocking lane over public goldens; fold-in plan with no new dependency"
---

## CamCraftLabs#663 - Post checker: posted G-code against cited control facts, with an rs274 cross-check

Piece 2 of CamCraftLabs#662. Use and coverage: [docs/tools/postcheck.md](../tools/postcheck.md).

### A new fold-in crate, beside camcraft-nclint and nc-sim

**Decided.** `crates/camcraft-postcheck`: a library that walks a program with a modal state (units, plane, distance and arc-centre modes, feed mode, work offset, cutter and length compensation, tool, spindle, coolant, canned-cycle Z/R/Q/P and position) and checks it at the points where a control refuses a program or depends on a machine setting. It reuses the tokenizer of `camcraft-nclint` and the loader of `camcraft-ncfacts`, both fold-in crates already.

**Why.** `camcraft-nclint` checks words of one block (required words, ranges, decimal points); it does not follow position, so it cannot check an arc's radii, a cycle's R against Z kept from an earlier block, or a G43 missing after a tool change. `nc-sim` follows state, but it is a Labs pilot that depends on Labs-only crates (`nc-lint`, `findings`) and `toml`, and leaves out exactly some of the checks asked for here (the arc radius, cycles with sticky Z/R, state before the first move, the tool-change order). A crate that needs nothing new folds into CamCraft as it is.

**Dropped.** Adding the checks to `camcraft-nclint` (its rule model is one block at a time; stateful checks would change its engine and its seven rule sets). Extending `nc-sim` (it would have to drop three dependencies first, and it is a simulator with a machine model, not a post check). Loading `data/ncfacts` at run time (where CamCraft keeps the data is still an open question of [fold-in.md](../fold-in.md), question 2).

**Cost to change.** Low. 15 modules, each under 400 lines; the public API is `Binding`, `Limits`, `check`, `verify` and the report types.

### Checks are code, citations are data, and a test ties each citation to the data

**Decided.** Each check kind is Rust code. Which kinds run for a control, with which codes, words, tolerance and severity, and which fact each one cites, is a JSON binding per control in the crate (`bindings/<control>.json`). A citation is the full ncfacts key plus object, source and page. `verify(&Binding, &FactSet)` returns every citation that does not match one fact of the control exactly, and every modal-group code that has no `in_modal_group` fact naming that group; the test `every_cited_fact_is_in_the_data` runs it on all four bindings against `data/ncfacts`.

**Why.** A post check that cites a page must cite the page the fact is on, and a citation copied by hand can drift. The binding keeps the library free of the fact data at run time, and the test catches a drift in CI. Modal groups are verified code by code because the group lists are the one place where the binding holds more than a citation.

**Dropped.** Deriving rules from the facts at run time (the predicates are free text, e.g. `alarm_if` "drilling-axis depth missing on new cycle or R < depth"; a parser of that text would be a guess). Rules as generic data, like nclint (state checks need code; the generic kinds would be one kind per check anyway).

**Cost to change.** A new control is a new JSON file and one line in `Binding::builtin`. A new check kind is a variant of `Rule` and its code.

### A missing fact means "not covered", never a guess

**Decided.** A category with no rule for the control appears as "not covered" in every report. Facts are used for the control they belong to only: a LinuxCNC alarm is not cited for PathPilot, even though PathPilot is built on LinuxCNC. Where the data lacks a fact, the check does not run for that control. Gaps found while binding, for a later ncfacts change: PathPilot's group-1 facts do not list G73 and G83, and its coolant group would wrongly make M7 with M8 a conflict, so neither is bound; LinuxCNC has no group facts for motion and plane; FANUC has no block rule for modal groups (and keeps the last code of a group), no fact for the tool-change order and none for the spindle; Haas has no rule facts for the tool-change order or for the spindle at a cycle.

**Why.** CamCraft's Prime Directive: a check that guesses can pass a bad program or block a good one, and neither is visible. "Not covered" is visible.

**Dropped.** Borrowing LinuxCNC facts for PathPilot (the two differ in places, e.g. PathPilot's 24R manual gives a tighter arc tolerance), and general rules from RS-274/NGC alone (the brief asks for cited control facts).

**Cost to change.** Adding a fact to ncfacts and a rule to the binding.

### Severity

**Decided.** `error` where the fact says the control raises an alarm, or where the program depends on a state that a parameter or setting picks (LinuxCNC #5220 for the work offset, Haas Setting 9 for units, FANUC P3402 for plane and distance mode). `warning` where the fact is a recommendation (PathPilot: G43 H on the M6 block), where the fact only says that defaults load at power-on (PathPilot's modal-groups note, for state before motion), and for PathPilot's arc radius: its number (0.0002 in, 0.002 mm) comes from the 24R router manual's centre-format alarm, and the mill pages in the data give no number. A finding against the user's machine limits is an error. The one own rule is a warning.

**Why.** An error should mean "this program will stop or run differently on another machine", with a page that says so. A recommendation or a number from a sibling machine's manual is worth seeing but not worth blocking a program.

**Dropped.** All warnings (then the checker blocks nothing) and all errors (a recommendation would block a correct program).

**Cost to change.** One field per rule in the binding.

### One own rule: a feed move with the spindle stopped

**Decided.** Outside the facts, the checker reports a feed move with the spindle stopped, as a warning, once per tool, and not for a tool that has made a probe move (G38.x, or the skip function G31) since its change. The citation says "own rule, no control fact".

**Why.** The brief asks for spindle state at cuts, and the facts cover only G86 and G96. A tool fed into stock with the spindle stopped breaks, and no control here alarms on it, so it is the case a post check should see. Probe moves are the expected exception: on the CamCraft goldens and the test parts every hit before the probe exemption was a probe.

**Dropped.** Leaving it out (the brief asks for it), and an error (no fact; a drag tool or a probe is correct).

**Cost to change.** Remove the call in `steps.rs`.

### What a control does between the rules is cited too, or is not known

**Decided.** Five behaviours change what later checks see, so the binding cites a fact for each, and `verify` checks those citations like the others.

- `tool_change_stops_spindle`: LinuxCNC (p. 606; an INI option can turn it off, so the program depends on a setting) and Haas (96-8210, p. 471). After M6 the spindle counts as stopped. PathPilot and FANUC have no such fact for every tool change. There the state is "not started since the change": the own warning reports it, and G86 or G96, whose error cites a fact, is listed as not checked.
- `cycle_words_kept`: the words that stay when a different cycle code follows. PathPilot keeps R (p. 15), Haas keeps P (p. 463), FANUC keeps all cycle data until it is changed or cancelled (B-64694EN-2, p. 39). Every other word belongs to its own cycle, so G81 and then G83 with no Z is an error where the control needs Z on a new cycle.
- `cycle_follows_plane`: LinuxCNC (p. 962) and PathPilot (p. 16) drill along the axis perpendicular to the active plane, so the depth word is Z in G17, Y in G18 and X in G19. R, the travel points and the position after the cycle use the same axis. Haas has no such fact, and on FANUC parameter 5101#0 picks between Z and the axis of the plane (B-64697EN, p. 292). On those two the depth and R of a cycle in G18 or G19 are listed as not checked, and the position after it is unknown. The same holds on every control for a cycle in a plane that is not known. A depth or R kept from before a change of drilling axis in one cycle run is not used, and is listed.
- `dwell_takes_x`: FANUC G04 takes its time in P or X (D74F-0210, p. 139), so that X is not a move. On the other controls an axis word beside G4 stays a move, as RS-274/NGC reads it.
- `length_offset_takes_axes`: LinuxCNC (p. 952) reads the axis words of G43.1 as offset values. The other controls have no such fact, so a G43.1 block with axis words is listed as not checked there. On LinuxCNC, one that also has a motion code is listed too.

**Why.** Each of these passed a bad program, or failed a good one, when the walk assumed one answer for all controls.

**Dropped.** Treating M6 as a spindle stop everywhere (an error on PathPilot would then rest on a guess). Reading every cycle as a Z cycle (it passed a G18 cycle with no depth and refused a correct one).

**Cost to change.** One field in the binding.

### A G code that the walk does not know is never read as the mode before it

**Decided.** The walk has a list of the codes that leave the axis words of their block to the active motion mode (`reads_axes_in_active_mode`). A block with axis or arc words and a G code outside that list, the motion codes and the codes with their own step (G10, G28, G30, G31, G52, G92, G43.1) is listed as not checked. After it the position, the cycle words and (unless the block names a motion code) the motion mode are unknown. G74 and G76 are such codes: they are a left-hand tap and a fine boring cycle on Haas and FANUC, and lathe cycles on LinuxCNC.

G33 and G33.1 are motion codes of the walk. They count as a checked move and run the spindle, length-offset and travel checks, with no F needed. On LinuxCNC a stopped spindle is a cited error (pp. 947, 948); the mill facts of PathPilot do not state that alarm (its fact is for the lathe), so there the own warning reports it. After G33.1 the position of its axes is unknown, because the tap reverses out.

Such a code can also stand alone in its block, with its words in the next one (G76 is modal on Haas, 96-8210 p. 353). So it makes the motion mode unknown there too, and the next block is listed as "axis words with no known motion mode". The exceptions (`is_setting`) are codes that are never a motion mode: the coordinate transforms, G43.1, G103 and G187.

**Why.** Read in the mode before it, a G33.1 with no M3 passed as a rapid, and a correct G33.1 or G43.1 after G80 was refused.

**Dropped.** A list of the codes that are *not* followed: a code missing from it would pass a bad program, and a code missing from the list above only adds a "not checked" line. (A coordinate transform is different: see the next section.) Following G74 and G76 as cycles on Haas and FANUC: that needs its own cited rules.

**Cost to change.** One number in the list, or a new step in `run.rs`.

### While a coordinate transform is active, no position is checked

**Decided.** `transform.rs` keeps which transforms are active. Each one is kept on its own and ends with its own cancel only:

| Transform | Starts | Cancels |
|---|---|---|
| polar coordinates | G16 | G15 |
| scaling | G51 | G50 |
| mirror image, for each axis | G51.1, G101 | G50.1, G100: the axes named, or all when none is named |
| rotation, tilted plane | G68, G68.1 to G68.4 | G69 |
| tilted plane (Haas) | G268 | G269 |
| dynamic work offset (Haas) | G254 | G255 |
| polar interpolation | G12.1, G112 | G13.1, G113 |
| lathe diameter mode | G7 | G8 |
| cylinder mapping | G7.1, G107 | not followed: active to the end of the program |
| rotation kept in a work offset | G10 L2 or L20 with an R that is not 0; a write to #5230, #5250 ... #5390 | G10 L2 R0 for the same offset |

While one is active, each move is listed as not checked with the code that is active, and no position is known. After the cancel the position is unknown until an absolute move sets it. The checks that need no position still run: feed, spindle, length offset after a change, and the words of a canned cycle.

**The rotation of a work offset** (LinuxCNC pp. 942, 955; PathPilot G10 L2, p. 8, and its parameters, p. 20) is kept for each offset G54 to G59.3. A rotated offset may be the active one or become it later, so moves are listed while *any* offset has a rotation, also when the active one has none. P0 is the active offset. Where the offset is not known (a P with an expression, P10 and more, P0 after G54.1 or G59, which can have a P word, or with no offset set), nothing ends its rotation. L20 with R0 does not end one: PathPilot has a fact for the R of L20 (post processor guidelines, p. 2), LinuxCNC has one for L2 only, and listing the moves is the safe answer on both. A write to a parameter whose number is computed (`#[5220 + #1]`) may be a rotation and counts as one, on every control. The R of the other L numbers is a tool value and is no rotation.

After a line that can do anything (a call, a GOTO target, a G code with an expression), a transform that the program uses anywhere may be active, and its moves are listed until the cancel. One that the program never uses counts as off there.

**Why.** A transform changes what all later axis words mean. With only its own block listed, `G68 X0 Y0 R90` and then `X8` passed a Y limit of 5, and the angle of a G16 block was refused as a Y position.

The codes are from the ncfacts of the four controls, except G68.1, G68.3 and G68.4. Those three have no fact there, and count as rotations so that they cannot pass.

**What it can miss.** A called subprogram in another file that leaves its own transform on: only the call is listed. A rotation that the work offset already has in the control before the program starts: it is not in the program. A transform code that is not in the table: only its own block is listed, when it has axis or arc words.

**Dropped.** Computing the transformed points: scaling and rotation depend on settings and on the order of the codes, and each control needs its own cited rules. Making every transform possible after each call: then nothing after a call would be checked in a program that has no transform at all. A table for each control: a code with this meaning on one control only (G112 is a work offset on Haas) costs "not checked" lines on the others, never a pass.

**Cost to change.** One line in the table of `transform.rs`.

### A block with a word that cannot be read is listed, and nothing is known after it

**Decided.** `unread.rs` lists a block as not checked when it has an address with no number, a number with two decimal points, a number with no address letter, an address other than G and M given twice, or a comment that is not closed. No other check runs on the block, and everything is unknown after it. If the word is a G, every transform may be active. A block with only a tape mark or a program number (`% (name)`, `:1234`, `%O1234`, also after a byte order mark) is listed too, but changes no state.

**The text of a comment that is not closed** may be words to the control: no fact says what any of the four does with it. A transform, a rotation or a GOTO in it counts as used by the program, and a macro statement with such a comment leaves everything unknown too.

**`;`** ends a block on Haas (Programming Workbook, p. 28) and FANUC (D74F-0210, p. 115, in the note of the fact). Text after it was dropped as a comment; it is now read as the next block (`semicolon_ends_block` in the binding). On LinuxCNC (p. 925) and PathPilot (Programming - 1100MX, p. 4) it starts a comment. A `;` comment in a Haas or FANUC program is thus listed as not checked.

**Why.** Such a word was dropped or read in part, and the program passed: `G1 X Y1 F10`, and `G0 X1 2`, which LinuxCNC reads as X12 (white space inside a number has no meaning there, p. 909). A broken post can write these.

**Dropped.** An error finding: an error cites a fact, and the four controls do not each have one for these faults. Joining `1 2` to 12 for every control: only LinuxCNC has the fact.

**What it can miss.** The block is listed, but moves after it are checked only as far as the program sets the modes again, as after a call.

**Cost to change.** One function in `unread.rs`.

### State before motion: a machine move defers the check

**Decided.** A move in machine coordinates (G53, G28, G30) needs the units only. Plane, distance mode and work offset stay due until the first move in work coordinates. A safe retract at the start of a program must not hide a missing G54.

### A G53 move that the control refuses is an error

**Decided.** `machine_move.rs` checks each G53 block with an axis word. On LinuxCNC (p. 954) and PathPilot (Programming - 1100MX, p. 13) two rules cite an alarm: the motion mode is not G0 or G1 (`machine-move-mode`), and cutter compensation is on (`machine-move-under-comp`). Haas and FANUC have no fact for either, so their category "machine moves" is "not covered", and a G53 move in another mode is listed as not checked. On every control a G53 move with a mode that is not set, or not known, is listed. After a G53 move outside G0 and G1 no position is known.

**Why.** `G80` and then `G53 Z0`, with the G0 forgotten, is a likely post fault, and it passed with an empty report.

**Dropped.** Reading an unset mode as a refusal: no fact bound here says which mode these controls start in.

**What it can miss.** A G53 move on Haas or FANUC with cutter compensation on gets no line; the category shows as not covered. The travel of a G53, G28 or G30 move is not compared with the limits, which are in work coordinates.

**Cost to change.** One rule in the binding.

### The words of every block in a cycle run

**Decided.** `cycle_words.rs` checks each block while the motion mode is a canned cycle and the block has a cycle code or an axis word (X, Y, Z, A, B, C, U, V, W); a dwell block (G4) is not a cycle block. Four rules cite an alarm of the canned-cycle facts: a repeat count L that is not a positive integer (`cycle-repeat-count`: LinuxCNC p. 963, PathPilot Programming - 1100MX p. 16), a negative dwell P in G82, G86, G88 or G89 (`cycle-dwell-negative`: the same pages), an A, B or C word (`cycle-rotary-axis`: LinuxCNC p. 963) and X, Y or Z words with U, V or W words in one block (`cycle-mixed-axes`: LinuxCNC p. 963). A block that has only a rotary word in the run counts: it would move that axis in a cycle.

**Why.** These facts were in `data/ncfacts` and no rule used them. `L0` from a post that writes a repeat count of zero, or a dwell computed below zero, passed with an empty report.

**Dropped.** The rotary rule for PathPilot: its own facts list A among the words of the cycles (p. 15, p. 18) and also say that rotary motion in a cycle is an alarm (p. 16). With two facts that disagree, the check does not run there. A dwell rule for every cycle: the fact speaks of the P that a cycle needs, and G81, G73 and G83 take none (G84 takes it as an option).

**What it can miss.** A negative P in G84. Haas and FANUC: their facts have no alarm for L (FANUC repeats with K) or for P, so nothing is reported there.

**Cost to change.** One rule in the binding.

### What the walk does not follow

**Decided.** Macro statements and the blocks inside O-word `if`, `while`, `do` and `repeat` are skipped and listed as "not checked" (a conditional `M2` inside a probing branch must not end the program for the rest of the walk). What such a line can change is *unknown* after it, which is not the same as *not set*. No finding rests on an unknown value.

- Words with an expression (`G1 X#1 F100`): the codes count, the axes are unknown.
- A line in a branch or loop: each value that it would change is unknown.
- A call (`o<x> call`, M97, M98, G65, G66), a block that a GOTO can reach, and a statement that the checker does not know: everything is unknown. If the first move comes after one of these, the report says that its state is not known.
- An O-word subroutine definition does not run where it stands: its body is checked from an unknown state, and the program goes on with the state from before it.
- An assignment to a parameter of 1000 or more, or to an indirect one, can move a work offset: the position is unknown.

The position is also unknown after a change of work offset (G54 to G59.3), a tool change, G92.1 to G92.3 and, for Z, G43 and G49. After G28, G30, G53, G92, G10 and a probe move the position of the axes concerned is unknown until an absolute move sets it; an arc from an unknown position is not checked and is listed. Canned cycles in incremental mode are checked for their words but not followed. An unset plane is read as XY for arcs (the facts give G17 as the power-on default for LinuxCNC and Haas), and the plane item of "state before motion" reports it where a fact makes it a setting.

**Why.** A check on a position the checker does not know is a guess.

**Dropped.** Evaluating expressions and calls (that is an interpreter, and the parameters are on the machine).

**Cost to change.** `known.rs` holds what is forgotten, `flow.rs` how a line is read.

### Soft limits come from the user, in work coordinates

**Decided.** `Limits` (JSON) gives the travel of X, Y and Z in the work coordinates of one job, the spindle maximum and the feed maximum, with a `source` that every finding repeats. The checker has no machine numbers of its own. The test-part run did not use limits: no sourced travel in work coordinates exists for those jobs.

A program that sets no units, or whose units are not known, has no travel or feed check; the report lists that as not checked.

The feed maximum is a feed per minute. In G95 the F is a feed per revolution and in G93 an inverse time, so each feed move there is listed as not checked against the maximum; so is one whose F or feed mode is not known. The check runs on lines, arcs, cycles, probe moves and G53 moves in G1. A spindle-synchronized move (G33, G33.1) has no F to compare: the lead and the spindle speed give its feed, so it is listed as not checked against the maximum too. The rate of a G95 or synchronized move is not computed: it depends on the spindle speed that the machine really has (override, G96, a speed from before the program).

The spindle maximum is in rpm. In G96 the S is a surface speed, so each block with an S there is listed as not checked against it; so is one where a line before it may have changed G96 or G97. Before the program sets either, S counts as rpm.

**Why.** Machine travel is in machine coordinates, a program is in work coordinates, and the work offset is not in the program. Only the user knows both.

**Dropped.** Taking travel from a machine file (nc-sim's 770MX file) and checking the span of the program as nc-sim does (a span check cannot say which move is out).

### rs274 runs as an external program, non-blocking

**Decided.** `harness/postcheck-rs274/` runs the checker and LinuxCNC `rs274` (GPL) on the same programs and compares the errors by line (rs274 names the block text; the harness finds its lines). rs274 runs in a throwaway Debian container through the existing `lane/nc-sim-rs274.sh`, unchanged. The comparison is standard-library Python, like the other Labs harnesses, and stays in Labs. `postcheck-lane.yml` runs it over CamCraft's public Tormach and LinuxCNC goldens on pull requests that touch the crate or the harness, and by hand; it reports and never fails on a difference. The owner's private test parts are run locally only, never in CI.

**Why.** The GPL boundary of AGENTS.md, and the same method as the nc-sim and nc-lint lanes. Non-blocking until its differences have been read: of 129 rs274 complaints in the nc-lint pilot, 127 were dialect noise (CamCraftLabs#1).

**Dropped.** A third copy of the container script. A Rust comparison inside the crate (the crate would then know rs274's output format, which is harness, not library).

**Cost to change.** Making the lane blocking needs a reviewed noise list, as nc-lint has.

### Fold-in plan

**Target.** CamCraft `crates/camcraft-postcheck`, CamCraft test tooling: a test-only consumer of the posts, like `camcraft-nclint`. It folds in after (or with) `camcraft-nclint` and `camcraft-ncfacts` ([fold-in.md](../fold-in.md)), which it depends on. The example consumer `tests/goldens.rs` checks each post's goldens with its control (Tormach, LinuxCNC, Haas, FANUC) at `../app/tests/golden/nc` and seeds one fault; it skips in Labs unless `CAMCRAFT_GOLDENS` names a goldens directory.

**Dependencies.** `camcraft-nclint` and `camcraft-ncfacts` (path; fold-in crates), `serde`, `serde_json`, `thiserror` (all in CamCraft's `[workspace.dependencies]`). No new third-party dependency; the lock gains only the crate itself. `camcraft-ncfacts` is used by `verify` only; the binding test needs `data/ncfacts` and skips without it, so where CamCraft keeps the data (fold-in.md question 2) does not block the fold-in. The example, the harness and the lane stay in Labs.

**Steps.** Copy the directory; add it to `members`; `version.workspace = true` if CamCraft wants one version; run the gate; copy this file to `docs/decisions/<issue>-post-checker.md` with the CamCraft heading above this one.

**Draft CamCraft issue.**

> **Fold in camcraft-postcheck from CamCraftLabs#663**
>
> A test-only crate that checks posted programs against cited facts of their control (Tormach PathPilot, LinuxCNC, Haas NGC mill, FANUC 0i-F): modal-group conflicts, canned-cycle words and peck rules, state set before the first move, tool-change order, spindle at G86/G96, arc radius and format, feed set, and soft limits from given machine limits. Each finding cites the manual and page through ncfacts. Its consumer test checks every post's goldens with its control and seeds a fault.
>
> Depends on the fold-in of `camcraft-nclint` and `camcraft-ncfacts`. No new third-party dependency (`serde`, `serde_json`, `thiserror`). Decisions: `docs/decisions/663-post-checker.md` (Labs). For the maintainer: whether the goldens test should be part of the quick gate, and whether a post's golden that fails it blocks the post change (proposed: yes, errors only).
>
> Links back to CamCraftLabs#663 and CamCraftLabs#662.
