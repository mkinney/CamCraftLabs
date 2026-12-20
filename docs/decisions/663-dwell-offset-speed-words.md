---
issue: 663
summary: "Post checker: a missing, negative or fractional word of G4, G43, G96, S and T is refused where a fact of the control names an alarm (LinuxCNC, PathPilot); a missing word where the fact only says that the code needs it is a warning (Haas G4 P, G43 and G44 H; FANUC G4 P or X)"
---

## CamCraftLabs#663 - Post checker: dwell, offset, speed and tool words

**Decided.** One rule kind, `word` (`crates/camcraft-postcheck/src/words.rs`), says that a code needs a word in its block, or which values the control takes for a word. The bindings use it for these facts of `data/ncfacts`:

| Word | Refused | LinuxCNC | PathPilot | Haas NGC | FANUC 0i-F |
|---|---|---|---|---|---|
| P of G4 | missing | error, p. 937 | error, 1100MX p. 8 | warning, 96-8210 p. 366 | warning when P and X are both missing, D74F-0210 p. 139 |
| P of G4 | negative | error, p. 937 | error, p. 8 | no fact | no fact |
| H of G43 | negative or not a whole number | error, p. 952 | error, p. 12 | no fact | no fact |
| H of G43, G44 | missing | allowed: the loaded tool counts | allowed | warning, p. 380 | no rule |
| S of G96 | missing | error, p. 976 | error, p. 15 | no fact | no fact |
| S | negative | error, p. 996 | error, p. 22 | no fact | no fact |
| T | negative | error, p. 996 | error, p. 22; also above 1000 | no fact | no fact |

They are a coverage category of their own, "dwell, offset, speed and tool words". A block with an expression (`G4 P[#1+1]`) is listed as not evaluated, as before. The words of a call (G65, M98) are its arguments and are not checked.

**Why.** These programs passed with an empty report. The facts were in the data and no rule used them.

**Severity.** The Haas and FANUC facts say that the code needs the word. They do not name an alarm. Haas also keeps a P from an earlier block (96-8210, p. 366), so a G04 with no P can have a time. So a missing word is a warning there, and not an error that can refuse a good program. The PathPilot fact for a missing P also says only "needs", but its neighbour on the same page makes a wrong P an alarm, so it is an error.

**Dropped.**
- A rule for the H of FANUC G43: the facts list H as a word that G43 takes, and the need for it is only in their notes.
- "H omitted and no tool is loaded" (LinuxCNC, p. 1006) and "not in the tool table": what is loaded or in the table before the program starts is not in the program.
- The ranges that Haas gives for H, S and T (Programming Workbook, pp. 31, 33): the limits depend on the machine and its age.
- Leaving these to `camcraft-nclint`, which has some of them: the post checker's page and its harness run this crate alone.

**Cost to change.** Low: one rule in a binding. A new limit on a word is a field of `WordRule`.
