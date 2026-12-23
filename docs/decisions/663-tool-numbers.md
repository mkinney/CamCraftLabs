---
issue: 663
summary: "Post checker: a G10 L1, L10 or L11 whose P is missing, 0 or no tool number is an error on LinuxCNC and PathPilot, and G41 or G42 D0 on PathPilot; with an optional list of the tools in the machine's tool table, a T, H, D or P outside it is an error on LinuxCNC; tool 0 is listed, because it depends on the tool changer; PathPilot, Haas and FANUC do not read the list"
---

## CamCraftLabs#663 - Post checker: tool numbers and the tool table

**Decided.** A new rule kind, `tool-number`, for the words that name a tool, in a new category "tool numbers". Each rule says for which codes (and L words) it holds, whether the word is needed, what 0 means, whether a negative number or a fraction is refused, and whether the tool must be in the tool table. All are errors: each cited fact is an `alarm_if`. Guide: [postcheck-tool-numbers.md](../tools/postcheck-tool-numbers.md).

| Word | LinuxCNC Documentation 2.9.7 | Tormach Knowledge Base, Programming - 1100MX |
|---|---|---|
| T | not in the table (p. 996) | no such fact |
| H of G43, G43.2 | not in the table (pp. 952, 953) | above 1000 (p. 12) |
| D of G41, G42 | not 0 and not a tool (p. 951) | 0, above 1000 or not a tool number (p. 12) |
| P of G10 L1, L10, L11 | missing, 0 or not in the table (pp. 941, 943, 944) | missing, 0, above 1000 or not a tool number (pp. 8, 9) |

**Why.** The facts were in `data/ncfacts` and no rule used them. A `G10 L1 P0` passed, and a T that the machine does not have was not checked and not mentioned.

**The table comes from the user.** It is a field `tools` of the machine limits: numbers and ranges, with the `source` that the finding repeats. The table is on the machine, not in the program, so without the list no tool is looked up, and the report says so (`tool_table`: `checked`, `not-given` or `no-rule`). An empty list, or a range that ends before it starts, is an input error.

**Tool 0.** On LinuxCNC T0, H0 and D0 mean different things on a random and on a nonrandom tool changer (pp. 996, 952, 950). Which kind the machine has is not known, so with a table that has no tool 0 the block is listed as not checked. It is not an error: `T0 M6` to empty the spindle is common.

**PathPilot does not read the list.** Its facts speak of an "invalid tool number", and its mills have 1000 fixed tool offsets (Post Processor Guidelines, p. 1). No fact says that a tool the user has not set up stops the program, so an error would be a guess.

**1000 on PathPilot.** The facts refuse an H, D or P that is not a valid tool number, and give 0 to 1000 as the valid numbers (T, p. 22). The findings cite the page that refuses the word.

**`G41 D0` on PathPilot** follows the fact, as nc-sim does (`NS-COMP-D`). `rs274` accepts it ([nc-sim.md](../nc-sim.md)), and program 06 of the 770MX run set (CamCraftLabs#99) is there to settle it. If the machine accepts it, the fact and this rule change together.

**Dropped.** Reading a `tool.tbl` file: a list works for every source of the tools, and the page has one field for it. Checking against 1 to 1000 when no list is given: it would look like a check of the user's table. Haas and FANUC: the Haas facts give a range for the P of G10 (1 to 200), but not that the control refuses the block.

**What it can miss.** An expression, the arguments of a call, and the tools of a called program. A tool that is in the table with wrong values. The Q of M61: no fact ties it to the table.

**rs274.** `harness/postcheck-rs274/run.sh` takes a limits file as an optional sixth argument, so that the checker and rs274 read the same table. rs274 stays an external program in its own container.

**Cost to change.** One rule file for each control and one module. A new field of `Limits` and one of `Report`: at fold-in, both are additions.
