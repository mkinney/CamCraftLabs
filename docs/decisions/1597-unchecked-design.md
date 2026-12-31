---
issue: 1597
summary: "A design without a current check shows only that, in every tab of both plugins: each drawing notes the rows it leaves in its design's panel, one shared rule empties them, and a press that needs a check is refused before it runs"
---

## CamCraftLabs#1597 - The panel of a design without a current check

**Decided.** For Moldability and Machinability:

- **One rule**, `plugin-panel` `unchecked.rs`. Each whole drawing notes how many rows it leaves in the panel of its
  design. The page of a design without a current check empties those rows and turns off every button that the page
  does not turn on itself. No list names the buttons.
- **A press is checked too.** A panel press of a button that needs a check runs nothing without a current check of
  the design that is shown, and says so. A call from a script is no press: it works as before.
- **New user storage key** `drawn_rows` in each plugin: for each of the last 32 designs a hash of its id and the
  number of rows of each table. Only `unchecked.rs` reads it.
- **In Moldability the step into the workspace on such a design clears its panel** and draws the page of a design
  without a check. This replaces that point of [1515-another-design-lists.md](1515-another-design-lists.md) for
  Moldability; Machinability still writes over the panel.

**Why.** The panels of two open designs are separate, and the plugins knew only what the last drawing on any design
had left. A button that stayed on from an earlier check changed a part whose panel said "Not checked yet".

That the panels are separate follows from the window trial in SolidCraft 0.77.0
([Moldability](https://github.com/mkinney/CamCraftLabs/issues/1593#issuecomment-8240252452)): a check clears the
panel before it draws, and after the check of a second design the first one still had its own buttons. SolidCraft's
`docs/plugins.md` (v0.77.0) does not say it. So the step into the workspace on one design takes nothing from the
panel of another, which was the reason not to clear it. The rows written over the old ones, with the rule on top,
took 659,012 fuel at that step in Ukrainian, over the 650,000 that our CI allows.

**Dropped.**
- Naming the buttons to turn off: the next new button would be forgotten.
- All of it in the first listener of Moldability: it already uses most of the 500,000 fuel that our CI allows it.
  The second one has room, so on such a design it draws the tab Mold too and turns the buttons off.

**Not changed.** A design that was edited since its own check keeps its list readable under "The design has changed
since this check: press Check part."

**Cost to change.** The rule is one file; each plugin calls it where it draws. If a later SolidCraft shares one panel
between the open designs, the step into the workspace must write over it again.
