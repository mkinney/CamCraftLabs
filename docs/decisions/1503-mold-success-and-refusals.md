---
issue: 1503
summary: "Make mold keeps its success line until the design changes, machines without a known nozzle seat say so before the press, refusals name what the dialogs show, and a name that a refusal offers is taken when it is typed back"
---

## CamCraftLabs#1503 - the success line stays, and refusals speak the dialog's names

**Decided.** The success line uses #1499's record of the made mold (`moldability-plugin`
`stale::Made`: the shape of the finished mold and what the button said). A press on the mold (Show
all, a line that opens, a step, a fix, Make mold) draws no panel: the status keeps what was made and
says to press Undo first (`Last::pressed`). A panel of the part that is drawn again keeps the made
mold (`Last::drawn`), so a redo is that mold again; a check of another shape forgets it. A machine
gets a nozzle seat only from its maker's data (`mold::make_feed::seat_of`, never a guess): the
Settings machine list marks the machines whose data gives no seat ("(no known nozzle seat)"), the
tab Mold has the same notice under "Missing before a mold can be made" with **Make mold** grey
(`make.about.noseat`, `mold_tab::missing`), and the refusal names
the machine by its name and lists the machines whose data gives a seat. A material that does not go
with the process is refused with the material's name, the process's name as processes.json shows
it, and the materials that do go with it (`make.takes`,
`cast_check.material_choices`). The plugin asks `mold::settings::goes_with` before it reads the
material, for each process of the dialog, with the dialog's own title of the process ("Injection
molding").

A name that a refusal offers is taken when it is typed back. One rule reads it
(`machinability::named`): the id first, then the shown name, then a shop name, each without regard
to case, and with a space or `_` read as `-`. The materials of Machinability and the materials,
processes and machines of Mold are read by it on the command line, in MCP, on the web pages and in
the settings of both plugins; ids work as before, and what is kept or replied is the id. So the
command line and MCP show the same refusals as the panel: most list names, and those that list ids
(`material.choice`, `roto.takes`, `rubber.takes`, `press.unknown`, `check.process`,
`make.mold_takes`) still do. A shown name is in the language of the refusal, and so is the name that
is taken. A shop name that several materials share ("sheet metal", "garolite") is refused with the
names of all of them (`material.shared`): the first one would rate a steel sheet as aluminium
without a word. SolidCraft itself checks the lists of the `rate` and `check` dialogs before a plugin
runs, and it takes and offers ids there; that is not ours to change here.

The dialog's
casting processes show the processes.json names, not their ids, and the reference-row refusal
(`make_cast.reference`, which the dialog's gravity-sand and gravity-plaster processes meet) names
the processes by their processes.json names too. Machinability's Edit intent takes a
material by the same rule and a machine by the title
Settings shows, refuses with those names and titles, and its machine field offers the titles; the
unknown-material refusal lists the material names.

**Why.** The window test of #1499 at SolidCraft 0.75.0 (points 3, 4 and 15) met three faults: the
listener replaced Make mold's success line at once, because the mold is a new shape; 13 of the 16
machines of the Settings were offered and then refused by the press (only `morgan-g100t`,
`tormach` and `pim-150a` have a seat in `data/mold/machines/`); and the refusals carried internal
names (`machines.json`, `nozzle_radius`, `seat_none`) and ids (`pp`, `gravity-sand`) instead of the
names of the dialogs. The issue allows the notice before the press "in the list of the dialog, or as
a line under 'Missing before a mold can be made' in the tab Mold with Make mold grey": this has both.

**Dropped.** This PR's own record of the made mold (`made`, `made_status`): #1499 merged first with
one. `make.no_material` and `make.no_process` (they echo the user's own unknown value; a dialog choice
is always one of the table, so a panel user cannot meet them), `cast_check.not_metal` and
`cast_check.process_choices` (the process comes from the dialog's choices, so the panel cannot meet
them), `summary.process` (a report page, not a refusal), and the `make.refused` rule ids (the
vocabulary of the user-visible findings). The `mold fit:` job-validation texts keep their ids: they
belong to the `mold fit` tool, and the panel never builds a fit job. Edit intent still accepts a
material id or a machine id for an agent. A second set of texts with ids for the command line and
MCP: two texts for one refusal in every language, where one lookup serves both.

**Cost to change.** The record is #1499's; a later change to it touches `to_json`/`from_json` and
the tests of `stale.rs` and `made.rs`. A machine gets a seat only by
adding its maker's sizes to `data/mold/machines/`; no code change follows. The titles
`choice.machine.noseat` and `make.about.noseat` exist in the 15 locales of the plugin, so rewording
them is a translation job.
