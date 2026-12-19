---
issue: 569
summary: "mold check input `side_actions` (CLI `--side-action`, MCP `check_part`, plugin dialog, web engine option): directions across the pull as `--pull` writes them, `;` between several, default none; a direction within about 1 degree of the pull is refused; an undercut the material cannot strip and that one side action frees (every held sample's ray along it leaves the part) is the costly MOLD-SIDE-ACTION instead of MOLD-UNDERCUT, sized as an angle-pin slide (travel = depth + 2 mm, our own clearance; pin 20 deg, heel 2 deg steeper; Menges, Jones, Dangel; Rees and Catoen); no new output field; `mold make` refuses a side action"
---

## CamCraftLabs#569 - Side actions: a freed undercut becomes a costed finding

**Decided.** A mold check takes side-action directions as a new input, the same in every consumer:

- CLI `mold check --side-action DIR` (repeatable), MCP `check_part` property `side_actions`
  (a text, or a list of texts), the plugin's `check` dialog field `side_actions` (a text) and the
  web page engine's option of the same name (`crates/moldability-web/src/report.rs`, a text).
- One direction is written as `--pull` takes it (`+y`, `-x`, or `X,Y,Z`). Several are separated
  by `;` (`+y;-x`). The default is no side action (empty text, empty list, or the property left
  out), so a check without it gives the same findings as before.
- A side action must be a direction across the pull. A zero or non-finite vector is refused, and
  so is a direction within about 1 degree of the pull, either way (`ACROSS` in
  `crates/mold/src/side_action.rs`).

**Reclassification.** Only an undercut that the material cannot strip is looked at. A strippable
undercut stays MOLD-STRIP. An undercut is MOLD-SIDE-ACTION (costly) instead of MOLD-UNDERCUT when
one of the given side actions frees every held sample of its faces: the ray from each sample along
the slide's direction leaves the part (the undercut check's own ray test). The first side action
that frees it, in the order given, sizes the slide. An undercut that no side action frees stays
MOLD-UNDERCUT. The check JSON has no new output field: the finding is in the shared form, with the
rule id, the depth along the slide and the slide travel as its measure.

**Limits.** The finding sizes an angle-pin slide only: depth along the slide (the spread of the
faces' corners along it), travel = depth + 2 mm clearance, working pin length along the pin =
travel / sin 20 degrees (a pin at angle a from the opening direction moves the slide by L sin a
over an engaged length L; travel / tan a would be the mold opening stroke), heel block 2 degrees steeper than the pin. The numbers are in `data/mold/rules.json`
(`MOLD-SIDE-ACTION.limits`). A slide that must move along a curve, a lifter, a collapsible core or
an unscrewing core is not modelled. `mold make` refuses a check with a side action, because it
draws no slide.

**Why.** A side action is the usual way to mold a hole or a window through a side wall, and
calling it MOLD-UNDERCUT ("cannot be molded as drawn") was wrong when the designer plans a slide.
The input is a direction, not a face pick, so it reads the same in the CLI, MCP, plugin and page,
and the same text form as `--pull` keeps one parser.

**Source basis.** The pin angle 15 to 25 degrees (at most 25, Menges; 26, Jones; 30, Dangel; the
check takes 20), the heel block 2 to 3 degrees steeper (Menges, Dangel; 2 to 5, Jones) and travel
that must clear the deepest undercut (Jones) are from Menges, Michaeli and Mohren, *How to Make
Injection Molds* (3rd ed., 2001) pp. 461-467; Jones, *The Mould Design Guide* (2008)
pp. 172-174; Dangel, *Injection Molds for Beginners* (2nd ed., 2020) pp. 144-170. The advice to
avoid the slide first is from Rees and Catoen, *Selecting Injection Molds* (2006) pp. 14-17. The
pages are those of the research notes on CamCraftLabs#569; `source_checked` rests on them. The 2 mm
clearance is our own choice: the books ask for a clearance and give no number.

**Dropped.** A face pick for the slide (it does not travel between CLI, MCP and the page, and a
face id changes when the design changes). Finding the side action automatically (the issue asks
the user to mark it). Stepped parting lines (step 2 of the issue, not this PR). Drawing the slide
in `mold make`.

**Cost to change.** The input contract (`side_actions` in `Settings`, the MCP schema and the
plugin field) is public: a rename or a new form needs a change in all three and in the web page.
The numbers are local to `data/mold/rules.json`. The reclassification is local to
`crates/mold/src/side_action.rs` and `crates/mold/src/undercut.rs`.
