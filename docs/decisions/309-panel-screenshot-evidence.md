## CamCraftLabs#309 - the panel screenshots of this PR, and how they were taken

**Decided.** The PR carries four screenshots taken 2026-12-11 in SolidCraft 0.61.0: the panel of
the slot plate of CamCraftLabs#263 and the panel of the demo part of CamCraftLabs#267, each as a
crop of the docked panel and as the whole window, under `docs/panel/`. They were taken headless on
the test host `tank` (the host of the #319 and #384 sessions), under Xvfb, through SolidCraft's
control channel. The plugin run is this branch's build, installed with `plugin.install` and the
same approvals the Install screen gives (the `file` command group, the `work-folder-for-step-export`
folder, 512 MiB). The parts are the repository's own
`tools/solidcraft-parts/designs/slot_plate.sc` and `machinability_demo.sc`. The panel was resized
to 900 pt with `panel.resize`, because a fresh Linux install opens it at about 300 pt and clips it
(the host bug the #319 tank report records). The host was then put back to the released 0.2.0 with
its original grant, and the scratch folder was deleted.

**Why.** The Done means of #309 ask for panel screenshots on those two parts, and the issue has
waited for them since 2026-12-10. The owner's Mac cannot be driven from this sandbox: launching
the app from the shell aborts in HIServices `RegisterApplication`, and LaunchServices refuses the
bundle (`kLSNoExecutableErr`); #307, #311, #317 and #320 each concluded that clicking through the
owner's CAD app is the owner's action. The headless Linux host is the method #319 and #384 already
used, and its shots show every word the plugin sets: the score line above the status ("Score 39 of
100: impossible on 3-axis as designed."), the grouped row ("Sharp inside corner: 72 places,
-31.2 points"), the page's severity words ("Cannot be made as designed"), the fix area, the Log
tab, and the ribbon's "Rate", "Fix corners" and "Fix finding". The demo part shows all of #267's
finding kinds in one list.

**Dropped.** A rendered mock of the panel (not a screenshot of the real one; #307 dropped the
same); waiting for the owner's desktop screenshots (the issue has waited a day for them, and the
owner's own #319 flow shows the shots can be taken without the owner); installing this branch's
build on the owner's Mac (it is not a release, and the Mac cannot be driven from here); leaving
the development build on `tank` (the host keeps the released 0.2.0 and its original grant, as
found).

**Cost to change.** A new screenshot replaces the four PNGs under `docs/panel/`, the links in
`docs/machinability-plugin.md` and this file. The crop box is the docked panel rectangle of a
2560x1600 window at scale 1 (x 1650-2552); the slot-plate crop is trimmed to its content
(y 160-940). Re-shooting needs the control-channel recipe in the PR body: install the branch's zip
with `plugin.install`'s dry-run hashes and the Install approvals, `doc.open` the part in a new
tab, `plugin.run` the `rate` entry with no settings, `ui.screenshot`.
