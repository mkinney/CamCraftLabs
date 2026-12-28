# Post checker: numbered and named parameters

On LinuxCNC and PathPilot a program can keep values in parameters: `#5` by number, `#<width>` by name.
A name that has no value stops the control in the middle of a job. `camcraft-postcheck` now finds
this before the program runs. CamCraftLabs#663; the decision is in
[663-parameters.md](../decisions/663-parameters.md).

| Reported | LinuxCNC (Documentation 2.9.7) | PathPilot (Tormach pages) |
|---|---|---|
| a local name (`#<width>`) that is read, and no line above gives it a value | error, p. 914 | error, Programming - 1100MX, p. 23 |
| a local name that its own line sets first and then reads (`#<n> = [#<n> + 1]`), with no value above | warning, p. 912 | warning, Programming - 1100MX, p. 23 |
| a value for a read-only name (`#<_metric> = 1`) | error, p. 911 | warning, Macro Programming, pp. 1 and 2 |
| a value for an entry of the INI file (`#<_ini[section]name> = 1`) | warning, p. 918 | not covered |
| `EXISTS` with an expression (`EXISTS[#<n> + 1]`) | error, p. 920 | not covered |
| `EXISTS` with a numbered parameter (`EXISTS[#5]`) | warning, p. 920 | not covered |
| a parameter number below 1 or above 5602 | error, p. 912 | not covered: the pages do not agree about the last number |

How the names are read:

- `#<Wide Cut>` and `#<widecut>` are one name.
- A line reads all its values before it gives new ones: `#<n> = [#<n> + 1]` needs a value for `#<n>` above it.
  `rs274` gives no error for such a line, so it is a warning: the program goes on without the value that it needs.
- A name with no `_` in front belongs to its subroutine or to the main program. A subroutine does not see
  the names of its caller, and its own names are gone when it returns.
- Lines that the control does not come to are not read: below a `return`, an M2 or M30 in the same branch, or a
  `break` or `continue` of its loop. When each branch of an `if` with an `else` ends so, the lines below the
  `endif` are not read either. A call of a subroutine that always ends the program does not come back.
  A `break` with the label of an `if` leaves that `if`: one page of Tormach allows it.
- Each name is reported once in the main program and once in each subroutine, at its first read.

Haas and FANUC have macro variables of another kind: not covered.

## What it does not see

- **Global names** (`#<_width>`) with no value. An earlier program, the MDI line or the machine can set them.
- **Numbered parameters** with no value: the control reads 0.
- **A name that only one branch sets.** It counts as set below the branch.
- **A name in a loop that a line further down in the loop sets.** It can be for the next pass, so it is not reported.
- **A name that the program asks for with `EXISTS`**, in that subroutine or main program.
- **A subroutine that no line that runs calls**: the call is missing, below the end of the program, or in another
  subroutine that is not called. No parameter in it is checked. A remapped code can set its names.
- **`#5602`**: the page of LinuxCNC allows it, and `rs274` refuses it.
- **Too many calls inside each other**: the page of LinuxCNC allows 10, and `rs274` refuses the tenth. The
  [O-word check](postcheck-o-words.md) reports it.
- **An index from an expression** (`#[#5 + 6000]`).
- **The read-only numbers** (`#5420`): the facts do not say which numbers LinuxCNC refuses.
- **On PathPilot**, a read-only name that Tormach's page does not list.

The report lists under "not checked":

- the first line with a parameter below an M word from an expression (`M#1`) or an `M99`, or from a subroutine that is defined inside another one;
- the first line with a parameter below the call of a subroutine that was not read to its end for one of these
  reasons, or that is defined below such an M word: it is not certain that the call comes back;
- the first line with a parameter in the file, when more than 10 calls inside each other end in a subroutine that
  ends the program or that was not read to its end: no parameter is checked then;
- an O-word that cannot be followed: no parameter of the file is checked then, or none from this line on when it is in a subroutine below the end of the program;
- the first `M98`, when a name is read with no value: no fact says which names its subprogram sees.

A name in a loop that is open at such a line is not reported. A subroutine that only lines below it call is not
checked: when no line with a parameter is below it, the report lists the first call there.

Text below the end of the program is not read, except a subroutine there.

The values are not calculated: a line with a parameter is still listed as not evaluated.

## Compare with rs274

```sh
cd harness/postcheck-rs274/parameters
sh ../run.sh . list.txt out/parameters-1 linuxcnc -
```

These are our own programs. `fault-*`: both report the same line as an error; `rs274` can add messages for
the lines after it. `warn-*`: a warning here, and no error in `rs274`. `differ-*`: only `rs274` refuses it.
`rs274` runs there with no INI file, so it does not show what a machine does with an INI entry. It needs
Docker; the `postcheck_lane` job of CI runs it.
