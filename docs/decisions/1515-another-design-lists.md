---
issue: 1515
summary: "On another design than the checked one a second design.changed listener takes the long tables of the check off the panel and gives them back; the step into the workspace there writes over the panel and does not clear it"
---

## CamCraftLabs#1515 - A second listener for the long tables of the panel

**Decided.** Both plugins, over what PR #1564 did for the tab Fix of Moldability:

- **A second `design.changed` listener** draws the long tables: All and Pour in Moldability (the entry
  `leave`), Fix, All and Make it in Machinability (the entry `intent`). On another design they have no row of the
  checked one, and back on that one they stand as they were drawn.
- **The step into the workspace on another design** writes over the panel and does not clear it. Then the way
  back is whole after it too. In Moldability it writes the page that the listeners draw there, which does not
  give the reason of an earlier failed check of that design.
- **The step into the workspace on the checked design** gives tables of at most 80 rows back
  (`kept_rows::MOST_ENTERED`); a listener gives longer ones back.
- **New user storage keys** in each plugin: `list_rows` (the tables that a check drew) and `list_counts` (how
  many rows they have); in Moldability also `list_design` (the id of the checked design). A panel of a version
  before has none, and is handled as before.
- **At most 200 rows** of these tables together (`plugin-panel` `kept_rows::MOST`). The Moldability panels of our
  test parts have at most 158 in any language. With more, as after **Show all** on a casting check (up to 357),
  nothing is kept and the panel does what it did before this PR.

**Why.** Findings of one part under the name of another one mislead, and after a step into the workspace the
checked design came back without them. SolidCraft gives each listener 1,000,000 fuel of its own, and our CI allows
half of that; the first listener already uses most of the half. The entries `leave` and `intent` only read, as a
listener must, and Machinability already has 32 entries, the most that SolidCraft takes.

That step runs both parts on the fuel of one, 1,000,000 as well (SolidCraft v0.76.0 `docs/plugins.md`). On macOS
arm64 a run costs some 325,000 more than on Linux ([384](384-listener-fuel-figures.md)), so our CI allows it
650,000 on Linux. The longest kept list takes 613,761 there (Moldability in Ukrainian).

**Dropped.**
- The whole first page at that step over the panel of a check: 802,987 on Linux in Ukrainian, too much for macOS.
- All of it in the one listener: it would go over the half that our CI allows.
- Clearing the panel at the step into the workspace, as before: a cleared row has lost its id and indent, and
  giving them back for every row costs more fuel than writing the texts alone.
- Keeping longer tables. A row costs the listener up to about 1,400 fuel; at 250 rows of the widest texts the way
  back in Machinability took 556,950 (Linux, SolidCraft 0.76.0), over the half.

This replaces two points under "Dropped" in
[1515-window-test-four-mends.md](1515-window-test-four-mends.md): giving All and Pour back, and changing
Machinability.

**Cost to change.** The rules are `src/lists.rs` of each plugin and `plugin-panel` `kept_rows.rs`; the listeners are
one line in each manifest. Another form of the keys needs a new key name, or a reader that takes both.
