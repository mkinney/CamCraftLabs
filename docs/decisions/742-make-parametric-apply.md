---
issue: 742
summary: "Make Parametric Apply: one `parameters.add` per ticked group (a count with the empty unit, or SolidCraft makes it a length), then one `parameters.change` for every input, in one plugin call and one undo step; names are checked against SolidCraft's rules and reserved words before any call; the panel keeps only ticks, names and a hash of the inputs; CI compares the changed part with one drawn with the new numbers"
---

## CamCraftLabs#742 - Make Parametric 0.1: Apply, the panel's clicks and how it is tested

Part 2 of the plugin; the scan, groups and names are `742-make-parametric.md`.

**Decided: Apply is `parameters.add` per new parameter, then one `parameters.change`.** Each
ticked group becomes a user parameter (`parameters.add {name, expression, unit}`; the expression
is the number as the first input wrote it, the unit the input's: empty for a count, because
SolidCraft makes a bare number given no unit a length and a count refuses a length; left out when
the expression has its own), and one
`parameters.change {"changes": {input parameter: new name, …}}` points every input of those
groups at its parameter. `changes` is checked together and rebuilt once, all or nothing
(SolidCraft's `parameters.change` spec, v0.67.0), and it sets feature inputs and sketch dimensions
the same way, because both are model parameters. All of it runs in one plugin call, which
SolidCraft makes one undo step and rolls back whole when a command fails (docs/plugins.md). None of
the six commands the manifest lists is in a permission group, so the install asks for nothing.

**Decided: zeros are not listed.** An input whose value is 0 (a taper angle or an offset that is
not used) is not a size worth a name, and two of them would otherwise make a ticked group.

**Decided: names are checked before any call.** A name must be valid (see the first file), not a
unit, constant or function of SolidCraft 0.67.0's expressions, not a name of the design, and not the name of another chosen group; a bad one is refused with the
reason and nothing changes. The same check runs on Rename.

**Decided: the panel.** A toolbar (Scan, Apply, Rename), a status line, and the groups table
(Use, Name, Value, Used by). A click on a row ticks or unticks it (`on_select`); a double-click
(`on_edit`) or Rename opens a small form with the group's name. Between clicks the plugin keeps
only each group's tick, name and a hash of its inputs in its user storage (64 KiB in all); each
click reads the design again and uses the kept ticks and names only while every group still has
the same inputs with the same numbers, otherwise it says the design changed and to scan again. A
click that is refused writes the reason in the status line and ends without error, because
SolidCraft drops a failing call's panel updates (the machinability plugin's rule,
CamCraftLabs#315). A program (an agent, a script) calls `apply` with `groups` (ids or proposed
names) and `names`, and gets an `invalid_input` error with the reason instead.

**Decided: how it is tested.** The Rust tests run on SolidCraft-shaped replies. CI builds the
package, has `solidcraft-cli plugin check` and `plugin test --require-cases` run a case for every
entry, then installs the package and runs five sequences: one sets the quantity of two patterns
(`designs/rows.json`, `rows-5.json`), four use a scripted plate (100 x 60 x 10, four D6.6 holes,
two R3 fillets, a pocket). The main one applies `m6_clearance` and `plate_length`,
sets them to 8 mm and 120 mm, and checks that the plate then measures like the plate drawn with
D8 holes and 120 long (`designs/plate-8.json`, `plate-8-120.json`): body count and volume. After a
save and a reopen, `plate_length` set back to 100 mm gives the D8 plate again. Comparing with a
design drawn with the new numbers needs no formula for the volume of a hole or a fillet. CI uses
solidcraft-cli 0.67.0 from its GitHub release, checked by digest; the plugin needs 0.67.0
(`min_host_version`).

**Dropped.** `timeline.edit` field by field: `parameters.change` covers feature inputs and
sketch dimensions in one rebuild. An editable name cell in the table: SolidCraft's `ui_version` 1
table has none, and the `controls` checkbox of `ui_version` 2 is a preview that a component's
`describe` cannot return yet (docs/plugins.md); the double-click form works today. Keeping the
whole scan in user storage: a large design would pass the 64 KiB limit. A release zip and an
`updates` repository: the owner picks the release repository later; the CI zip here is a test
artifact only.

**Cost to change.** Apply is `plan.rs` (plain data) and `component.rs`; the panel's constants
are `panel.rs`. A move to a ui_version 2 panel with checkboxes would change `panel.rs` and
`component/describe.rs` only.
