---
issue: 93
summary: "camcraft-audit: ten more project rules from data that CamCraft's project file now carries (posted rapids through solid stock, fixture strikes, a path longer than an axis stroke, post against machine, hole depth against stick-out, a plunge with a tool that does not cut at its centre, the same cut twice, spot/drill/tap order, and the exported setup sheet and its run time against the project through a new `sheet` argument); each reports only what is certain, so a clean answer is not a proof; suppressed operations and the certified links of a 3D finish are no longer reported; the in-CamCraft run stays open in CamCraftLabs#162"
---

## CamCraftLabs#93 - the rest of the audit rules: the path, the fixture, the machine and the setup sheet

**Decided.** Ten rules for the parts of the owner's table that had none, each with a seeded fault in `crates/camcraft-audit/tests/every_rule.rs` and its near, clean cases in `tests/path_rules.rs`:

- `PRJ-NC-04` (`src/rapids.rs`): a posted rapid whose tool tip runs through stock that no earlier cut of the program can have opened. This is the issue's "rapids near the stock", which no earlier decision had settled.
- `PRJ-SET-07` (`src/envelope.rs`): a cached path through a fixture of the same setup. `PRJ-SET-08`: a path longer than the whole stroke of a machine axis. `PRJ-SET-09`: another named post than the machine file's (a note).
- `PRJ-TOOL-07`, `PRJ-OPS-06`, `-07`, `-08` (`src/op_rules.rs`): a hole deeper than the tool's stick-out, a straight plunge into solid with a tool that does not cut at its centre, the same cut twice, and spot, drill and tap in the wrong order.
- `PRJ-DOC-04`, `-05` (`src/sheet.rs`): the exported setup sheet, a new optional `sheet` argument of `audit_project`, against the project, and its run time against the project's cached paths.

Every limit is the project's own data, or the sheet's own published rule for its time. No rule has a limit from outside.

**A check that can pass a bad program.** The new checks report only what is certain, so a clean answer is not a proof:

- `PRJ-NC-04` counts a place as opened when a tool passed within its radius (and 0.05 mm) at that height or lower. A ball or a tapered tool removes less than that. It looks at the tip and not at the holder. It is off for a machine with an inverted axis: CamCraft posts that program mirrored, and the check does not mirror it back.
- `PRJ-SET-07` tests points 1 mm apart, on the tool's axis and, for a flat end mill, on 16 points of its rim over the flutes. A thin clamp beside a ball nose, or in the way of the holder, can be missed.
- `PRJ-SET-08` does not know where the part sits on the table. A part placed too near the end of an axis is not found.
- `PRJ-OPS-08` compares the holes of one setup only: the same X and Y in another setup is another hole, and an earlier drill there does not excuse a tap here. An earlier operation that names no setup, in a project with several, may be in this one, so it does excuse it.
- `PRJ-DOC-04` needs each setup's own work zero on that setup's page, and every zero on the sheet in the project. It compares the zero's place, not its rotation or a flipped axis. An offset that no setup uses is on no sheet and is not reported.
- A path that is not cached, or cached packed, is not judged.

Two older rules change. A suppressed operation is no longer reported as missing from the program (`PRJ-NC-01`): CamCraft leaves it out on purpose. `PRJ-NC-03` is off for a 3D finish: its links now stop just above the stock that CamCraft has certified under them (CamCraft #5837), and the rule reported 37 of them on the catalog project `3d/rough-finish`. `PRJ-NC-04` still judges those rapids.

**Why.** [19-remaining-project-rules.md](19-remaining-project-rules.md) dropped several of these for want of data. On CamCraft main `f35e20faf` the data is there: a fixture is a model with a `fixture` mark and its facets, a tool states its flutes, its shank below the holder and the holder's `projection`, `center_cutting: false` says that a tool cannot plunge, a machine file states its `post`, and the setup sheet is an export with a fixed text layout. Machine travel was dropped because the part cannot be placed in the machine's frame; a path longer than the stroke needs no placement.

The run over CamCraft `f35e20faf` (25 projects under `examples/`, 2 tester kits, each with the sheet that CamCraft's own code rendered) gives no finding.

**Dropped.**

- *Tolerance against the finish wanted; surface speed and chip load against a range.* Still no cited table in the repository.
- *A smaller tool in place of one used only once.* Measured before: it fires on 3 of 19 catalog projects, each time on a deliberate choice.
- *Unreached areas in the project audit.* `audit_toolpath` finds leftover stock with the real geometry.
- *The part's place on the machine's table.* The project does not state it.
- *Stick-outs on the setup sheet.* The sheet does not print them.
- *Unpacking `cache_gz`.* It needs a new dependency; the checks stay off instead.
- *Changing `audit_project::audit`.* The Discord bot calls it; the sheet has its own entry, `sheet::audit`, around it.

The recorded run inside a real CamCraft is not a rule and stays open (CamCraftLabs#162): on `f35e20faf` nothing in the app starts an external server yet (CamCraft #3813).

**Cost to change.** Each rule is one function. The setup-sheet reader follows the text layout of CamCraft's `setup_sheet` module; a changed layout shows in the catalog check, which reads a `<name>.sheet.txt` beside each project.
