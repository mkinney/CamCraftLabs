## CamCraftLabs#663 - Post checker: cutter radius compensation

An addition to [663-post-checker.md](663-post-checker.md), whose rules hold here too: each finding cites one fact of the control itself, and a missing fact is never a guess.

### A category of its own: cutter compensation

**Decided.** `comp.rs` checks G40, G41, G42 (and G41.1, G42.1). Before, the checker knew that compensation was on only for a canned cycle, an M6 and a G53 move.

| Check | PathPilot | LinuxCNC | Haas NGC | FANUC 0i-F |
|---|---|---|---|---|
| turned on while it is on | error | error | no fact | no fact |
| on in a plane that does not allow it | no fact | error: G19 | error: G18, G19 | no fact |
| change of plane while it is on | listed | listed | error: to G18, G19 | error |
| a code refused while it is on | error: G54 to G59.3, G54.1, G28, G30 | error: G54 to G59.3, G28, G30, G38.2 to G38.5 | error: M0, M1, M2, M30, G31, G103 | no fact |
| G40, G41 or G42 in G2 or G3 mode | no fact | no fact | no fact | error |
| the first move after G41 or G42 is an arc | warning | listed | error | error |
| the first move after G40 is an arc | error | error | error | error |
| G41.1, G42.1 with no D | no fact | error | no fact | no fact |

"Listed" is a "not checked" line in the report.

**Why.** A contour with compensation is the usual finishing pass of a 2D part, and these are the faults that a post makes there: a G40 that is missing before the next work offset, or a lead-out arc that comes right after the G40. The control stops in the middle of the job.

**Severity.** PathPilot's warning for an arc as the lead-in cites its post processor guidelines, which are a recommendation. The Haas facts say that the control does not allow the combination, and count as errors like its other "conflicts with" facts.

**Dropped.** The length of the lead-in and lead-out move against the tool radius: LinuxCNC, PathPilot and Haas have such a fact, but the tool radius is in the control's table, not in the program. A missing D with G41 on Haas: the fact says that the word is needed, but not whether a D from before counts.

**Cost to change.** One rule in the binding.

### On, off, or not known

**Decided.** The state of the compensation is now one of three. After a call, or a branch that may have switched it, it is not known, and no finding rests on it. The next G40, G41 or G42 makes it known again. An arc after a G40 that may have had nothing to cancel is listed.

**Why.** "Off" after a call was good enough while it only kept a finding away. Here it would make one: a G41 after a call would look like a start.

### Which move carries out the switch

**Decided.** The first move with a word of an axis in the active plane. If a straight move along only the other axis comes between (a retract in Z after the G40), an arc after it is listed, not refused. So is an arc after a G28, G53, cycle or probe move that comes between. A G41 and G40 with no move between switch nothing.

**Why.** The facts say "follows" and "start-up". Only the Haas fact says what a move in Z does (the switch waits for the next X or Y). To refuse such a program on the other controls would be a guess, and so would silence.

### FANUC: the plane codes

**Decided.** A change of plane while compensation is on is an error. The same plane code again (G17 in G17) is listed.

**Why.** The operator's manual speaks of a change of the plane; the handbook's alarm speaks of the code being commanded. The two do not agree on G17 in G17.

### What it can miss

- A code that needs compensation off, after a call or a branch that may have left it on: only the call or the branch is listed.
- A G10 that changes the tool table while compensation is on (LinuxCNC and PathPilot refuse L1, L10 and L11): the rule has no test of the L word.
- A category that a control covers in part: the table above shows the parts. The report says "not covered" only for a category with no rule at all.
- On Haas, a G40 alone in its block waits for the next X or Y move. An M30 before that move is not reported.
