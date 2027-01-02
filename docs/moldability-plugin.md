# Moldability: the mold checks as a SolidCraft plugin

The checks of [`mold check`](mold.md) inside SolidCraft (CamCraftLabs#371). The user's guide
(install, use, what each check means, limits) is the release repository's README, kept here as
[`release/solidcraft-moldability/repo/README.md`](../release/solidcraft-moldability/repo/README.md).
The decisions: [decisions/371-moldability-plugin.md](decisions/371-moldability-plugin.md).
Running Moldability one after the other with the MoldCraft plugin - check, fix, build - on sample
parts, with the results: [moldability-moldcraft.md](moldability-moldcraft.md).

## What it does

- **Moldability** on the **Inspect** tab of the ribbon (entry `settings`) opens the dialog of the check
  (entry `check`, a job), filled with the settings that you saved. `check` has no button of its own:
  SolidCraft would open its form with the defaults, and **Run** would save them over yours
  (CamCraftLabs#1546). The dialog has: process,
  material, pull direction, parting plane height, side actions (`side_actions`, as `mold check
  --side-action` takes them: `+y` or `+y;-x`; CamCraftLabs#569), texture depth and faces. The
  defaults are the CLI's (injection, PP, +Z, the lowest point of the part, or the top of a rounded lower edge or of walls that lean outward, no
  side action, no texture). When the plane was raised, the summary says
  why and the reply has `parting_raised` (`from`, `to`, `faces`, and `leaning` over walls that lean outward; null otherwise; CamCraftLabs#971, CamCraftLabs#1670). The pull may also be typed x,y,z (`pull_xyz`) or taken from a picked flat face or
  straight edge (`pull_pick`, `src/pick.rs`;
  [decisions/570-pull-direction.md](decisions/570-pull-direction.md)). The processes are
  injection, the gravity casting processes, rotational molding of hollow parts in HDPE or
  LDPE (CamCraftLabs#618, the ROTO-* rules of [mold.md](mold.md)) and molded rubber (a
  hardness field in Shore A; CamCraftLabs#619, the RUBBER-* rules); **Make mold** refuses
  rotational molding and rubber with the reason.
- **Living hinge** (CamCraftLabs#626, `src/hinge.rs`): `hinge` = `pick` with the flat face of each
  thin web in `hinge_faces` (one face for each hinge), and gate points in `gate_at` (`x,y,z`, more
  with `;`). The summary shows the web, land, shoulder radius and gate distance of each hinge with
  their limits, on a hinge that passes too; the reply has them under `hinges`
  ([decisions/626-hinge.md](decisions/626-hinge.md)).
- The plugin exports the design to STEP in the approved folder, reads it with the web page's STEP
  reader, runs `mold::check`, names each finding's faces from SolidCraft's `model.faces` and draws
  the **Moldability** panel.
- The export names the bodies of the part, so SolidCraft writes each one where it stands in the
  design. A part in a moved or turned component is checked, fixed and given a mold there. Up to
  0.3.10 such a part was read where it was before the move (CamCraftLabs#1382).
- A part that is placed more than once is checked one time. Its copies are the same part, and read
  as one part with it they would hide each other from the pull. The details and the reply
  (`bodies_left_out`) name the copies. The fixes and Make mold take a design with one body and count
  the copies too (CamCraftLabs#1382).
- **Points of a fix in a moved component** (`frame.rs` of the machinability plugin, which both use, CamCraftLabs#1382).
  SolidCraft takes the points of a plugin's command where the part stands in the design. When it does
  not say where the component is, for example after a move whose position is not captured, nothing is
  changed and the reason is shown.
- **The panel** (CamCraftLabs#1386) has **Check part** (checks with the saved settings) and
  **Settings** (entry `settings`, opens the dialog of `check`, titled **Settings** and filled with
  the saved values, CamCraftLabs#1505) at the top. Under them stand one answer
  ("Ready to make", "Can be made, but costly" or "Can't be made yet"), how many kinds of problems
  there are to fix and to consider. When a part of the check could not run
  (`src/steps/open.rs`: no wall was measured, no wall limit for the material, no strain limit for
  snap-fit arms, or snap-fit arms, show faces or a texture that the process has no check for), the
  answer is "Not ready: check incomplete". Without a check of the
  design as it is now it is "Not checked yet". Four tabs follow, each with its buttons, then the status
  (what the last action did, or why it did nothing, with all its rows), then its table. Before the
  first check each tab says "Press Check part first". SolidCraft 0.75.0 gives the panel of a
  plugin's workspace 250 points, so every text is broken into rows of at most 28 characters and no
  row of buttons is wider than the panel in English. What a button does and why it is grey stand
  above the list, so they stay in sight when the list is scrolled (CamCraftLabs#1498):
  - **Fix**: one step at a time, a step for each rule that stops the part or makes it costly: what,
    why, where in plain words (`src/steps/places.rs`), the measured value and the limit, and what
    the button does, taken from the fix's own plan. **Fix this** runs it; **Back** and **Next**
    move; **Why?** opens the whole reason with its source; **Other way** goes through the ways by
    hand. A button that cannot work now is grey, and a line of the step says why
    (CamCraftLabs#1498). The faces of the step are selected. A step whose fix can change another one comes before it (`PAIRS` in
    `src/steps/make.rs`: the wall, then the draft, then the corners). After a fix the status counts
    places: "Fixed. Places to consider: 3 → 1".
  - **All** (CamCraftLabs#1415, #1498): **Fix draft**, **Round corners** and **Show all**, then one
    list. Above the list it says what each fix button does or why it is grey. In the list each kind of problem
    or tip has its title, and under it how bad it is ("Must fix", "Costly", "Note" or "Tip"), how it
    is fixed ("One click", "By hand", "No fix needed", or "After step 1" when another step can
    change it) and where. The steps of the tab **Fix** come first, in their order; the score and the
    rest of the check stand at the end. A click on a line (entry `show`) selects and frames its faces
    and opens its findings under it, with their places and fixes. A click on one of them selects that
    finding's faces. **Show all** (entry `show-all`) opens every line.
  - **Mold** (CamCraftLabs#1498, `src/mold_tab.rs`): the button **Make mold**, and a table as in **Pour**.
    What is missing before a mold can be made stands above the table (the check, the machine, one
    body, a process with a mold); while something is missing the button is grey. The check also plans
    the mold: when **Make mold** would refuse it, for example because the part needs more plastic than
    the machine can push in one shot, or so little that the machine is too big for it, that stands
    there before the press, each with its own reason (CamCraftLabs#1546). In the
    list of machines, one whose nozzle seat is not known says that **Make mold** stays grey with it. The table has the
    steps of the mold: check that it fits, make the part a little larger, build the block, cut
    the channels and holes, split the mold. A click on a line opens its whole text, with the
    numbers of this part when the mold can be planned; a second click closes it.
  - **Pour** (CamCraftLabs#1406): the advice for a first pour, described below.

  After a change of the design the fixes and **Make mold** are grey until **Check part**; an undo
  back to the checked design, or going back to it from another open design, turns them on again (`src/stale.rs`). After **Make mold** the design is
  the finished mold, not the part: the panel says "Press Undo first, then press Check part", and
  **Check part** does not check the mold as if it were the part (CamCraftLabs#1498). The dialog of
  **Settings** and a script still check what is in the design.

  The panel of the last check is kept in the approved folder (`moldability-panel.json`,
  `src/kept.rs`), so the step buttons draw it again without a new check.
- **The workspace Moldability** (CamCraftLabs#1498) is in SolidCraft's list of workspaces. Its ribbon
  has **Set up** with **Settings**, and **Save** with **Export report**. The panel stands beside it.
  SolidCraft hides it when you go to another workspace (entry `leave`), so with Machinability
  installed too each workspace has its own panel alone. **Moldability** on the **Inspect** tab shows
  it in any workspace. When both panels stand in one column, each is too small to use: close or fold
  the other one once. SolidCraft cannot turn a ribbon button grey.
- **Export report** (entry `export-report`, a job, in that ribbon and in the Plugins menu;
  CamCraftLabs#574) checks again with the saved
  settings and writes a report to send to a shop, `moldability-report.html`, in the approved folder;
  the status then has the full name of the file.
  It is one web page (CamCraftLabs#1415): the answer on top, a picture of the part with the place of
  step 1 in blue, the steps in order with why and where, then each finding with its faces and fix,
  the tips for the mold, the settings and the version. Any web browser opens it, on a phone too, in
  light and dark, and it prints on plain paper. It has no script and loads nothing from the net, and
  the names of the part and of its faces are only text in it. The picture is taken from the usual
  corner, or from the other corner or from below when only that shows the place of step 1; when none
  shows it, the line under the picture says only "The part". It is left out for a part whose picture
  would have more than 10,000 triangles (many round faces), because the page would be too large for
  a phone. Pictures of a report: [wide, dark](images/report-moldability-1000-dark.png), [on a
  phone](images/report-moldability-390-light.png), [on paper](images/report-moldability-paper.png).
  SolidCraft 0.60.2 gives a plugin no save dialog, no clipboard and no PDF
  writer, so the report is a file in that folder; a browser can save it as a PDF. Before
  CamCraftLabs#1415 it was Markdown, `moldability-report.md`; `mold check --format report` still
  prints that form.
- **Fix draft** and **Round corners** (entries `fix-draft` and `fix-corners`, jobs; a tool call may
  give `finding`) change a design of one body, each in one undo step: `solid.draft` as the check
  offers it, or one `solid.fillet` of the sharp inside edges and one more of the sharp outside
  edges behind them or behind a rounded inside corner, with the inside radius plus the wall
  (CamCraftLabs#614; outside edges in the parting plane stay sharp). The part is checked again; the change
  is deleted when a targeted finding is still there or a new one appears
  ([decisions/565-moldability-fix.md](decisions/565-moldability-fix.md)). A fix that is kept
  records the changed design as the checked one, so the panel is not out of date after it.
- The last lines of the table in the tab **All** are the tips (CamCraftLabs#571): the gate, weld-line
  and vent hints of the check (`mold check`'s hints, see [mold.md](mold.md)). The details have each with
  its severity, what, where, the advice, and its rule and source. Their rows are numbered on from the
  findings, so a click on a tip selects its faces through the same `show` entry. The details
  count the hints, and the `check` reply has them under `hints` (with `source`). The panel takes
  the suggested gate, or the gate points of the dialog (`gate_at`); show and load faces are options
  of the command-line tool and MCP.
- The last tab, **Pour**, has the table **Before you pour** (bind `/pour`, CamCraftLabs#1406): the advice for
  a first pour in a sand mold or a metal mold (see [mold.md](mold.md)), the safety lines first. It has a tab of
  its own because a long table under the list of the tab **All** would leave that list three rows. A
  click on a line (`show` with a row id `pour|<step>|<row>`) opens its reason and sources, a second
  click closes it; one step is open at a time and no face is selected. The `check` reply has the
  steps under `pour`, with the whole address of each source. Any other process has one line that
  says so, and no `pour` in the reply.
- **Inch designs:** all sizes are in mm, also in a design set to inches. Each size that a fix or
  **Make mold** sends to SolidCraft names its unit (`lengths.rs` of the machinability plugin), so the
  change is the same in both (CamCraftLabs#1669).
- **Make mold** (entry `make-mold`, a job; CamCraftLabs#576) runs the plan of
  [`mold make`](mold.md) (`mold::make::make`, the same function the CLI calls) on a design of one
  body with the saved settings and the injection machine chosen in the dialog (`machine`, section
  Mold; there is no default machine, as in the CLI; a gravity process takes none) and the gate
  type (`gate`, section Mold: edge by default, fan, tab or tunnel, or pin, which makes a
  three-plate mold; `mold make --gate`, CamCraftLabs#577, CamCraftLabs#608). The field
  `measured_ratio` (section Mold, 0 = not measured) is the flow length over wall that your own test
  shot reached; MOLD-FLOW then uses it in place of the production limit (`mold make
  --measured-ratio`, CamCraftLabs#1471; what it measures is in [mold.md](mold.md)). The panel shows
  the part check with the mold's findings after it (MOLD-SHOT, MOLD-CLAMP, MOLD-FLOW, MOLD-SIZE, or
  the casting feed checks). A fit finding that will fail refuses the mold with its text and
  nothing is changed; otherwise the commands of the CLI's script (without the offered draft) run
  in one undo step: the part scaled by its shrinkage, the block, the cuts, and the split at the
  parting plane. A command that fails takes back what the call made. After the mold is made the
  listener marks the check out of date; an undo gives it back
  ([decisions/576-make-mold-action.md](decisions/576-make-mold-action.md)).
- After each design change the listener (entry `changed`) compares the design's shape with the
  checked one and the panel says when the check is out of date (`src/stale.rs`,
  CamCraftLabs#566). The answer and the steps then go away, and an undo to the checked shape brings
  them back. A click on a finding then selects nothing. On another design a second listener (the entry
  `leave`, with fuel of its own) takes the rows of the check out of the tabs All and Pour, and gives
  them back on the checked one (`src/lists.rs`, CamCraftLabs#1515). It gives back at most 200 rows in
  all. A design without a current check shows only that, in every tab: what an earlier check of its own left goes
  too, a step into the workspace clears its panel, and a press that needs a check is refused
  ([decisions/1597-unchecked-design.md](decisions/1597-unchecked-design.md)). One run of a
  listener empties a fixed number of rows, the short tables first, so the end of a list of several hundred rows can
  stay below the empty ones until the next check or step into the workspace (`LISTENER_CELLS`, CamCraftLabs#1600). A step into the workspace on the checked design
  itself gives at most 80 rows back; longer tables come back with the next change of the design or press.
- A check from the panel that fails puts the reason and what to do in the panel and ends without
  error (SolidCraft drops the panel updates of a call that fails). A call from a script gets the
  error.
- The call of a script or an agent keeps nothing (CamCraftLabs#1631): a `check` that leaves out a field which
  the dialog always sends, and a fix, **Make mold** or `export-report` with settings that no press in the
  panel sent (`src/call.rs`). The saved settings and the panel's check stay as they are, so calls at
  the same time do not stop each other. The selection and the view stay too, also when **Make mold** has made
  the mold (CamCraftLabs#1678): a script that wants to show the mold runs `select.set` with no items and then
  `view.fit`. **Make mold** pressed in the panel clears the selection and frames the mold. Each run reads only its own STEP export, as in the
  [machinability plugin](machinability-plugin.md) ("A call keeps nothing"), and the CI checks 40 times, 8 at
  a time (`ci/at_once_check.py`). Two runs from the dialog that save at the same moment: SolidCraft keeps the first
  and refuses the second, sometimes with "permission denied: user-storage: ... the settings were not saved ...". No
  permission is missing, and nothing of your design was changed, also when the run was a fix: run the second one
  again ("Two people's settings at once" in the same guide has the reason).
  The plugin has one panel file, `moldability-panel.json`, and never made one for each design.
- The reply of `check` holds the whole result for a script or an agent: process, material, pull,
  parting, nominal wall, `rules` (rule id to count), `finding_count`, and each finding with its rule,
  severity, text, faces, row id and point. The row id names the bodies of the faces (`src/row_id.rs`), so
  a click finds the body also when the design has copies (CamCraftLabs#1382).

## The silicone mold (CamCraftLabs#961)

The process **Resin casting into silicone** checks a part for a one-piece silicone mold, or one of
a face coat and a backing (`mold check --process resin-silicone`, [mold.md](mold.md)):

- **Findings:** trapped air in both pours (RESIN-AIR, costly, with the faces of each pocket) and
  the stretch that lets the part out beside the elongation at break (RESIN-STRETCH). They stand in
  the tabs **Fix** and **All** like any finding, and a click selects their faces.
- **Details** (tab **All**): how much air each pour traps, level roofs under which bubbles can
  stay, what the board closes, the most stretch, and for the silicone and for what is cast the
  bubbles that stay and the narrowest gap that fills. A missing value is named with the field to
  type it in.
- **Two ways up, each chosen by itself:** the pull is the way up while the silicone is poured over
  the master, and `fill_up` is the way up while the mold is filled with what is cast (turned over,
  the same way, or an axis of its own). The first line of the details names both.
- **Also in the details:** with `all_directions`, the trapped air of each pour for each of the six
  axes, in two sentences, each with its own best way up (for the silicone, what the board closes
  counts too); the backing
  silicone's own bubbles; the thinnest wall of the part beside the gap that what is cast runs
  through; the narrowest slot, hole or pocket of the part that was found, beside the gap that the
  silicone fills; and the amounts: grams of what is cast, and of silicone when the box is given (a volume
  alone for a mold with a backing or with filler).
- **Pour:** eleven steps of advice for making the mold and for the pour, each with its source (the
  step on vibration names none): the
  hardness, cure trouble, which grades need a vacuum, mixing, pigment, a brushed face coat, the
  release between two halves, vibration, pressure, when the mold is ready, and the room temperature.
- **Mold:** **Make mold** stays grey with the reason. The block of silicone is `mold make` of the
  command line, and the MoldCraft plugin builds silicone molds in the design.

The fields (`src/silicone.rs`), under two headings of the dialog. 0 is "not given":

| Field | Meaning |
|---|---|
| `silicone`, `backing` | the silicone on the master, and a softer one behind it; every grade of the table with values of its own, or your own |
| `silicone_viscosity`, `silicone_pot_life`, `silicone_density` | your own values, before the data sheet's |
| `label_weight`, `label_volume` | the net weight and volume of the label, which give the density when no other is known |
| `elongation`, `modulus`, `backing_elongation` | elongation at break and stress at 100 % stretch |
| `cast_viscosity`, `cast_pot_life`, `cast_density` | the values of what is cast |
| `silicone_over` | silicone over the highest point of the master, 12.7 mm when left as it is |
| `pressure` | bar above the atmosphere while it sets |
| `vacuum`, `vacuum_time`, `vacuum_in_box` | the pressure that is left, how long, and whether the vacuum is on the poured box and not on the cup |
| `box_height` | for the room that a vacuum on the poured box needs: twice the silicone |
| `vibration`, `room` | each adds its line; neither changes a number |
| `off_board` | the master held off the board |
| `fill_up` | the way up while the mold is filled: `turned` (over from the silicone pour, as it is left), `same`, or `+z`, `-z`, `+y`, `-y`, `+x`, `-x`; the pull stays the way up of the silicone pour |
| `all_directions` | also the trapped air of each pour with each of the six axes up, to choose the two ways up; off: the chosen ways alone |
| `box_length`, `box_width` | the inside of the mold box, for the amount of silicone |
| `silicone_filled` | the silicone carries filler, such as recycled silicone or a powder: no bubble sizes for it or its backing, the stretch finding says that the elongation at break is the fresh silicone's, and the amount is a volume without a weight |

With another process the fields stay as they are saved and are not read, so a value typed for a
silicone mold never stops another check.

**A mold that stands built beside its part** (`src/built.rs`, `src/component/whole_mold.rs`): when
the design has a body whose name begins with Silicone, as MoldCraft names it, **Check part** with
this process checks the part alone and then the mold round it, in one press. The pieces are found
by the first word of their names, whole or as a plural (a capital after a small letter begins a
new word, so "SiliconeA" counts; the first word alone decides, so any name that begins with
Support, Mold or Door is a piece): Silicone (the silicone; a Silicone clip is rigid), Insert (rigid
inserts), and Support shell, Shell, Mold top, Mold bottom, Lid, Floor or Door (the shell and box
pieces, each tried for the way it comes off). The one body left is the part; with none or several
the check is refused and names them. The details then say which body was taken for what, the
thinnest silicone of each piece, and each finding of the mold, or that nothing is wrong. The reply
has the answer of `check-mold` under `mold` and those lines under `mold_lines`. No STEP file is
exported for this process, so a silicone that is a mesh does not stop the check of the part.

**A part whose mesh does not follow its faces** (`src/whole.rs`): an imported solid can come with its mesh in another order than its faces. Every other process refuses such a part ("SolidCraft's mesh of the part does not fit its faces"). The check for a silicone mold reads it as one surface instead: the trapped air, the amounts and the thinnest wall are found, no finding names a face, the stretch that lets the part out is not measured, and the reply has `whole_mesh: true` with a line that says so. The same sentence keeps the answer at "Not ready: check incomplete". The mesh must still be closed and stand where the body's edges are. A piece of a built mold with such a mesh is read by its smooth patches, each ending at its sharp sides as a face does, because the check of the mold asks of each face whether it lies on the master.

**How the part is read.** For this process the check reads the part from SolidCraft's own lists
(`src/component/listed.rs`), as `check-part` does, and not from the STEP export: the trapped air is
found on one closed mesh, and the STEP reader meshes each face alone, which leaves cracks between
round faces (the fluted cup was refused as "not one closed surface"). So a part inside a moved or
turned component is refused for this process, with the reason and what to do.

## check-mold: a silicone mold that another plugin built

Entry `check-mold` (`src/check_mold.rs`, CamCraftLabs#961) is for the plugin that built a silicone
mold in the design, such as MoldCraft. It takes the bodies by name and returns what `mold finished`
and `mold shell` measure ([tools/mold-finished.md](tools/mold-finished.md),
[tools/mold-shell.md](tools/mold-shell.md)); the contract is in
[tools/moldability-reply.md](tools/moldability-reply.md). Like `check-part` it reads SolidCraft's
own lists, writes no file, keeps no settings, shows no panel and changes nothing, and what it
refuses comes back as a normal reply. The bodies must stand in the design itself or in a component
that is not moved, each under its own name. SolidCraft headless runs it in
`package-tests/check-mold*.json` on a made-up mold (`tools/mold-parts/silicone-mold.json`); its
measures are tested natively too. It has not been called from MoldCraft yet.

## check-part: the check another plugin calls

Entry `check-part` (CamCraftLabs#1228; the reason:
[decisions/1228-check-part.md](decisions/1228-check-part.md); the contract for callers:
[tools/moldability-reply.md](tools/moldability-reply.md)) is `check` for a plugin caller such as
MoldCraft. It reads the part from SolidCraft's own lists (`model.faces`, `model.edges`,
`model.mesh`): no STEP export, no folder, no saved settings, no panel, nothing changed. `check`
keeps the STEP route and stays the full check. The caller needs SolidCraft's `plugin` command
group; Moldability needs only its memory approved, and no folder: with just the memory approved,
`check` is refused for want of the `file` group while `check-part` answers (measured on
`tray971_low`: 12 findings, cannot be made as designed). A part Moldability refuses comes back
as a normal reply (`checked: false`, `error`, `what_to_do`).

Limits of `check-part` that a caller must know:

- **A part in a moved or turned component is refused** (`checked: false`). SolidCraft gives its
  mesh in the component's own coordinates and its faces in those of the design. Up to 0.3.9 the two
  could fit all the same, and the part was checked in the wrong place: `bottle-shape`, which has
  freeform sides, moved 100 mm in X gave its findings where the bottle was before, and a half pipe
  turned over about its axis is read on the wrong side. Now `check-part` asks SolidCraft where the
  component of a part is (`component.list`) and refuses the part when that component, or one that
  holds it, is moved or turned (CamCraftLabs#1321), also when the turn leaves its shape the same. Of
  a component that is placed more than once, the first placement counts for a body under its own name
  (`Block`), so a copy at another place does not refuse it. The refusal names a moved component only
  when the component is moved or turned; a mesh that does not fit its faces for another reason has
  its own text (CamCraftLabs#1382). `check` reads such a part where it stands, so it can be checked in
  Moldability itself, as the refusal says.
- **A copy is not checked** (CamCraftLabs#1382). SolidCraft has no mesh under a copy's name
  (`Block (Part:2)`), and the failed call ended the caller's run, as in 0.3.9. Now `check-part`
  asks the component list which bodies are the components' own and never asks for a copy: with
  `bodies` naming a copy, the reply is a normal refusal that says to ask for the part under its own
  name; without `bodies`, the copies are left out, the rest is checked, and the reply names the
  copies left out under `bodies_left_out`, as `check` does.
- **Some parts still end the caller's run**: those that need more fuel than the entry has, or whose
  mesh is over SolidCraft's limit although the estimate was under it
  ([measured parts](https://github.com/mkinney/CamCraftLabs/issues/1228#issuecomment-8056098888)).

**Measured on the mold test parts.** The 19 scripts of [tools/mold-parts](../tools/mold-parts),
their designs made by SolidCraft headless; the released `moldability-0.3.8.zip` on
`solidcraft-cli` 0.68.0; both entries called through `plugin.run` with the defaults (injection,
PP, pull +Z, the default parting plane). Every difference below is the two reading routes, not
the rules: both run the same `mold::check`.

| Parts | What both give |
|---|---|
| `boss`, `clean`, `draft`, `filleted`, `hole`, `hole_edge`, `rib`, `rounded_box`, `strip`, `thick`, `undercut`, `wall`, `wall_uniform`, `cup1203` (14 of 19) | the same rules, the same severities and the same rating. `check-part` adds `checked: true`, `draft_used` and `findings_left_out`. |
| `tray971_low` | both say cannot be made as designed, but `check` finds three findings `check-part` does not: the 0.17 mm knife edge where the hole breaks into the rounding (MOLD-WALL, will_fail) and two abrupt wall changes (MOLD-WALL-UNIFORM, costly). The two routes sample the surface at other points; there the STEP route sees the edge and the list route does not. 15 findings against 12. |
| `rounded_box_hole` | the same rules and severities; the wall-change findings count 10 against 8, and each measured change differs a little (for example 11.95 mm within 21.34 mm against 11.90 mm within 19.13 mm): the same sampling difference. |
| `wheel1194` | the same rules, severities and rating; 2 wall-change findings against 1. |
| `cup966`, `fluted_cup` | In 0.3.8 `check` checks them (score 76, costly: 1 MOLD-DRAFT and 19 MOLD-WALL-UNIFORM, 20 findings). `check-part` refuses with a normal reply: SolidCraft's mesh of the part does not fit its faces, and `what_to_do` says to check it in Moldability itself. The two scripts make the same part. |

**The two cups.** After 0.3.9 `check-part` checks them (CamCraftLabs#1321). The cause was not a
moved component, although the error text names it. For this part `check-part` asks for a coarse mesh
(a chord of 0.4 mm), and on a small rounding of 1.94 mm² the triangles cover less than 75 % of the
face, which was the least it accepted (found with a model of the reader on SolidCraft's own lists).
Now a mesh with such a coarse chord may cover down to half of a small face, when no cut fits with
75 %. `check-part` then gives the same two rules as `check`, both costly, but 5 wall changes against
13 (`check` in the same CI run; the 19 of the table is 0.3.8 on SolidCraft 0.68.0): its mesh is
coarser, so some flute steps are not seen. In 0.3.8 the number of wall changes that `check` finds
depends on the file too: 19 on the design made from the script, 13 when the stored STEP file is
opened in SolidCraft, and 18 in the review of CamCraftLabs#1263, which read the stored STEP file
with a native build. `check-part` refuses the stored STEP files too, there because of the estimated
size of the mesh.

**Compared again after 0.3.9** (CamCraftLabs#1321), both entries on all 19 parts in the CI of this
repository, with the SolidCraft that it installs: the 17 parts that `check-part` read before give the
same count of each rule as in the table, and the two cups are no longer refused.

The first comparison (CamCraftLabs#1233) said that `check-part` checks `cup966`, and that the cause
of the `fluted_cup` refusal was fixed. Neither holds for the code that was merged: 0.3.8 was built
with the same reader and refuses both. What that comparison ran on is not recorded.

## Code

| Piece | Where |
|---|---|
| Check, rows, reply, panel | `crates/moldability-plugin/src/{lib,report,options,failure}.rs` |
| Dialog; texts by language | `src/dialog.rs`; `src/text.rs`, `locales/` ([Texts and languages](#texts-and-languages)) |
| Panel layout shared with the machinability plugin: rows, status, findings list, buttons, declarations, WIT glue macros | `crates/plugin-panel` (CamCraftLabs#575) |
| The answer, the tab Fix and the kept panel; host calls | `src/steps.rs`, `src/steps/`, `src/kept.rs`; `src/component/{step,drawn}.rs` |
| Fixes: plan and acceptance; host calls | `src/fix.rs`; `src/component/apply.rs` |
| Make mold: plan, refusal, commands; host calls | `src/make_mold.rs`; `src/component/make.rs` |
| Manifest (`plugin.json`) | `src/manifest.rs`, printed by `cargo run -p moldability-plugin --bin moldability-plugin-manifest` |
| WIT glue (wasm32 only) | `src/component.rs`, `src/component/panel.rs`; the WIT file is the machinability plugin's |
| Package folder | `crates/moldability-plugin/package.sh <out>`: the component, `plugin.json`, `tests/` with the cases of `package-tests/` and the designs made from `tools/mold-parts/{clean,draft,undercut,boss}.json` by SolidCraft headless |
| Install check | `crates/moldability-plugin/ci/install_check.py` |
| Listener check: fuel, current and out of date, the first page with every saved material, process and language, and both listeners on another design and back | `crates/moldability-plugin/ci/listener_check.py` |

## Texts and languages

Each text that the plugin itself shows (buttons, dialog, status, summary, errors, the name and text of
each command) is in the catalogs `locales/<tag>.json`, under a stable id (CamCraftLabs#711, #1107).
The code asks for it with `t("status.clicked")`, or `tf` when it has `{name}` placeholders.
`tests/text.rs` fails when a text is written in the code, an id has no text, or a text has no use;
`tests/translations.rs` and `tests/translations_panel.rs` hold every translated catalog to the English
one (every id, made from the English of today, the same placeholders, code words, numbers and units,
the shop terms of `data/glossary/`, the review mark, texts that fit the panel).

- **A new language** is one file `locales/<tag>.json` here and one in `crates/mold`, with the same tags
  as the Make Parametric plugin and no line in a list; [tools/plugin-translations.md](tools/plugin-translations.md)
  says how to make them. A text it does not have, or an unknown language, gives the English text. Our
  translations are made with the terms of `data/glossary/`; `_note` says that no native speaker has
  reviewed them, and a text that one has read is marked `"reviewed": "<date>"`, which a new run does not
  overwrite.
- **The machine-translation notice** (CamCraftLabs#1633): the **Language** field of the settings marks
  each language that no native speaker has reviewed in its name ("machine translation, not
  reviewed"), and a saved report in such a language says it in one sentence. The English texts are in
  `crates/plugin-panel/src/notice.rs`. The build reads the review mark from the `_note` of each catalog
  of this crate, of `mold`, of `machinability` and of `machinability-plugin` (the names of the faces)
  into `REVIEWED` (`src/text.rs`); both go away for a language when all its catalogs say it was
  reviewed.
- **The language** is the **Language** field of the settings (CamCraftLabs#1504): each language by
  its own name, kept with the other settings. **Apply** in the dialog saves it and answers in it
  at once: the texts in the panel's lists, the findings and the refusals. **Check part** and **Export
  report** in the panel use the saved one. Every other run (a click on a row, the buttons of the tab
  Fix, a fix, **Make mold**, the `design.changed` listener) goes on in the language of the panel that
  it works on, so a panel never mixes two. A panel of a version before the field is English. A call by
  a script that gives settings and no `language` keeps the saved one, and a call that fails saves
  nothing. SolidCraft's plugin API does not give the window's language, so the user chooses it;
  `language()` in `src/text.rs` is the one place to read it.
- **Still English:** the labels of `plugin.json` — the panel's buttons, tabs and list headers, the
  ribbon buttons, the rows of the Plugins menu, the title and the fields of the dialogs, and the
  install card — because `plugin.json` is made when the package is built, before SolidCraft knows any
  setting (CamCraftLabs#1504). The panel's `ui-provider.describe` gives the same English labels:
  SolidCraft 0.75.0 refuses every call of a plugin, **Settings** too, when they differ from the
  `plugin.json` that the user approved. A translated text that names a button names it in its own
  language. `sequence-tests/language-*.json` hold this on the installed plugin.
- **Findings** come from the `mold` crate, for the command-line tool and the web page too. What the
  checks of walls, draft, undercuts, side actions, corners, ribs, bosses, gussets, holes, hinges,
  snaps, threads, lettering, warp and shut-offs say, the gate, weld-line and vent hints, the
  findings of rotational molding, the silicone molds and the epoxy tool of Make mold, the pieces and
  notes of its injection mold with one cavity, why it puts its gate where it does, the MCP tool with
  its inputs and errors, the score, the shop report, the page with its pictures, the errors of a
  setting, and the command line, are in its own catalog, `crates/mold/src/catalog/en.rs` (and `en/`,
  by the first letter of the id); the code asks with
  `tr!("boss.wall.measure", t = f2(t))`. `crates/mold/tests/catalog.rs` lists the files whose texts
  are still in the code, and refuses a text in the code of any other file.
- **Still English in the code:** the other findings (casting, rubber, the fit of a mold to its
  machine), the rest of the molds that Make mold plans (several cavities, three plates, gravity
  casting), the steps of its SolidCraft script, the rule titles and reasons in `data/mold/rules/`, the
  material and machine names, and the reader's errors.

## Tests

- `cargo test -p moldability-plugin`: every case of `data/mold/expected.json` on the part as SolidCraft
  exported it when `tools/mold-parts/make.sh` last ran (`data/mold/solidcraft/*.step`), through the
  plugin's reader, gives the expected findings and the same as the CLI's reader; face naming and
  selection; the dialog; the panel rows and the failed check; Make mold plans the same mold as
  `mold make` on the make tests' sample parts and refuses one that does not fit; the manifest (id, repository, entries,
  commands, a package case per entry).
- The `moldability_plugin` job of `.github/workflows/ci.yml` (CamCraftLabs#860 folded it from `moldability-plugin.yml`): the above; the same parts test again on fresh exports
  of every `tools/mold-parts/*.json` from the pinned SolidCraft (`MOLD_PARTS_STEP_DIR`, kept in the
  `moldability-plugin` artifact under `out/step`), so an older committed export cannot hide a wrong
  count; clippy on the wasm32 glue, the release
  repository's files, the package built by `release/solidcraft-moldability/build-package.sh`,
  `solidcraft-cli plugin check` and `plugin test --require-cases` (the SolidCraft of `tools/solidcraft-cli/pin.env`), the release
  zip made with `plugin-release package --repo mkinney/solidcraft-moldability` and tested on its own
  files, and the zip installed the way Install does, checking `draft.sc` and clicking its first
  finding.

## Releasing

The same tool and steps as the machinability plugin ([machinability-plugin-release.md](machinability-plugin-release.md)),
with `--plugin moldability`. Publishing is the owner's step: it pushes to a public repository with
the owner's account.

**Released:** [Moldability v0.1.0](https://github.com/mkinney/solidcraft-moldability/releases/tag/v0.1.0)
(2026-12-12), built from CamCraftLabs commit `20a4bdb` (the `source.toml` of the release
repository). The release has exactly one asset, `moldability-0.1.0.zip`; its `plugin.json` has
`id` `moldability`, `version` `0.1.0` and `updates.github` `mkinney/solidcraft-moldability`, so
SolidCraft installs and updates it from that repository. The `release` environment exists. The
steps below are kept for the next version.

Before the first tag, check the repository settings that
[decisions/376-release-from-main.md](decisions/376-release-from-main.md) asks for ("What the
workflow cannot do"). As read through the GitHub API on 2026-12-11, `mkinney/solidcraft-moldability` already has the
tag ruleset (`release_tags`: `v*`, creation, update and deletion restricted, repository admin may
bypass) and a `main` ruleset (no deletion, no force push), and it has **no** `release` environment.
The release job names that environment, and a first tag run would create it with no protection, so
create it first: Settings > Environments > New environment `release`, Required reviewers: the owner
("Prevent self-review" off), Deployment branches and tags: Selected > Ref type Tag, pattern `v*`.

Then, with `gh` signed in to the owner's account, SolidCraft's command line and `wasm-tools` on
`PATH`, Python 3.12 or later, and a notes file for the version:

```sh
printf -- '- First release: the mold checks (draft, undercuts, walls, corners, ribs, bosses; gravity casting) in a SolidCraft panel.\n' > notes.md
# Check and prepare, push nothing:
python3 -I release/solidcraft-machinability/publish.py --plugin moldability --commit <main commit> --tag v0.1.0 --notes notes.md
# Then publish:
python3 -I release/solidcraft-machinability/publish.py --plugin moldability --commit <main commit> --tag v0.1.0 --notes notes.md --go
```

For the first release, the repository `mkinney/solidcraft-moldability` was empty, so the run cloned
it; each run fills it with the reviewed files of `release/solidcraft-moldability/repo/` and the LICENSE, sets
`source.toml` and the changelog section, checks that only the allowed files are there with no
secret or local path, pushes `main` and the tag, waits for the release workflow and checks the
published release: exactly one asset, `moldability-0.1.0.zip`, with GitHub's digest. The
repository's `main` only ever gets files from a merged CamCraftLabs commit through this script.
The tag run waits for the owner's approval of the `release` job (the environment's reviewer).

A run that stops halfway is started again with the same command; the cases are in
[machinability-plugin-release.md](machinability-plugin-release.md) ("When a release stops
halfway"). When the script refuses with "check the release by hand", it points here.

After `v0.1.0` is out, check it the way a user gets it: **Preferences > Plugins > Install from
URL…**, `mkinney/solidcraft-moldability`, then **Moldability** on the Inspect tab on a part. The
update path (one release to the next) runs with the second release: `publish.py --plugin
moldability` runs it itself, and on its own it is
`python3 -I release/solidcraft-machinability/dry_run.py mkinney/solidcraft-moldability v0.1.0 <new tag> --plugin moldability`
(without `--plugin moldability` it looks for the machinability plugin and fails).

## Workshop listing

The SolidCraft Workshop lists Moldability from `solidcraft-workshop.json` at the root of
`mkinney/solidcraft-moldability`'s default branch. `publish.py --plugin moldability` writes that file
for each release from the package's `plugin.json` and checks it against the Workshop's rules, so
the release no longer deletes it (CamCraftLabs#558; fields, sources and checks:
[machinability-plugin-release.md](machinability-plugin-release.md), "Workshop listing"). Moldability's
text for the Workshop (`summary`, `category`, `tags`) is `META["moldability"]` in
`release/solidcraft-machinability/workshop.py`, and its permissions come from `plugin.json`
(`commands:file`, `files:read`, `files:write`; no clock).

**Cover, gallery and page.** `release/solidcraft-moldability/repo/docs/cover.png` is the panel on
the sample part below (the count and the first rows in view), 1200 x 900, cropped to the window
below SolidCraft's top bar (no logo, no account name, no path); it is also the README's first
picture (it was `05-checked-count-and-findings.png`, a byte-for-byte copy, until the Workshop page
of the listing study). The gallery after it is `workshop.GALLERY["moldability"]`: the README's
pictures 07, 06, 08 and 09, which are 1200 x 900 too. The Workshop's About tab is
`repo/docs/workshop.md` (`workshop.DESCRIPTION`): the cover, then one section and one picture per
feature, in the gallery's order. The release lists the cover first, then the gallery, each as an
`image`; the tests refuse a listed picture that is not 4:3 and at least 1200 x 900, a picture of the
page that is not listed or out of order, a relative link on the page, a cover without its `EXTRAS`
entry and a damaged PNG (`test_workshop.py`, `test_publish_plugins.py`).
SolidCraft is opened only from a desk session or with the owner's leave for the job (see below).

## README screenshots

Seven pictures of the plugin in SolidCraft, the set of the machinability README (CamCraftLabs#431).
Picture 02 was taken on 2026-12-16 in SolidCraft 0.65.0. The other six were taken again on
2026-12-19 in SolidCraft 0.68.0 (macOS) with the plugin's `v0.3.0` release (CamCraftLabs#708), an
empty work folder, and the dialog's defaults (injection, PP, pull +Z). The window was 1600 x 1366
points with the Browser folded, the origin hidden, the plugin's panel floating at 600 x 1184 points and
the machinability panel off, so the panel header names Moldability; the five model pictures are the
window below the top bar and ribbon, scaled to 1200 x 900, and the two install pictures are cropped
to their dialog. Open the SolidCraft window only from a desk session with a screen, or from a job
the owner allowed to, never from another background job (it crashed SolidCraft there). Retake
them in a build that offers **Install from URL…**: every build this plugin supports does, except the
Mac App Store build (CamCraftLabs#307), and the picture `02` is that dialog.

The sample part of the cover, 06 and 07 is made in SolidCraft (mm) from `solid.box` 80 x 50 x 22 at
(-40, -25, 0), a `cut` box 76 x 46 x 21 at (-38, -23, 2) (2 mm walls, open top), a `join` cylinder
D12 x 15 at (22, 0, 1) with a `cut` D3 x 20 at (22, 0, -1) (a boss), a `join` box 36 x 2 x 15 at
(-34, -1, 1) (a rib) and a `cut` box 12 x 4 x 6 at (-6, 22, 9) (a window in the +Y wall): 10
findings. 08 and 09 are `tools/mold-parts/wall.json` and `clean.json`.

| File in `release/solidcraft-moldability/repo/docs/images/` | What to do | What it must show |
|---|---|---|
| `02-install-from-github.png` | Type the repository in the install dialog | The dialog with `mkinney/solidcraft-moldability` |
| `03-permission-screen.png` | **Review package** | The version, the `file` command group and the folder request; not the chosen folder's path |
| `../cover.png` (the README's first picture, the Workshop cover) | The sample part, **Moldability** | The panel with the count (10 findings) and the first rows |
| `06-draft-marked-on-model.png` | The sample part, click the inside draft finding | Its faces selected |
| `07-undercut-marked-on-model.png` | The sample part, click the undercut finding | Its faces selected (the sides of the window in the wall) |
| `08-thin-wall-marked-on-model.png` | `wall.json`, click the wall finding | The finding's faces selected |
| `09-clean-part-no-problems.png` | `clean.json` | "No problems found for this process, material and pull." |

The list has no "fix applied" picture yet. Save PNGs at most 1600 pixels wide (the machinability
set is 1400 wide), with no account name, private file or path in view; crop the install pictures to
their dialog.

The seven files and this text are in `release/solidcraft-moldability/repo/`. For a retake, replace
them in one pull request. The tests
(`release/solidcraft-machinability/test_publish_plugins.py`) refuse a part of the set, a picture
that the README does not show, and one without alt text.

In the README, before `## Install`:

```markdown
![A part checked in SolidCraft: the count and the findings, most serious first](docs/cover.png)

| | |
|---|---|
| ![Draft finding: the faces without enough draft marked on the model](docs/images/06-draft-marked-on-model.png) | ![Undercut finding: the faces the pull cannot release marked on the model](docs/images/07-undercut-marked-on-model.png) |
| Faces without enough draft. | Faces that the pull cannot release. |
| ![Wall finding: the thin wall marked on the model](docs/images/08-thin-wall-marked-on-model.png) | ![A clean part: no problems found](docs/images/09-clean-part-no-problems.png) |
| A wall thinner than the material's range. | A part with nothing to fix. |
```

Under steps 2 and 3 of `## Install`:

```markdown
   ![The install dialog with mkinney/solidcraft-moldability](docs/images/02-install-from-github.png)

   ![The review screen: what the plugin asks for](docs/images/03-permission-screen.png)
```

The pictures reach the plugin's repository with the next `publish.py --plugin moldability` run. That
run needs a version newer than the published one.

Check list for a retake (tick each in the pull request that replaces the pictures):

- [ ] Plugin installed from the `v0.1.0` release, not from a local build.
- [ ] Seven PNGs, the names of the table, each at most 1600 pixels wide.
- [ ] Looked at each picture at full size: no account name, private file, folder path or host name.
- [ ] The README text above added; `python3 -I -m unittest discover -s release/solidcraft-machinability -p 'test_*.py'`
      and `cargo test -p plugin-release` pass.
- [ ] After the merge: the next `publish.py --plugin moldability` run, and the pictures show on the
      plugin repository's page.

Other plugins may call `moldability.check` and `moldability.fix-draft` using the
[versioned reply contract](tools/moldability-reply.md), which includes a CLI
caller that checks installation and approvals first.
