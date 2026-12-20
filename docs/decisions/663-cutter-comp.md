---
issue: 663
summary: "Post checker, cutter compensation: a category of its own (turned on twice, plane, codes refused while it is on, an arc as the lead-in or lead-out move), each rule on a fact of the control itself; on, off or not known, and no finding rests on \"not known\"; a move in Z between the switch and an arc is listed, not refused; the length of the lead-in is not checked (the tool radius is not in the program)"
---

## CamCraftLabs#663 - Post checker: cutter radius compensation

An addition to [663-post-checker.md](663-post-checker.md), whose rules hold here too: each finding cites one fact of the control itself, and a missing fact is never a guess.

### A category of its own: cutter compensation

**Decided.** `comp.rs` checks G40, G41 and G42, and G41.1 and G42.1 where they are compensation. Before, the checker knew that compensation was on only for a canned cycle, an M6 and a G53 move.

| Check | PathPilot | LinuxCNC | Haas NGC | FANUC 0i-F |
|---|---|---|---|---|
| turned on while it is on | error | error | no fact | no fact |
| on in a plane that does not allow it | no fact | error: G19 | error: G18, G19 | no fact |
| change of plane while it is on | listed | listed | error: to G18, G19 | error |
| a code refused while it is on | error: G54 to G59.3, G54.1, G28, G30, G47, G10 L1/L10/L11 | error: G54 to G59.3, G28, G30, G38.2 to G38.5, G10 L1/L10/L11 | error: M0, M1, M2, M30, M96, G31, G35, G36, G103, G136 | error: G45 to G48; warning: M2, M30 |
| G40, G41 or G42 in G2 or G3 mode, as a start or a cancel | no fact | no fact | no fact | error |
| G41 or G42 again in an arc | error: already on | error: already on | error: a change of side | listed |
| a change of D in an arc | no fact | no fact | error | no fact |
| the first move after G41 or G42 is an arc | warning | listed | error | error |
| the first move after G40 is an arc | error | error | error | error |
| G41.1, G42.1 with no D | no fact | error | no fact | not compensation |

"Listed" is a "not checked" line in the report.

**Why.** A contour with compensation is the usual finishing pass of a 2D part, and these are the faults that a post makes there: a G40 that is missing before the next work offset, or a lead-out arc that comes right after the G40. The control stops in the middle of the job.

**Severity.** PathPilot's warning for an arc as the lead-in cites its post processor guidelines, which are a recommendation. The Haas facts say that the control does not allow the combination, and count as errors like its other "conflicts with" facts. FANUC's fact for M2 and M30 says that a program must end in cancel mode, but also that M2 and M30 enter that mode themselves. It names no alarm, so this is a warning.

**Dropped.** The length of the lead-in and lead-out move against the tool radius: LinuxCNC, PathPilot and Haas have such a fact, but the tool radius is in the control's table, not in the program. A missing D with G41 on Haas: the fact says that the word is needed, but not whether a D from before counts.

**Cost to change.** One rule in the binding.

### On, off, or not known

**Decided.** The state of the compensation is now one of three. After a call, or a branch that may have switched it, it is not known, and no finding rests on it. The next G40, G41 or G42 makes it known again. An arc after a G40 that may have had nothing to cancel is listed.

**Why.** "Off" after a call was good enough while it only kept a finding away. Here it would make one: a G41 after a call would look like a start.

### G41.1 and G42.1 are compensation only where a fact says so

**Decided.** The binding has a field `dynamic_comp` for the fact. LinuxCNC and PathPilot have one. On the other controls the walk does not follow these codes: they do not change the compensation, and a block of theirs with axis or arc words is listed.

**Why.** On FANUC, G40.1, G41.1 and G42.1 are normal direction control, in a modal group of their own. Read as compensation, they made false errors, and G40.1 did not clear them.

### FANUC: G41 or G42 again in an arc mode

**Decided.** It is an error only when compensation was off, so that the code is a start. When it was on, or not known, it is listed.

**Why.** The handbook's alarm speaks of the code being commanded in an arc mode, and its reason is that compensation must start and end in a straight move. The operator's manual lets a program give the code again while compensation is on. The two do not agree.

### Which move carries out the switch

**Decided.** The first move with a word of an axis in the active plane. If a straight move along only the other axis comes between (a retract in Z after the G40), an arc after it is listed, not refused. So is an arc after a G28, G53, cycle or probe move that comes between. A G41 and G40 with no move between switch nothing.

**Why.** The facts say "follows" and "start-up". Only the Haas fact says what a move in Z does (the switch waits for the next X or Y). To refuse such a program on the other controls would be a guess, and so would silence.

### FANUC: the plane codes

**Decided.** A change of plane while compensation is on is an error. The same plane code again (G17 in G17) is listed.

**Why.** The operator's manual speaks of a change of the plane; the handbook's alarm speaks of the code being commanded. The two do not agree on G17 in G17.

### G10 under compensation: only the L words that change the tool table

**Decided.** A `code-under-comp` rule may name L numbers (`"l": [10]`). It then holds only for a block whose L word is one of them. LinuxCNC (pp. 941, 943, 944) and PathPilot (Programming - 1100MX, p. 8) refuse G10 L1, L10 and L11 while compensation is on, so each is an error there, with its own fact. G10 L2 and L20 (work offsets) have no such fact and stay quiet. A G10 with an L word that is not a number is listed as not checked.

**Why.** It was in the list of what the checker can miss. A rule on G10 alone would refuse a G10 L2 that the controls accept.

**Dropped.** A new rule kind for G10 (the refusal is the same as for the other codes; only the L word differs).

**Cost to change.** One rule in the binding.

### Haas: a change of D or side in an arc

**Decided.** A rule `comp-change-in-arc` cites the Haas fact that the D offset and the side cannot change in a circular block (96-8210, PDF p. 252). While compensation stays on, an arc block with a D other than the active one, or with G42 while G41 is on (or the other way), is an error. The same D or side again is no change and stays quiet. The walk now keeps the last G40, G41 or G42 and the last D word; both are not known after a call, a branch or a D with an expression, and then the block is listed. A change in a straight move, or a D in a block of the arc mode with no move, is not this fault. The other three controls have no such fact: a G41 or G42 in an arc stays listed there, as before.

**Why.** It was in the list of what the checker can miss: a post that writes the D of the next tool, or a side change, on the arc of a contour. The control stops in the middle of the pass.

**Dropped.** Refusing every D or G41 and G42 in an arc: the fact speaks of a change, and the same offset again (D1 after D1.0) is none.

**Cost to change.** One rule in the binding.

### What it can miss

- A code that needs compensation off, after a call or a branch that may have left it on: only the call or the branch is listed.
- On FANUC, a G54 to G59 in the start-up block, which the operator's manual says not to command.
- A category that a control covers in part: the table above shows the parts. The report says "not covered" only for a category with no rule at all.
- On Haas, a G40 alone in its block waits for the next X or Y move. An M30 before that move is not reported.
