---
issue: 1597
summary: "One rule for \"the design has a current check\" in both plugins: the record is of this design and of its shape; every drawing of the not-checked state turns every grey button off as the layout names them, and every press that acts on the check refuses with \"Press Check part first\""
---

## CamCraftLabs#1597 - One rule for a current check, in both plugins

The issue's audit (the window trials of CamCraftLabs#1593 and #1595) lists what was left: after a
check of a second design, the first design showed the "not checked" state with buttons of the old
check still on (Fix this, Other way, Next, Why?, Fix draft, Round corners, Fix all corners), old
text and counts under it, and presses that still changed the part (Fix draft tilted walls, Fix all
corners rounded them).

**Decided.**

- **One rule, not a list of buttons**: a design has a current check when the panel's record is of
  that design and of its shape now. Moldability keeps it in `stale::current`; Machinability in
  `listen::current`, which runs the listener's own check and asks that its reply say the design is
  rated, of no other state, and not stale. Every page and every press asks this one rule.
- **The not-checked state shows only itself**: every drawing of it writes the flag of every button
  that can be grey off, as the layout names them (`switch::switched(&LAYOUT)`), not only the ones
  the record turned on: Moldability `stale::replaced` and `kept::unchecked_cells`, Machinability
  `report::first` (through `on::changed` with no record and `Design::Other`). A button that was off
  stays off; no button of the old check can stand on. The tabs the second listener draws (Moldability
  All and Pour, Machinability All) are drawn for the design without a check too when the kept rows
  are short enough for the run's fuel (`kept_rows::few`, `lists::short_counts`), so the page does
  not wait for the second listener.
- **A press that still arrives changes nothing**: the presses that act on the check's findings
  without checking the design again — Machinability's step buttons, row clicks, Show all, tapped
  confirm, Fix and Fix all corners; Moldability's Fix draft, Round corners, Fix this, Show all,
  Back/Next/Why?/Other way and the Make mold press — refuse in that state with "Press Check part
  first" (`t("step.press")`), and say it in the panel. The guard is only for panel presses
  (`options::is_panel_event`): a tool or dialog call keeps its own self-checking run (Machinability's
  `fix` with its params re-derives the fix, Moldability's fix-draft from a script still checks the
  design first), so scripts and the ribbon keep working.
- **The pinned lines stand**: the sequence tests' messages are unchanged — a step press before any
  rating still says "not rated yet", a Moldability step press before any check still says "not
  checked yet" (`language-clicked.json`), a step or fix press on the panel's own stale design still
  says "the design has changed since this check/rating" (`one-step-at-a-time.json`,
  `stale-after-undo.json`), and after Make mold every press still says what was made and to press
  Undo first (`redraw-after-make-mold.json`, CamCraftLabs#1503): the mold is not a design without a
  check, and the guards leave it alone. The new guard stands before them only for a press on another
  design, or with no current check at all on a design that is no mold.
- Tested in `crates/moldability-plugin/tests/unchecked_two.rs` and
  `crates/machinability-plugin/tests/unchecked_two.rs`: two designs, both checked, different
  findings (one with none), switched twice; every grey button off, no text of the other check left,
  and the checked design comes back whole. Both are red without the repair.

**Why.** The panel keeps one check, so after a check of the second design the first has none; the
old code greyed only the buttons its own record had turned on and left the say rows, counts and the
press paths to each button's own bookkeeping. The audits showed that bookkeeping losing a button or
a press: a rule the layout names cannot forget a button, and one predicate cannot forget a press.

**Dropped.** A list of the buttons to grey and the presses to guard (the issue asks for one shared
rule, and a list is what failed). Guarding every tool call too: that would break scripts that check
the design themselves, and the SolidCraft ribbon presses are not panel events. Waiting for the
second listener to draw the All/Pour tabs on a design without a check: the listener's reply then
leaves the old rows under "not checked" until the next run.

**Cost to change.** The rule is two small functions and the guards at the press entries; changing
what "current" means means changing both predicates and the two `unchecked_two.rs` tests, and the
sequence tests pin the refusal lines.
