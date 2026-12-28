# Post checker: O-word subroutines, branches and loops

On LinuxCNC and PathPilot a program can hold subroutines (`o100 sub` ... `o100 endsub`), branches
(`if`, `elseif`, `else`, `endif`) and loops (`while`, `do`, `repeat`). A wrong or missing label stops the
control in the middle of a job. `camcraft-postcheck` now reads this structure. CamCraftLabs#663; the
decision is in [663-o-words.md](../decisions/663-o-words.md).

| Reported | Severity | LinuxCNC Documentation 2.9.7 | Tormach pages |
|---|---|---|---|
| `endsub` or `return` outside a subroutine definition | error | p. 995 | Programming - 1100MX, p. 27 |
| `elseif`, `else` or `endif` with no open `if` of this label | error | p. 995 | Programming - 1100MX, p. 27 |
| `endwhile`, `endrepeat`, `break` or `continue` with no open loop of this label (`break` and `continue`: a `while` or a `do`, not a `repeat` or an `if`) | error | p. 995 | G-Code Looping Subroutines Reference, p. 1 |
| `if`, `while` or `repeat` with the label of an earlier branch or loop, in the same subroutine or in the main program | error | p. 995 | Programming - 1100MX, p. 27 |
| any other block with the label of an earlier one | warning | p. 989 | Programming - 1100MX, p. 25 |
| a block with no end | warning | pp. 990 to 994 | the page of each keyword |
| a call above the definition of its subroutine in the same file | error on LinuxCNC, warning on PathPilot | p. 990 | Programming - 1100MX, p. 26 |
| a call of a subroutine that is defined below the M2 or M30 of the main program | warning | p. 990 | Programming - 1100MX, p. 26 |
| ten calls inside each other, or a subroutine that always calls itself | error on LinuxCNC, warning on PathPilot | p. 990 | Programming - 1100MX, p. 26 |

A block with no end is reported at its first line. When the label of the end is wrong, there are two
findings: one at the end that fits nothing, and one at the block that stays open.

`o0100` and `o100` are one label. Capitals and spaces in a name do not count: `o<Peck Hole>` is `o<peckhole>`.

**Ten calls, not eleven.** The pages give 10 as the most. `rs274` refuses the tenth call, so nine are what a
program can use. The finding is at the call that is too deep. A call of a subroutine in another file counts.

Haas and FANUC have no O-words of this kind (there `O` is a program number): not covered.

## What it does not see

- **Whether the line runs.** An `o5 endif` too many inside a subroutine that nothing calls is an error here,
  and the control may never come to it.
- **A label from an expression** (`o[#1] if`), or another word on the line of a keyword (`o1 endif M5`): the
  structure is not certain then, and nothing about O-words is reported for the whole file. The report says so
  under "not checked", with the line.
- **What stands below a line that may end the program**: an M word from an expression (`M#1`), or an `M99`,
  which jumps to line 1 in a main program. The report names the first O-word below it as not checked.
- On PathPilot, a `break` with the label of an `if`: Tormach's pages do not agree about it.
- Blocks that cross (`o1 if`, `o2 while`, `o1 endif`, `o2 endwhile`), and a subroutine that is defined inside another one.
- A second `else`, or an `elseif` after the `else`, in one `if`.
- A subroutine that calls one defined further down (`o1 sub`, `o2 call`, `o1 endsub`, `o1 call`, `o2 sub`).
- What stands below an M2 or M30 of the main program (also one with an assignment in its line, `M30 #1=1`) or below the second `%` line. A subroutine there is
  only looked up for the calls above it, and text there changes nothing.
- A subroutine in a file of its own.
- **How deep a call is that may not run**: one in a branch or a loop, or below a `return`, an M2 or an M30 that
  a branch can reach. A subroutine that calls itself until a count is 0 is therefore not checked. The same goes
  for a call of a label with two definitions, or of a label from an expression.

The words inside a branch or a loop are still listed as not checked.

## Compare with rs274

```sh
cd harness/postcheck-rs274/o-words
sh ../run.sh . list.txt out/o-words-1 linuxcnc -
```

These are our own programs: each `fault-*` has one error, the others have none. One fault
can give more than one message in `rs274`, because it goes on after the first. A call above its definition is
reported at the call here, and at the definition by `rs274`. It needs Docker; the
`postcheck_lane` job of CI runs it.
