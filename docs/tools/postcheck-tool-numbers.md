# Post checker: tool numbers and the tool table

`camcraft-postcheck` checks the words that name a tool: T, the H of G43 and G43.2, the D of G41 and
G42, and the P of G10 L1, L10 and L11 (these change the tool table). CamCraftLabs#663; the decision
is in [663-tool-numbers.md](../decisions/663-tool-numbers.md).

## Without a tool table

Some numbers are never a tool. These are errors on every run:

| Block | LinuxCNC | PathPilot |
|---|---|---|
| G10 L1, L10 or L11 with no P, or P0 | pp. 941, 943, 944 | pp. 8, 9 |
| G10 L1, L10 or L11 with a P that is negative or a fraction | the same | the same |
| G41 or G42 with D0 | see tool 0 below | p. 12 |
| G41 or G42 with a D that is negative or a fraction | p. 951 | p. 12 |
| H, D or P above 1000 | no such limit | pp. 8, 9, 12, with p. 22 |
| G43.2 with an H that is negative or a fraction | p. 953 | no fact |

The pages are of the LinuxCNC Documentation 2.9.7 and of the Tormach Knowledge Base, Programming -
1100MX. `G41 D0` on PathPilot rests on that page only; no run on a machine has confirmed it yet.

## With a tool table (LinuxCNC)

The tool table is not in the program, so the checker needs it from you. Give the tools in the
`--limits` file, as numbers and `[first, last]` ranges:

```json
{"units": "mm", "source": "tool.tbl of the mill, 12 December", "tools": [1, 2, [10, 20]]}
```

```sh
cargo run -p camcraft-postcheck --example postcheck -- --control linuxcnc --limits limits.json program.nc
```

On the [page](https://labs.craftydevs.org/postcheck-web/), type them under "Machine limits" as
`1, 2, 10-20`. A T, H, D or P that names a tool outside the list is then an error, for example
`T7: not in the tool table (tool.tbl of the mill, 12 December)`, with the page of the LinuxCNC manual
(T: p. 996, G43: p. 952, G43.2: p. 953, G41 and G42: p. 951, G10: pp. 941, 943, 944).

- **T0, H0 and D0** are allowed with one kind of tool changer (nonrandom) and refused with the other.
  With a tool table that has no tool 0 they are listed as not checked.
- **Without a list** the report says that no tool was looked up (`"tool_table": "not-given"` in JSON).
- **PathPilot, Haas and FANUC** do not use the list (`"tool_table": "no-rule"`), and the report says so
  when you give one. PathPilot mills have 1000 fixed tool offsets, and a T above 1000 is already an
  error, as is an H, D or P above it; Haas and FANUC have no fact that a tool missing from the table stops the program.

## What it does not see

- A word with an expression (`T#1`, `G10 L1 P#2`): the line is listed as not evaluated.
- The arguments of a subprogram call, and the tools that the called program uses.
- The Q of M61, which also names a tool: no fact ties it to the table.
- The values in the table: a tool that is there with a length of 0 passes.

## Compare with rs274

The interpreter lane gives `rs274` a tool table with tools 1 to 1000. To let the checker read the same
table, name the limits file as the sixth argument, after the host (`-` for this computer):

```sh
cd harness/postcheck-rs274/tool-numbers
sh ../run.sh . list.txt out/tools-1 linuxcnc - limits.json
```

That folder holds our own programs: `faults.ngc` has one fault in a block, `clean.ngc` has none.
It needs Docker; the `postcheck_lane` job of CI runs it.
