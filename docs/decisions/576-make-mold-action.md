---
issue: 576
summary: "the Moldability plugin's **Make mold** runs `mold::make::make` (the CLI's planner) on the exported design of one body with the saved settings and a new `machine` field (no default), shows the fit findings in the panel, refuses the mold when a MOLD-SHOT, -CLAMP, -FLOW or -SIZE finding will fail or is unsafe, else runs the CLI script's commands (no offered draft) in one undo step; seven more solid commands on the install review"
---

## CamCraftLabs#576 - Moldability makes the mold from the panel

**Decided.** The plugin gets the entry `make-mold` (a job, the panel's **Make mold** button). It
plans the mold with `mold::make::make`, the function `mold make` calls, on the design as SolidCraft
exports it to STEP, with the saved check settings and a new dialog field `machine` (the injection
machines of data/mold/machines.json; empty by default, because the CLI has no default machine
either; a gravity process takes none). It takes a design of one body, whose name is the part body
of the plan. The panel shows the part check with the mold's findings after it. The mold is refused,
with the finding's text and nothing changed, when a fit finding (MOLD-SHOT, MOLD-CLAMP, MOLD-FLOW,
MOLD-SIZE) is `will_fail` or `unsafe`; a costly fit finding or a part-check finding that will fail
does not refuse it (they show in the panel, as `mold make` prints them). Otherwise the commands of
the CLI's script (`mold::make_script::script` without the offered draft) run in the open design, in
one undo step; a command that fails takes back what the call made. The install now also asks for
`solid.scale`, `solid.box`, `solid.combine`, `solid.cylinder`, `solid.sphere`, `solid.extrude` and
`solid.split_body`.

**Why.** One planner means the panel cannot design a different mold from the command line; the
test compares the two on the make tests' sample parts. Refusing on the fit's own severity keeps the
rule table the one place that says what "does not fit" means. With that table, the clean part on
the Morgan-Press G-100T is refused (its shot is 19 % of the barrel, below the 20 to 80 % range),
which the CLI only reports.

**Dropped.** Writing the mold into a new design: the fixes already work in the open design with one
undo step, and a new design would need more commands on the install review; it can follow. Adding the offered draft first: **Fix draft** does that and
checks the result. A mold for a part with a side action: `mold make` refuses it and so does the
button.

**Cost to change.** Local: `crates/moldability-plugin/src/make_mold.rs` (`FIT_RULES`, `refusal`).
A new command in the list shows on the install review again.
