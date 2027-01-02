# mold check

`mold check` reads a part and a pull direction and reports what will make the part hard or impossible to injection mold. The findings use the shared form (CamCraftLabs#34). Issue: CamCraftLabs#232; parent CamCraftLabs#226; research and rule list: [decisions/226-mold-research.md](decisions/226-mold-research.md).

It reuses machinability's code: the reader (STEP through the OpenCascade container, SolidCraft designs through SolidCraft headless, or a stored reader `.json`), the mesh and ray casting, the surface samples, the cylinder groups, and the rule form of `data/machinability/rules.json`.

## Use

```sh
docker build -t camcraftlabs-step-reader tools/step-reader    # once, for STEP files
cargo build --release -p mold
target/release/mold check data/mold/parts/strip.step
target/release/mold check part.step --pull -y --parting 12 --material abs --texture 0.05:F3,F7
target/release/mold check data/mold/parts/draft.step --draft-script draft.json
target/release/mold check data/mold/parts/undercut.step --side-action +y
target/release/mold check data/mold/parts/hole_edge.step --glass-filled --threaded F6
target/release/mold mcp        # MCP server on stdio, tool check_part
```

| Option | Meaning | Default |
|---|---|---|
| `--pull` | The way the moving half leaves the part: `+z`, `-x`, `y` ... or `X,Y,Z` | `+z` |
| `--parting` | Height of the flat parting plane along the pull, in mm | the lowest point of the part, or the top of a lower-edge rounding or of walls that lean outward (below) |
| `--material` | `pp`, `hdpe`, `ldpe`, `ps` or `abs`, or an engineering resin (CamCraftLabs#609): `pom` (acetal), `pa66`, `pa66-gf`, `pa6`, `pa6-gf` (nylon, unfilled and glass-filled), `pc` or `tpu` (`data/mold/materials.json`). The glass-filled grades need at least 1 deg of draft on every face along the pull, and a sharp inside corner gets their note on L and U bends. The engineering resins have no wall range in the table yet, so their wall is not checked (a note says so, `OPEN-RESIN-WALL`; the ranges found are proposed in `docs/decisions/588-moldability-sources.md`), and unfilled `pa66` strips no undercut (`OPEN-PA66-STRIP`). `mold make` takes the first five only | `pp` |
| `--texture` | Texture depth in mm, and optionally the textured faces: `0.05` or `0.05:F3,F7` | no texture |
| `--side-action` | The way a side action (slide) leaves the part, across the pull, as `--pull` takes it: `+y`, `X,Y,Z`. Give it more than once, or as `+y;-x`. An undercut that one of them frees is the costed `MOLD-SIDE-ACTION` instead of `MOLD-UNDERCUT` (CamCraftLabs#569). A direction within about 1 degree of the pull is refused. `mold make` draws no slide, so it refuses a side action | none |
| `--shutoff` | The shut-off faces of a stepped parting line, where core and cavity steel meet across the step: `F3,F7`. Each is checked for its angle to the pull (MOLD-DRAFT-SHUTOFF), not for draft. The check models one flat parting plane and finds no step itself, so you name the faces (CamCraftLabs#623). Injection only | none (a flat parting line) |
| `--glass-filled` | The plastic carries glass fibre: a MOLD-HOLE-EDGE finding is costly, not a note. A flag with no value. `pa66-gf` and `pa6-gf` count as filled already (their row has `glass_filled`); the flag is for a filled grade that is not in the table (CamCraftLabs#613) | unfilled, or the grade of `--material` |
| `--threaded` | The wall faces of threaded holes: `F6` or `6,9`. Such a hole needs a web of 3 x its diameter. A face that is not the wall of a hole is refused | none |
| `--snap` | A picked straight snap-fit arm, by its faces: `F3,F4,F5`. Give it once for each arm, or as `F3,F4;F9,F10`. `MOLD-SNAP` measures the arm and gives its bending strain (CamCraftLabs#615) | none |
| `--thread` | A molded thread, marked by the face of its cylinder and its pitch in mm: `F8:1.5`, `F3,F4:3`. Give it more than once, or as `F3:3;F9:0.5`. The rest of a split cylinder is taken with the marked face. Helices are not detected (CamCraftLabs#644). `mold make` refuses a thread that needs a slide or a core | none |
| `--flow-leader` | The faces of an intended flow leader (a thicker channel from the gate), as `F3,F7`: they are left out of `MOLD-WALL-VAR` (CamCraftLabs#649). A face that measures no wall is refused | none |
| `--format` | `text`, `json` or `markdown` | `text` |
| `--draft-script` | Write the offered draft as a SolidCraft command script (`{"note", "commands"}` of `solid.draft` steps); an error if there is no draft finding | none |

The MCP tool `check_part` takes `path`, `pull` (a string or `[x, y, z]`), `parting`, `material`, `texture_depth`, `texture_faces`, `side_actions` (a text such as `"+y;-x"`, or a list of them), `glass_filled` (true or false), `threaded_faces` (a list of face ids), `snap_arms` (a text such as `"F3,F4;F9,F10"`, or a list of them), `threads` (a text such as `"F8:1.5;F9:3"`) and `flow_leaders` (a list of face ids), and returns the JSON form: `report` (the findings), `nominal_wall`, `parting`, `marks` (rule, faces and point of each finding, in the same order) and `draft_script`.

Exit code 2 means an error (a file that cannot be read, a bad option). Findings do not change the exit code.

With no `--parting`, the plane stands at the part's lowest point; when an edge rounding or chamfer
holds the part there and a plane at its top frees it, the plane is raised to the top of that
rounding (CamCraftLabs#971, [decisions/971-rounded-lower-edge-parting.md](decisions/971-rounded-lower-edge-parting.md)). A side hole above the rounding, a straight through hole and a recess in the bottom no deeper than the rounding is high do not stop the raise; a deeper recess and a hole that opens upward do not stop it either (a core goes through the plane there, CamCraftLabs#1670, below); a recess or a wall that the raised plane would hold, and that starts under it, does, and the rounding is then reported next to it. A stepped recess whose upper faces start at or above the top of the rounding does not stop it: those faces are held at either height and stay reported (CamCraftLabs#1071, [decisions/1071-default-parting-holes.md](decisions/1071-default-parting-holes.md)). The chord of the mesh at the tangent rim of the rounding does not stop the raise either: a sample of the rounding within one sampling spacing of the plane is the mesh, not a hook (CamCraftLabs#1173, [decisions/1173-raised-round-parts.md](decisions/1173-raised-round-parts.md)). The check says so in a note, and `parting_raised` in the JSON gives the height it had, the height it has, and the faces of the rounding. A flat-bottomed part with a sharp edge keeps the lowest point when its walls are upright or close inward: a straight side within 15 degrees of the pull is a wall, not a chamfer, and a rounding or chamfer must have a wall that rises above it. A real undercut (a side hole, a hook) is reported at the raised plane too.

**Walls that lean outward** (a tray, a cup or a bin that is widest at its rim, CamCraftLabs#1670, [decisions/1670-leaning-walls.md](decisions/1670-leaning-walls.md)). When sides of the part lean outward from the bottom up, the default plane goes to their top, if that frees all of them and holds no face that was free. With a flange at the rim that is the underside of the flange. The note says so, and `parting_raised` has `leaning`. What is still held there, such as a side hole, is reported.

**Cores through the parting plane.** A face above the plane leaves along the pull and a face below it against the pull. In an opening that the part closes all round at the plane, the steel may also stand on the other half: the inside of a tray that parts at its rim, or a recess in a flat bottom, also when the plane is typed. Such a face is no undercut when it can leave that way, and its draft is measured along that way. The JSON lists these faces as `core_faces`. A bore that leans from the pull stays an undercut, because each half would have to form one side of it. `mold make` splits the block at one flat plane, which would leave such a core loose in the wrong half, so it refuses these parts and says why. Casting, rotational and rubber molding keep the plain rule.

Inside SolidCraft the same check runs as the **Moldability** plugin (CamCraftLabs#371): [moldability-plugin.md](moldability-plugin.md).

## In the browser

https://labs.craftydevs.org/moldability/ runs the part checks on a STEP or STL file or a SolidCraft design in the browser (CamCraftLabs#428, CamCraftLabs#430; decisions [428](decisions/428-moldability-web.md), [430](decisions/430-moldability-designs.md)). Nothing is uploaded. `crates/moldability-web` is the WebAssembly module and the page; the 3D view, the finding cards and the style are the machinability page's files, copied by `build.sh`.

```sh
sh crates/machinability-sc/build.sh target/labs/machinability/design-reader      # the design reader (its first build takes long; machinability.md says what it needs)
sh crates/moldability-web/build.sh target/labs/moldability
cargo build -p mold --release
node crates/moldability-web/web/test.mjs target/labs/moldability target/release/mold   # every case, against the command-line tool
node crates/moldability-web/web/test-designs.mjs target/labs target/release/mold       # every case as a SolidCraft design, against its STEP export
node crates/moldability-web/web/smoke.mjs target/labs --no-bar                         # in headless Chrome (a part from a link needs the network)
```

- The settings are those of `mold check`: process, material, pull, parting plane height and one texture depth for every face.
- **STL** holds triangles only. The reader joins equal corners, refuses a mesh that is not closed, joins flat neighbours into one face, and finds cylinders in strips of at least 3 flats with steps of at most 35 degrees that lie on one circle and turn by at least 10 degrees. A cone (a drafted round wall), a ball, a fillet ring or a freeform wall stays as it is: draft, undercuts and walls are measured on it, but it is not found as a boss or an inside radius. The file names no unit: millimetres, or inches when chosen.
- **SolidCraft designs** (`.sc`, `.solidcraft`; CamCraftLabs#430) are made into STEP in the browser by SolidCraft's own engine, and the STEP is checked like a dropped one, so a design gives the findings of its STEP export. The reader is the one of the machinability page ([machinability.md](machinability.md#in-the-browser)), fetched with the first design and not before. A broken design gives a plain error. The mold settings are those of the page; the [plugin](moldability-plugin.md) checks the open design, which keeps its parameters.
- **A part from a link**: the link box, or `https://labs.craftydevs.org/moldability/?url=<link>`, as on the machinability page (CamCraftLabs#429): public https files only, no cookies, and a site that refuses the request gets "download it, then drop it here".
- Files of every kind are read up to 64 MB (CamCraftLabs#379).
- No mold is planned: that needs a machine (`mold make`).

`examples/` has a report for each case of `data/mold/expected.json`, made by `mold render --page` on every site build (`scripts/site/moldability_examples.py`).

## Score and verdict

Each check gives one of three verdicts, in the CLI (text, markdown and the `rating` field of the
JSON), the MCP reply, the plugin panel and the web page:

| Verdict | When | Score |
|---|---|---|
| `ready` | only notes, or no findings | 100 |
| `costly` | at least one costly finding, none that stops the part | 100 less the points of each rule |
| `cannot_be_made` | at least one finding that says the part cannot be made as designed | none |

The first costly finding of a rule takes 8 points, each further one of that rule 2, and one rule
takes at most 16. Notes take none. The weights are in `data/mold/score.json`. They are our own
choice, not an industry standard: the books give cost factors, not one score. The score ranks
the findings of this check only; it does not estimate the price of a mold.

## Rules

The rules, their texts, sources and limits are in `data/mold/rules/`, one file per rule, from the rule table of CamCraftLabs#231 (its pages re-checked from the books there). The rules of the part check (`part_check` in the file) carry a `limits` map that the part check reads by name; the other rules of the table are not checked on a part yet. A test reads every limit key from the code, so no limit in the table is unused. The plastics' wall range and strip limit are the `wall` and `strip_undercut` values of the plastic rows of `data/mold/materials.json`.

One file per rule, in [mold-rules/](mold-rules/) (CamCraftLabs#695).

### Casting: hot spots where walls meet

With a gravity casting process, `CAST-JUNCTION` (CamCraftLabs#646, [decisions/646-cast-junction.md](decisions/646-cast-junction.md)) compares the largest circle that fits where walls meet with the thickest of those walls (the inscribed-circle method of the US Navy Foundry Manual and Campbell). Above 1.2 x it is costly: the junction freezes last and can shrink inside. Two walls at an angle are an L, three a T, four or more an X; for an X the first fix is to stagger the walls into two T junctions or to core the crossing.

- The part is cut square to each straight inside corner (a sharp edge or a rounding) at three places along it, and the circle is found on the outline of the cut, not on samples. The cuts of one junction are one finding.
- Equal walls in a T give 1.25 x with sharp corners, 1.31 x with R0.5 and 1.5 x with R2 on a 4 mm wall: a larger fillet makes the hot spot larger. A joining wall of about 0.6 x the other with an R0.8 fillet gives 1.18 x, which is no finding.
- A junction within 2 x the section of a feeder that `CAST-RISER` asks for, measured across the pull, counts as fed.
- `mold make` makes the same comparison where its risers and ingates stand on the part. One planted on a wall that runs past it on both sides is a T; one on the end of a section is not.
- Not seen: a junction along a curve (a round boss on a plate), which is `CAST-RISER`'s when it is thick, and one whose walls are shorter than 2.5 circle radii.

### Casting: a core that floats, and the way of the feed

These follow the practice of an experienced founder, set beside other sources (CamCraftLabs#1406, [decisions/1406-casting-practice.md](decisions/1406-casting-practice.md)).

- `CAST-CORE-FLOAT` (sand only): a hollow that neither half of the mold reaches needs a sand core, and the metal lifts it. The finding gives the lift in grams: the volume of the core times the density of the metal less that of rammed sand. Channels that meet are one core.
  - Costly: a core with no opening, or one with a free end that reaches further in than its openings are wide. The end is free when the middle of the core does not lie between two openings, such as with one opening, or with two in the same wall. Otherwise it is a note.
  - Not reported: a lift under 10 g; a hole narrower than 19 mm, which is drilled after casting, also when it bends and cannot be drilled in one go; a space that is open to the side, such as the one between two flanges, which is a part of the mold; and a hollow with metal above and below less than a third of it, such as a pocket with a small groove in its wall.
  - Not seen: a hollow thinner across the pull than the distance between two rays, which is 0.5 mm, and more for a part over about 70 x 70 mm (2.1 mm for 300 x 300 mm).
- `CAST-RISER` asks for a feeder on each thick section: on a face of it that looks up the pull, or on the free top straight above it when the metal on the way up is nowhere under 0.8 of the section, such as the top of each of two bosses (CamCraftLabs#1424). Sections with one top face share a feeder within 2 x the section. `mold make` stands a riser there.
- `CAST-THIN-SAND` (sand only): a note with no points, where the sand between two metal faces is under 0.9 of the metal on each side. It gives both thicknesses and the place to push a vent ([decisions/1406-thin-sand.md](decisions/1406-thin-sand.md)).
  - Not reported: a gap less than twice as wide or as deep as it is thick, such as a groove or a hole, and a gap under 1 mm.
- `CAST-RISER`, for a thick section that no open riser can stand on: the finding also gives the way through the metal from the best place for a feeder, with its narrowest place, or says that the way never gets thinner. The voxels of this search are square to the part's largest sides, so a turn of the part about the pull changes nothing. It says nothing of the way when a wall on it is under about three voxels across (a voxel is about 3 mm for 300 x 200 x 150 mm), or when the narrowest place is 0.8 to 0.95 of the thick section. The way is measured at least every 0.5 mm, so a lower neck than that can be missed.
- `CAST-JUNCTION`, for a T: the finding also says that a lug or rib as thick as its wall can leave a dimple on the other side, and that this comes from the part.
- `CAST-DRAFT`, for an inside face that needs 5 deg or less: the finding also says that the casting shrinks onto that face. The limits are the same for inside and outside faces.

### Casting: a thin section far from a feeder

This is the practice of one founder, with no second source beside it, so it is a note that takes no points and changes no verdict (CamCraftLabs#1406, [decisions/1406-thin-feed.md](decisions/1406-thin-feed.md)).

- `CAST-THIN-FEED` (sand and metal molds): the thinnest section that is under half the section of the thickest feeder place and has no feeder on its face or within twice that feeder's section. The advice is to pad it thicker, all the way up to the feeder, so that the feed metal can reach it. The reach is the feeding distance in aluminium of `CAST-RISER`, used for Zamak too. The note gives the thickness under which a section counts as thin.
  - A part with no thick section has no `CAST-RISER` note. The rule then measures from the heaviest place that a feeder can stand on, so it can speak on such a part too.
  - The rule follows the way through the metal from the thin section to the feeder (CamCraftLabs#1537). It is silent when the metal gets thicker on that way early enough and gets clearly thinner nowhere, because such a part freezes in the right order. It is also silent when the way to the thick metal under the feeder is no longer than twice the section of that metal, such as in a flange along a thick bar. Thick metal with a thinner place between it and the feeder does not count as the metal under the feeder.
  - "Early enough": the thin run may be no longer than the thicker metal after it and the reach of the feeder (twice its section) together. So a short step or a fillet at the foot of the block does not silence the note on a long plate of one thickness. Metal counts as thicker in full from 1.25 times the thin section and in part below that, so a plate that is padded evenly up to the feeder gets no note, unless it is very long and hardly gets thicker. "Clearly thinner" is under 0.8 of what came before. These are our own choices.
  - The place where walls meet, such as the root of a rib along a plate, is no thicker section: metal under twice the walls beside it reads as these walls. This is our own choice too. With a rib thicker than the plate, the note can name the side of the rib and its thickness instead of the plate; the advice is the same.
  - Not reported: a section that a feeder stands on or near; every section but the thinnest, so a part gets one note; and every process but sand and metal molds.
  - Not seen: a thin run that is long, but not longer than the thicker metal after it and the reach together, such as 60 mm of 4 mm plate before a step and a 30 mm block. When the way cannot be followed, such as in a wall much thinner than the voxels of a large part, the note speaks as it would for a plate of one thickness. A thin section shorter than the spacing of the face samples can fall between them.

### Casting: advice for the first pour

For `gravity-sand`, `gravity-permanent` and `zamak-gravity`, the page and the [plugin](moldability-plugin.md) end with "Before you pour" (CamCraftLabs#1406, [decisions/1406-pour-advice.md](decisions/1406-pour-advice.md)): six safety lines, then the steps in the order of work, from the feeder to opening the mold. A click on a line opens the reason and the sources. The steps are the same for every part of a process: they are no findings and change no score.

- Where sources differ, the step gives both sides. What rests on one founder's practice says so and links the place in the video.
- No step gives a pouring temperature.
- The command-line tool, MCP and the shop report do not have the steps. In code they are `mold::pour::advice`.

### Hints: gate, weld lines, vent

After the findings, an injection check gives hints (CamCraftLabs#571): advice only, in the shared finding form with the rule's source, kept apart from the findings (`hints` and `hint_marks` in the JSON; the finding counts and `expected.json` do not include them). The text format prints them after the findings, the Markdown format under `## Hints`.

| Rule | Hint | How |
|---|---|---|
| `MOLD-GATE` | A suggested gate | Of the surface points within 90 % of the thickest section (measured on the voxels below: twice the largest distance to the outside met along the point's inward normal), the one nearest the middle of the part's volume; show faces (`--cosmetic`), textured faces and the points that MOLD-HINGE would call too near a marked living hinge (`--hinge`; 0.1 mm more, as the place is printed to 0.1 mm) are left out. A gate you set with `--gate` is reported with its section, costly when it is thinner than the thickest |
| `MOLD-WELD` | A weld line | Where the fronts of the fill estimate meet: behind a hole, round a boss's core hole, or between two gates (a meeting with neither is not reported: on the open box parts such meetings came from the voxel steps at the box's corners). Each with its flow length from the gate, its share of the longest path and the angle at which the fronts meet. Costly; a note (a meld line) above 135 deg; will fail on a `--load` face (hinge, snap, loaded wall); costly on a show face |
| `MOLD-VENT` | The last place to fill | The place the fronts reach last, where the air is trapped |

The fill estimate (`src/flow.rs`) is our approximation of Menges' flow-pattern method, not a flow simulation: the inside of the part as voxels (half the nominal wall, at most half the smallest hole radius, coarser so that there are at most about 80,000), filled from the gate along shortest paths with the speed scaled by the local thickness (twice the chamfer distance to the outside over the 26 neighbours; 0.25 to 4 times the speed in the nominal wall). A sharp inside corner reads as the thickest section, so on an open box the suggested gate is in a floor corner. Two neighbouring voxels are a meeting of fronts when they were filled from different gates, or when their flow directions (measured over 8 voxels of path) differ by more than 40 deg. Touching meetings are one weld line. When the fronts reach less than 90 % of the voxels (a wall thinner than the voxels, more than one body), a note says so and no weld line is given. The options `--gate X,Y,Z` (once per gate), `--cosmetic F1,F2` and `--load F1,F2` (MCP: `gates`, `cosmetic_faces`, `load_faces`) are checked when the command starts: a gate must lie on the part, a face must be one of the part's.

The blind-hole floor check follows closing faces (including floor fillets) at either end of round holes along the pull. A counterbore shoulder is left to the smaller bore's floor. It samples the floor along the pull, reports the least measured thickness, and marks the opposite faces it meets. Side-action holes are outside this check. Curved floors and opposite surfaces use their triangle mesh; very small local features can fall between samples. The nominal-wall note is our choice, not a severity given by the guide. The original source lead in CamCraftLabs#627 was not read; the equivalent recommendation was checked in DSM's *Design Guide: Performance and Value with Engineering Plastics*, printed p. 18, figure 38. Try the generated PP example:

```sh
cargo run -p mold -- check data/mold/test-parts/floor_note.brep.json --material pp --format json
```

### How the thickness is measured

The part is sampled on its surface (one sample per cell of the spacing; spacing at least 1 mm, coarser on big parts so that there are about 6000 samples). At each sample:

- the **ray** thickness is the length of the ray into the part, along the inward normal, to the first face that faces back;
- the **ball** thickness is the diameter of the largest ball that touches the sample and holds no other sample.

`MOLD-WALL-UNIFORM` takes samples of its own at the same spacing, which stay on the part when it moves or turns. On a part with a wider spacing, it measures again before it reports a step: the faces with a step, and the faces of the same kind and size, get finer samples (spaced as if the part had about 24000, never finer than the spacing you ask for). A step is reported when the finer samples find it. A step that only the samples of the other rules show is reported too, when no other step is within 5 mm of it. Without finer samples, the larger change of the two sets of samples counts; with them, the change is the one that the finer samples find, which can be smaller.

On a cylinder or cone, a step counts only when it is there on the true round surface too. The flat triangles of a small tube can make a permitted taper of 3.05 : 1 read a little steeper than 3 : 1; such a taper gives no finding. A taper of 2.98 : 1 is still over the limit.

A step that is the same on every copy of its faces about the pull axis is one row, with the number of places and all the faces. The check tries the turns from the largest down: every divisor of the numbers of copies of its faces, three or more (CamCraftLabs#1062). When the copies differ, for example arms of two thicknesses in turn, the smaller patterns are tried too, and equal steps keep a row for each thickness: ten arms of two thicknesses in turn give two rows of five places every 72 degrees, each with the faces of all five of its arms. The number of places is the number at which the step is measured over the tolerance, not the turns of the pattern it was looked for at (of the samples of the step, the one that is measured at the most places counts), and when the step measures different changes at those places the row gives the range as a like step rather than one same step. A row names a spacing ("every 72.0 degrees") only when the step is at every turn of its pattern; at only some of them it says "found at 11 places around the pull axis", as the places need not be evenly spaced. A smaller pattern is tried only when the copies differ: a step on the same walls that is under the tolerance at some copies is not given a smaller pattern of the copies where it is over. The check turns the step onto every copy of its faces and measures the wall there, so the row depends much less on where the samples fall and on the size of the part. Steps within 5 mm of each other can be one row, also through a thin wall: the row then names the faces of both and gives the larger change. A step in a face that goes round the axis is measured at 36 turns of 10 degrees: "36 places, every 10.0 degrees" is a step that goes all the way round, as far as these turns show.

A wall measure counts where the hit face faces back (the two normals oppose by 0.7 or more) and the ball is at least half the ray. The section is the smaller of the two. The **nominal wall** is the median of the wall measures. Near drafted or sloped edges the ray meets a slanted face and reads a wedge; the faces-back test keeps those samples from reading as a thickness change.

### Limits of the geometry

- One flat parting plane, square to the pull. A channel or a notch that is open to the side at the plane is held, because the core in it would need a stepped line. A flange or a ledge over upright walls does not move the default plane: type the height of its underside with `--parting`. Stepped parting lines are not modelled: the check finds no step, and the shut-off faces of a step are checked only when you name them (`--shutoff`). A side action is modelled only as the user names it (`--side-action`): the check does not choose one, does not check the draft of the faces the slide forms, and `mold make` does not draw the slide.
- Rib spacing is checked between parallel ribs on one level only; the space between a rib and a wall, and the height of the steel between ribs, are not checked.
- A rib between two walls that is as high as they are splits both walls and the floor, and is not found as a rib (no `MOLD-RIB`, no `MOLD-RIB-TIP`). For a resin with no known wall range, the thin edge of a rib is not checked; the height note says so.
- A boss joined to a wall or rib is found when it goes at least half round (our own choice); a less-than-half cylinder on a wall is not a boss, and a thick section there can show as MOLD-THICK.
- `MOLD-WALL-VAR` takes no main wall from a region under 5 % of the wall area, so a part made only of many small panels of different thickness gets no finding. Nor does a deep wall that tapers far by its required draft alone. The way through the part to a turned round in the inside corner of two walls (a torus smaller than the nominal wall) is no main wall; that needs the radius that the readers write for a STEP file (CamCraftLabs#1081), and a cylinder in such a corner still counts. The web page has no field for flow leaders.
- The wall of a hole is no inside corner, also in the bend of a bore and where the file writes it as B-spline faces (CamCraftLabs#1081). A hole whose wall is part cylinder and part freeform faces, or a bend that is cut off at a slant, can still get a false inside radius.
- Thickness and draft come from samples: a face smaller than the spacing can be missed.
- The verdict on an edge, sharp or tangent, is the angle of the two faces' exact surface normals at its middle, which both readers write for a STEP file (CamCraftLabs#1081); a crease is found there without a fit, and the same normals say whether it is an inside or an outside edge (an edge that runs out to nothing, with opposite normals, takes its side from the mesh). A B-rep without those normals, a stored `.brep.json` or a reader that writes none, falls back to the mesh fit of CamCraftLabs#1075 and #1079, and that fit loses creases on strongly bent splines and gives some tangent edges a false corner: of 24,191 random spline creases with every row on the surface it misses 437 of 1.5 to 3 degrees, 566 of 3 to 5, 1,026 of 5 to 10 and 65 over 10, and 1,012 that the build before CamCraftLabs#1075 found; and at 0.1 mm deflection it turns 22,721 of 27,897 tangent edges of strongly bent splines into false corners, where a step turns by up to 0.3 rad.
- Where the browser reader subdivides a boundary step it puts the new points on the step's straight chord, not on the surface, so a face and its neighbour meet without a gap (CamCraftLabs#258); a point of a freeform face can lie within the 0.1 mm deflection off the surface. Rounding noise no longer adds a point half way along a whole step of a freeform face (CamCraftLabs#1081), and the edge verdict does not read those points as surface points.
- A hook on a curved face that is one mesh row high is found when the row leans more than 11.5 degrees against the way out and a sample lands on it (not on a cone or a cylinder, whose sides are straight); a smaller lean there reads as mesh noise, and a row lower than the spacing can fall between the samples (CamCraftLabs#1071). A face counts as held only when more than 2 % of its samples are, so a one-row hook on a tall face of many rows (for example 1 row of 151) gives no finding, neither `MOLD-UNDERCUT` nor `MOLD-STRIP`.
- A face within its file's own tolerance of the parting plane counts as on the plane, up to 0.0001 mm; anything higher is judged as a hook. The one exception is a flat bottom: a plane that faces down, leans less than 1 in 1000 and touches the parting plane counts as on it when all of it lies within its own tolerance (CamCraftLabs#1097). When a coarse file has the bottom as two faces at slightly different heights, the higher one does not touch the plane and is reported.
- A lower rounding made of flat facets (a mesh turned into a solid) is not seen as one rounding: a facet within 15 degrees of the pull reads as a wall that leans outward. The default plane goes to its top when that frees all the facets (CamCraftLabs#1670); when it does not, the facets can be reported as an undercut. Then give the height with `--parting` (CamCraftLabs#1097).
- A drafted round wall that is one curved face with a coarse, irregular mesh can read as held where the mesh leans against the pull. Export the part with a finer mesh or as true cylinders and cones (CamCraftLabs#1097).

The SolidCraft features that would lift some of these limits (a stepped or curved parting surface, parting-line and split draft, draft and projected area as numbers, shrinkage as a parameter) and where each is filed: [mold-solidcraft-features.md](mold-solidcraft-features.md) (CamCraftLabs#238).

## Test parts

`data/mold/parts/` holds nine test parts as STEP and reader output (`.brep.json`). `data/mold/expected.json` gives the findings each part must give (a count per rule, and the nominal wall range). Together they make every rule fire; `clean` gives none. The `slide` case checks `undercut` with a side action along +Y, out through its window: MOLD-SIDE-ACTION instead of MOLD-UNDERCUT.

| Part | Shape | Makes fire |
|---|---|---|
| `clean` | Plate 60 x 40 x 3 with 2 deg draft all round | nothing; with a 0.05 mm texture, MOLD-DRAFT-TEXTURE |
| `draft` | Open box 60 x 40 x 20, wall 2, no draft | MOLD-DRAFT (inside and outside) |
| `undercut` | The open box with a window in one side | MOLD-UNDERCUT |
| `strip` | Square tube with a bead round the outside near the top | MOLD-STRIP (1.5 %, under the 2 % of PP) |
| `wall` | Open box 30 x 20 x 10, wall 0.5 | MOLD-WALL |
| `wall_uniform` | Plate that steps from 3 mm to 2 mm | MOLD-WALL-UNIFORM and MOLD-WALL-VAR |
| `thick` | Plate 2 mm thick with a solid block 10 x 10 x 8 | MOLD-THICK |
| `rib` | Plate with a rib 2 thick and 12 high | MOLD-RIB (thickness and height), MOLD-RIB-TIP (6 x its base high) |
| `boss` | Plate with a boss R6 and a hole R1.5 | MOLD-BOSS |
| `hole_edge` | Plate 60 x 40 x 2 with a D8 hole whose side is 4 mm from the -X edge | MOLD-HOLE-EDGE (web 0.5 x D; a note, as the case sets no glass fill; `tests/hole_edge.rs` checks the costly grade) |

`hole_edge` (CamCraftLabs#613) has its SolidCraft script `tools/mold-parts/hole_edge.json` but no stored SolidCraft output yet: it is on `AWAITING_OUTPUT` until `make.sh hole_edge` runs. Until then the plugin's part tests (`crates/moldability-plugin/tests/parts.rs`) read its stand-in from `data/mold/parts/`.

Three more parts, `hinge_ok` (web 0.4, land 1.5, radius 0.5), `hinge_short` (land 0.8) and `hinge_sharp` (radius 0.1), a PP strip 60 mm long with two panels 1.5 mm thick joined by a groove with a flat floor (CamCraftLabs#626, the section of the issue's box and lid at its hinge, without the box), are in `data/mold/test-parts/` from `tools/mold-parts/make_parts_hinge.py` (Python standard library). They are for `tests/hinges.rs` only and are not in `expected.json`, so `the_parts_fire_every_rule_of_the_table` leaves MOLD-HINGE out.

Five more parts, `boss_wall_near`, `boss_wall_far`, `boss_wall_rib`, `boss_pair_near` and `boss_pair_far` (a plate 60 x 40 x 2 with solid bosses D8, 10 high, next to a wall, or two bosses 3 and 5 mm apart; CamCraftLabs#625), are in `data/mold/test-parts/` from `tools/mold-parts/make_parts_boss_gaps.py` (Python standard library; the plate top is split at x = 0 because the stand-in cannot write a face with a hole). Three more, `boss_wall_rib_low` (a rib lower than the wall), `boss_two_walls_rib` (a rib to one wall, none to a second) and `boss_wall_pocket` (a square pocket in the boss), come from `tools/mold-parts/make_parts_boss_walls.py`. `boss_dots_low` and `boss_pins_row` (a row of four dots D1.6, 0.25 mm high as lettering and 10 mm high as pins) come from `tools/mold-parts/make_parts_boss_dots.py`. All ten are for `tests/boss_gaps.rs` only and are not in `expected.json`, so `the_parts_fire_every_rule_of_the_table` leaves MOLD-BOSS-GAP out.

Four more parts, `gusset_ok`, `gusset_tall`, `gusset_thick` and `gusset_sharp` (an ABS plate 60 x 40 x 2 with a boss D10, 15 high, and four gussets; CamCraftLabs#624), are in `data/mold/test-parts/` from `tools/mold-parts/make_parts_gussets.py` (Python standard library; the plate top is split at y = 0 because the stand-in cannot write a face with a hole, and the gusset-to-boss round is a vertical R1 cylinder). They are for `tests/gussets.rs` only and are not in `expected.json`, so `the_parts_fire_every_rule_of_the_table` leaves MOLD-GUSSET out.

Five parts, `snap_root_ok`, `snap_root_sink`, `snap_root_thick`, `snap_root_sharp` and `snap_root_tight` (a 40 x 40 plate with one snap-fit arm 2 mm thick; CamCraftLabs#615), are in `data/mold/test-parts/` from `tools/mold-parts/make_parts_snap.py` (Python standard library). They are for `tests/snap_root.rs` only and are not in `expected.json`.

`hole` (a plate 60 x 40 x 2 with a D8 hole 15 mm off its centre, CamCraftLabs#571) is a further part in `data/mold/parts/`, for the hint tests only (`tests/hints.rs`: the weld line behind the hole and round the boss core, gates, load and show faces); it is not in `expected.json`, and its SolidCraft script `tools/mold-parts/hole.json` has no stored SolidCraft output.

Each part is made by a SolidCraft command script in `tools/mold-parts/<name>.json`. `tools/mold-parts/make.sh` runs SolidCraft headless (`solidcraft-cli`) on each script and stores the STEP, the reader output and the design under `data/mold/solidcraft/`, as `tools/machinability-parts/make.sh` does for machinability. The nine first parts' output is stored, made under SolidCraft 0.58.0 (the version of the mold make lane and of the stored machinability parts), so every CI checks the stored parts against `expected.json`; `AWAITING_OUTPUT` in `crates/mold/tests/solidcraft.rs` holds only `hole_edge`. The STEP files in `data/mold/parts/` stay as the stand-in `tools/mold-parts/make_parts_plain.py` made them (Python standard library, the same shapes); the `parts` and `behaviour` tests read them.

`data/mold/test-parts/` holds five more parts (STEP and reader output) from `tools/mold-parts/make_parts_ribs_bosses.py` (CamCraftLabs#568), test input of `crates/mold/tests/ribs_bosses.rs` and not cases of `expected.json`: the 2 mm plate with two ribs 1 mm thick, 6 high, whose centres are 3 (`ribs_close`), 5 (`ribs_medium`) and 10 mm (`ribs_wide`) apart; and the plate with a wall 2 mm thick along one edge and a boss 10 high that runs into it, solid D8 (`boss_wall_solid`) or D6.4 with a D4 core hole (`boss_wall_cored`).

Eight more parts there come from `tools/mold-parts/make_parts_rib_tip.py` (CamCraftLabs#643), test input of `crates/mold/tests/rib_tip.rs`: the 2 mm plate with one rib 1.2 thick at its base, 10 high at 1 deg (`rib_tip_note`), 15 high at 1.5 deg (`rib_tip_thin`), 3 high (`rib_tip_low`), with a 0.4 mm step on its top (`rib_tip_stepped`) and running between two walls (`rib_tip_between`); the plate with a thicker rib whose 0.4 mm step is not in its middle, 3 thick and 0.45 mm off (`rib_tip_step_aside`) or 6 thick and 1 mm off (`rib_tip_step_far`); and a standing plate whose rib is drafted both ways from the parting plane (`rib_tip_two_way`).

Six more come from `tools/mold-parts/make_parts_hole_edge.py` (CamCraftLabs#613), test input of `crates/mold/tests/hole_edge.rs`: the 2 mm plate with a D8 hole whose side is 8 mm from the edge (`hole_edge_far`), the plate with 2 degrees of draft on its sides and the hole 4 mm from the edge at the bottom (`hole_edge_draft`), two D8 holes 12 (`holes_close`) and 16 mm (`holes_apart`) apart centre to centre, a D8 and a D4 hole 12 mm apart (`holes_mixed`), and the 12 mm pair with a through notch between the holes (`holes_notched`).

To try the check on a part with a known answer, take one of the [mold example parts](mold-examples.md) (CamCraftLabs#970): one part per kind of mold, each with its picture, its SolidCraft design to download, and what the check says.

## Tests

`cargo test -p mold` runs:

- `parts`: each part gives its expected findings; the parts make every rule fire;
- `behaviour`: what the pull, the parting plane, the material and the texture change, the `solid.draft` step (its points lie on the finding's faces, its angle, neutral plane and pull), an inside fillet below the limit, the parsing of the options;
- `side_action`: a side action along the window of `undercut` makes it MOLD-SIDE-ACTION with its slide sizes, one along a wrong axis leaves MOLD-UNDERCUT, a strippable undercut stays MOLD-STRIP, a side action along the pull is refused, and `mold make` refuses a side action;
- `thread`: an internal thread, an external one along the pull and on the parting line, a fine pitch, a thread with no plain stop, no second undercut finding, refused marks;
- `ribs_bosses`: rib spacing (costly, note, none) and bosses joined to a wall (found as bosses, no MOLD-THICK; a joint finding only for the thick joint);
- `rib_tip`: the thin edge and height of a drafted rib (costly, note, none), a stepped top with the step in the middle and beside it, a rib between two walls, the two halves of a rib on the parting line, a resin with no wall range;
- `hole_edge`: MOLD-HOLE-EDGE on the plate with D8 holes: a 4 mm web to the edge (costly when glass-filled, a note when not, marking the hole and the edge), an edge with draft is judged by its thinnest web, an 8 mm web passes, two holes 12 mm apart give a finding, 16 mm apart pass, and a through notch between the 12 mm pair gives none (`holes_notched`), a D8 and a D4 are judged by the D8, an inside corner beside the line of the face normal (`hole_edge_step`) and a slit that stops beside the line of two holes (`holes_slit`) are found, a threaded hole needs 3 x D, a threaded face that is no hole wall is refused, and the command line and MCP options;
- `wall_var`: the boxes of CamCraftLabs#649 (PP and ABS, walls 2.0 with 2.2, 2.4 and 2.6), each resin's family, a taper, the taper of the required draft and twice it, a small and a wide pad, a thick section, flow leaders and a gate in the thin wall;
- `cast_junction`: the circle of L, T and X junctions against the one worked out by hand, the junctions under the limit, the fed ones, and the risers and ingates of the gravity mold;
- `hinges`: a marked living hinge on three PP strips (pass, land, radius), the gate distance and the weld line in the hinge, the ABS note, the mark refused when it is not a hinge or for a casting, the judgement on constructed numbers;
- `hinge_readings`: the land on a strip turned by six angles, the readings of a hinge that passes, two marks of one web;
- `cli`, `mcp`: the command, its formats and errors, and the MCP server;
- `hints`: the gate, weld-line and vent hints on the `hole`, `boss` and `clean` parts, two gates, load and show faces, refused gates and faces, and the command line's hint output;
- `sources`: the rule table holds the rules of the part check with sources, the material table is whole, every limit is used;
- `solidcraft`: every part has a script and a SolidCraft output or is listed as awaiting it; the scripts use only known SolidCraft commands; the stored output gives the expected findings; the offered `solid.draft` steps, run through SolidCraft on the `draft` part, leave no MOLD-DRAFT finding.

Two lanes are opt-in:

- `MOLD_DOCKER_TESTS=1 cargo test -p mold --test step_reader` reads each STEP file through the reader container and checks the findings, and that the stored `.brep.json` matches a fresh read. CI runs it in the `machinability-step` job.
- `MOLD_SOLIDCRAFT_TESTS=1 cargo test -p mold --test solidcraft` runs SolidCraft headless on every script and design, and runs the check's offered `solid.draft` steps through SolidCraft on the `draft` part.

# mold make

`mold make` writes a SolidCraft command script that `solidcraft-cli run` builds into the two halves of an injection mold for one part and one machine (CamCraftLabs#234; the decision is in [decisions/234-mold-make.md](decisions/234-mold-make.md)).

    mold make part.brep.json --machine morgan-g100t --out part.mold.json [--part-out part.part.json]
              [--part-body NAME] [--material pp] [--pull +z] [--parting Z] [--shrink PCT] [--add-draft] [--format text|json] [--cavities 1|2|4]
              [--gate edge|fan|tab|tunnel|pin] [--measured-ratio N]
    solidcraft-cli run part.mold.json --in part.step --out part.halves.step

`--machine` is required: there is no default machine until the owner chooses one. The part body name is read from the STEP file next to the `.brep.json` (`MANIFOLD_SOLID_BREP`), or given with `--part-body`. `--part-out` writes a second script that only scales the part, so the scaled part can be compared with the void of the halves. The command first runs `mold check` and prints its findings plus the `MOLD-SHOT`, `MOLD-CLAMP`, `MOLD-FLOW` and `MOLD-SIZE` findings of the feed and block it made.

The script uses only the commands of section 6.1 of [decisions/226-mold-research.md](decisions/226-mold-research.md): `solid.draft` (with `--add-draft`), `solid.scale`, `solid.box`, `solid.cylinder`, `solid.sphere`, `solid.extrude`, `solid.combine` and `solid.split_body`. It makes:

| Piece | How it is sized | Rule |
|---|---|---|
| Cavity | the part scaled by the middle of the material's shrinkage (`--shrink` overrides), about the parting plane | MOLD-SHRINK |
| Sprue and nozzle seat | the machine's sprue entry (or its nozzle orifice + 1.5 mm), 2.4 deg included taper; a ball seat, a countersink or none, as `machines.json` gives it | MOLD-SPRUE |
| Runner | full round, diameter from Bryce's table by material and length | MOLD-RUNNER |
| Cold-slug well | one runner diameter long, beyond the sprue | MOLD-COLD-SLUG |
| Gate (`--gate edge`, the default) | edge gate, depth 40 % (easy flow) or 90 % (stiff) of the wall, width 2-10 depths, land 1 mm | MOLD-GATE |
| Gate (`--gate fan`) | the edge gate's depth, at most 0.050 in at the land (Campo), widening from the edge gate's width to the part's width at the gate at 30 deg per side, cut in four steps inside that outline, then the 1 mm land | MOLD-GATE-FAN |
| Gate (`--gate tab`) | the edge gate into a tab beside the part: the tab as deep as the wall, at least 6 mm and 2 gate widths wide, square (our own picks until a book gives them) | MOLD-GATE-TAB |
| Gate (`--gate tunnel`, `submarine`) | a cone in the moving half, 45 deg from the parting plane (30 for PS), 20 deg included, orifice 0.5 x the wall within 0.8-2.0 mm, at least 2 mm of steel to the parting plane, ending in a vertical well with 2 mm of steel to the cavity, where the runner ends; refused when the part's -X wall is too low or too thin. On a 3-axis mill it needs a tilted plate or a tapered cutter | MOLD-GATE-TUNNEL |
| Gate (`--gate pin`, `pinpoint`) | a three-plate mold with a pin gate under each cavity: see [Pin gate and three-plate mold](#pin-gate-and-three-plate-mold) | MOLD-GATE-PIN |
| Vents | at the far end of the cavity and of the runner, the material's vent depth, 1/8 in wide, land 0.040 in, then a deeper relief to the outside | MOLD-VENT |
| Ejector pins | one under each flat face of the part, as large as the face allows (1.5-25 mm), plus one under the cold-slug well | MOLD-EJECT |
| Dowels | two 1/4 in pins near the block corners, offset so the halves go together one way | MOLD-ALIGN |
| Block | 1.5 x the part depth (at least the machine's own figure) round the cavity, 10 mm of steel round the sprue | MOLD-BLOCK |

The last command splits the block at the parting plane into the two halves. A three-plate mold is first split at its runner plane.

The gate types are CamCraftLabs#577 ([decisions/577-gate-types.md](decisions/577-gate-types.md)). The runner keeps the edge gate's length; a gate that reaches farther from the part moves the sprue with it. The plan names the type (`gate_type`) and its sizes (`gate_sizes`), the script's note names any type but the edge gate, and the edge gate's script is unchanged. A fan, tab or tunnel gate whose cuts would reach into the part away from the gate is refused. A gravity or silicone mold takes no `--gate`.

### Will it fill: the way of the melt (CamCraftLabs#1471)

`MOLD-FLOW` compares the flow length over the wall with a limit. The way runs inside the part, from the gate round holes and corners to the place that is reached last. Where the wall changes, length over wall is added up piece by piece (M. Hansen, [Plastics Molding: The Path of Least Resistance](https://www.medicaldesignbriefs.com/component/content/article/21092), Medical Design Briefs, December 2014), so a thin wall on the way costs more. The decision is in [decisions/1471-melt-path.md](decisions/1471-melt-path.md).

**This is geometry and no flow simulation.** It knows no pressure and no cooling. A fill test decides.

- The finding gives the length of the way, its ratio, and up to three places that fill last, with their positions.
- Where the melt parts round a hole, a `MOLD-GATE` note gives the line behind it where the fronts meet. Only holes along the pull are looked at: those that go through, and blind ones with a floor at most half as deep as the part is over most of its area, when the way over that floor is the slower one. A hole smaller than a cell is not seen.
- The error: on bodies worked out by hand (a plate, a U, a slit, a ring, a step in thickness, a ribbed plate, and open boxes with walls that lean out by 0 to 5 degrees; as they stand and turned) the ratio is within 3 %. The cells are a quarter to a half of the wall, larger in a big part with thin walls. A wall thinner than a cell is followed too: the boxes hold down to a wall of a sixth of a cell.
- The wall at the root of a rib or boss is the largest ball that fits there.
- When the mesh is open, the cells do not follow every face of the part, the part has more than one body, or the gate is not on the part, the straight line from the gate to the farthest point is used, as before. It can pass through the air. A note says so, with the reason.

`--measured-ratio N` is your own limit. Shoot a test part on your machine with your plastic, measure how far the melt came, and divide that by the wall: 90 mm in a 1.5 mm wall is 60. `MOLD-FLOW` and the choice of the gate then use this number in place of the production limit of `materials.json`, and call it measured. It holds for that machine, plastic, temperature and about that wall. Only an injection mold takes it.

`mold check --machine` has no gate, so it has no `MOLD-FLOW`.

### Where the gate goes (CamCraftLabs#578)

    mold make ... [--gate-at -x|+x|-y|+y|X,Y] [--cosmetic F1,F2]

The edge gate sits on the parting line, at one of the four sides of the part. The candidates are the middle of each side's outermost edge and points a sixth of that edge apart. Each is measured: the wall the melt enters there (the thinner of the part's height and depth just inside the gate), the straight flow path to the farthest point of the part over the nominal wall, and the face it opens into. The choice, in this order:

1. No gate on a face named by `--cosmetic` (faces as `mold check` numbers them).
2. A candidate within the material's flow ratio (`materials.json`, or `--measured-ratio`) before one above it. This ranking uses the straight line; MOLD-FLOW then follows the melt from the chosen gate.
3. The thickest wall, within 5 % of the thickest candidate: gate into the thick section and fill thick to thin (Menges 5.7.1; Jones pp. 355-364).
4. An end of the part's long axis, when one side is more than 5 % longer: the melt fills one way along the length (Rees and Catoen pp. 46-47; Jones).
5. The shortest longest flow path (Dangel pp. 92-100), then -X, +X, -Y, +Y.

`--gate` is the gate type of CamCraftLabs#577; `--gate-at` is the place. `--gate-at` names a side (its best candidate) or a point on the outermost edge of a side at the parting plane (within 1 mm of that edge; a point on a curved or set-back part of the outline is refused). The mold layout (sprue, runner, well, vents, dowels) is drawn the same way for each side, turned by 90 degree steps; the cavity vent goes on the side across from the gate. The plan's `gate_place` holds the chosen place, the reason, the next two candidates with their numbers, and the weld-line risks: a hole in the part's section at mid-wall splits the melt, and the fronts meet behind it, on the far side from the gate, out to the part's edge. Both the choice and each weld-line risk are MOLD-GATE notes among the findings, so the panel and the page list them. The weld line follows the way of the melt inside the part. When that way is not known it is an estimate from straight flow paths, and the note says which. Neither is a fill simulation. In the estimate, a hole smaller than the section grid (a fortieth of the part's smaller size, 0.25-2 mm) is not seen. Its hole test marks a grid point off the part that has part material on all four axis rays, so a notch closed on all four rays (the inner corner of an S- or spiral-shaped outline) can be marked as a hole. Only the four outermost sides are candidates: a thick section set back from the outline gets the nearest side. Silicone and gravity molds keep their own gates.

## Pin gate and three-plate mold

CamCraftLabs#608; the decision is in [decisions/608-three-plate.md](decisions/608-three-plate.md).

    mold make part.brep.json --machine tormach --gate pin [--cavities 1|2|4] [--gate-at X,Y] [--cosmetic F1,F2] --out part.mold.json

From the nozzle up, the mold is a sprue plate (seat and sprue), a floating plate (the fixed side of the cavity) and the moving half. The runner lies on the runner plane, between the sprue plate and the floating plate, and a drop leads from it up through the floating plate to a pin gate under each cavity.

| Piece | How it is sized | Rule |
|---|---|---|
| Pin gate | orifice 0.5 x the wall within 0.8-2.0 mm, land 0.5 mm | MOLD-GATE-PIN (Gastrow) |
| Drop | widens away from the part with the sprue's taper (our own pick), 2 mm of steel to the cavity beside it | MOLD-GATE-PIN (OPEN-PIN-DROP) |
| Runner | one straight full-round runner from the sprue to each drop, all of one length: wall + 1.0 mm, at least 2.0 mm and at least the drop's foot, rounded up to a ball end mill | MOLD-RUNNER (Campo) |
| Cold-slug wells | over the sprue, and each runner one diameter past its drop | MOLD-COLD-SLUG |
| Vents | on each side of a cavity that has no other cavity behind it, and at each runner's end | MOLD-VENT |
| Floating plate | under the cavity 1.5 x the part depth, and 10 mm of steel over the sprue's well | MOLD-BLOCK |

**Where the gate goes.** On a flat face of the part that faces the floating plate (-Z, at or below the parting plane), where the longest flow path is shortest, not on a `--cosmetic` face and not into a section thinner than the wall when another place is free. `--gate-at X,Y` names the point (a side is refused). The part must be at least 0.55 mm thick there. With several cavities the gate is at the same place under each. The plan's `three_plate.gate_place` says where and why; a `MOLD-GATE` note among the findings names each weld-line risk behind a hole (a note of the plan, from straight lines, when the way inside the part is not known).

**Cavities.** Two lie side by side along the part's shorter size, four in two rows, with the sprue in the middle of the gates.

**Opening.** The plan's `three_plate` gives both strokes. Open the parting plane first, with the sprue plate and the floating plate held together: the part leaves with the moving half and the gate breaks off. Then open the runner plane and take the runner out by hand. Each stroke is the height of what must come out plus 10 mm (our own pick). Check the sum against your press: `machines.json` gives no opening stroke. The plan draws no latch, stop bolts or puller pins.

The clamp is checked against the larger of the cavities' area and the runner's area, because the two push on different planes of one stack.

## Several cavities

CamCraftLabs#579; the decision is in [decisions/579-multi-cavity.md](decisions/579-multi-cavity.md).

    mold make part.brep.json --machine tormach --cavities 4 --out part.mold.json

`--cavities 2` lays two cavities in line, `--cavities 4` four as an H; the default is one. Each cavity is the part moved, gated on its side that faces the sprue in the middle, so the runner has the same length from the sprue to every gate (natural balance). The script places the part at each cavity with `solid.move` before it cuts it.

`--cavities 2|4` takes the edge gate, laid out as below, or the pin gate, with its own layout (CamCraftLabs#608, above): a fan, tab or tunnel gate with several cavities is refused (CamCraftLabs#577). A runner in one half (`--runner trapezoid|half-round`, CamCraftLabs#580) also takes the edge gate only.

| Piece | How it is sized | Rule |
|---|---|---|
| Last runner (to one gate) | wall + 1.0 mm, at least 2.0 mm, rounded up to a ball end mill (1/32 to 3/4 in) | MOLD-RUNNER (Campo) |
| Runner before a split | d x 2^(1/3) of its branches, rounded up the same way | MOLD-RUNNER (Jones) |
| Cold-slug wells | over the sprue, and at each column junction of the H, one runner diameter long, an ejector under each | MOLD-COLD-SLUG |
| Steel between cavities | at least the block's side wall (1 in on the Morgan press) | MOLD-BLOCK |

Shot and clamp count every cavity and the whole runner. A layout whose shot is above the barrel's share, or whose clamp or block the machine cannot take, is refused with the reason. A naturally balanced runner can still fill unevenly: check with short shots.

## Epoxy tooling and silicone molds

CamCraftLabs#236; the decision is in [decisions/236-mold-silicone-epoxy.md](decisions/236-mold-silicone-epoxy.md).

    mold make part.brep.json --machine morgan-g100t --process epoxy-tooling [--mold-material sika-ec415] --out part.mold.json
    mold make part.brep.json --process resin-silicone [--material smooth-cast-300] [--mold-material mold-star] --out part.mold.json
    mold make part.brep.json --process pewter-silicone --material pewter-low-melt --shrink PCT --out part.mold.json
    mold make part.brep.json --process resin-silicone --open-mold --out part.mold.json

**Epoxy tooling** writes the same two-plate mold, cast in an epoxy of the process row (`sika-ec415`, the default, `sika-ec433`, `sika-ec439` or `epoxacast655`). The cavity is scaled by the plastic's shrinkage plus the epoxy's cure shrinkage, so the master (`--part-out`) is the part as the epoxy is cast on it. The epoxy's limits are findings:

| Finding | When | Rule |
|---|---|---|
| service temperature against the mold temperature | the epoxy's rating is in or below the plastic's mold temperature range (will fail when it is at or below the low end) | EPOXY-LIMITS |
| service temperature against the melt | the melt is above the rating (no data sheet says how far it may be) | EPOXY-LIMITS |
| combined shrinkage | always: the plastic's and the epoxy's parts, with their sources | MOLD-SHRINK |
| metal frame | always, with the size of the epoxy block (no source sizes the frame) | EPOXY-LIMITS |
| shot life | always: none from a data sheet (OPEN-EPOXY-LIFE); the makers' figure | EPOXY-LIMITS |

**Silicone molds** need no machine. The part is scaled by the material's shrinkage plus the silicone's, and set in a silicone block:

| Piece | How it is sized | Rule |
|---|---|---|
| Block | 1/2 in (12.7 mm) of silicone round the part on every side, above and below | RESIN-BOX |
| Split | at the parting plane (default: the part's lowest point) | RESIN-BOX |
| Pour spout and gate | a 6 mm spout in the middle of the -X wall, down to a 3 mm gate on the parting plane into the cavity, so the fill starts at the parting plane: the low point of the cavity when the plane is at the part's lowest point, the default (sizes our own) | RESIN-BOX |
| Vents | 2 mm, to the top from each high point of the cavity: each flat face that faces up with nothing above it, and each other high point such as a dome's crown or a small pad. A high point with part above it is named in a note, not vented (size our own) | RESIN-BOX |
| Keys | three half spheres, a quarter of the wall in radius, at three corners: joined to the lower half (`Mold (1)` after the split), cut from the upper (`Mold`) | RESIN-BOX, MOLD-ALIGN |

A metal goes into silicone only when its pour and the top of its melting range are below the silicone's rating. Zamak (melting up to 387 C) is refused: no silicone in `materials.json` is rated above it (OPEN-ZAMAK-GRAVITY). Once one is cited there, the refusal lifts.

CamCraftLabs#966; the decision is in [decisions/966-open-silicone-mold.md](decisions/966-open-silicone-mold.md). A cavity whose silicone the split would cut off from both halves is refused, because the core would stand loose (the issue's cup, mouth down, gave a third body this way). The refusal names the cavity and points at `--open-mold`.

**The one-piece open mold** (`--open-mold`, a silicone process only) is for a part that can be cast through its flat base, such as a cup: a cylinder of silicone, the part's largest radius plus the RESIN-BOX wall, with the part cut out of it. It is open at the part's flat base and stands the same wall past the other end, where the silicone joins the core to the block, so the mold is one body. There is no split, spout, gate, vent or key: turn the opening up, pour through it, and pull the casting out through it. The command finds the base itself, at the part's lowest or highest point, so `--open-mold` takes no `--parting`. It refuses a part with no flat face at either end, and a part with a pocket in each flat end. The issue's cup takes 422 cm3 of silicone this way, against 642 cm3 for the closed mold.

### Trapped air

    mold air part.step [--silicone-up +z] [--fill-up -z] [--board] [--pressure BAR] [--vacuum MBAR] [--format text|json]

CamCraftLabs#961; the decision is in [decisions/961-trapped-air.md](decisions/961-trapped-air.md). The command finds the pockets that air cannot rise out of (RESIN-AIR), for both pours:

| Pour | Up | Where the air stays |
|---|---|---|
| Silicone over the master | `--silicone-up`, default +Z | under the part: a pocket or a recess that opens downward |
| Resin or metal into the mold | `--fill-up`, default the other way (the mold is turned over) | in the part's own shape: each high point below the opening |

Each pocket has the faces of its roof, its height and its volume. A hole in the side lets the air out down to the top of the hole.

| Option | Meaning |
|---|---|
| `--board` | the master stands on a board at its lowest point, so no silicone comes from under it. A cup that stands mouth down then gets no silicone inside: that is no trapped air, and a note gives the volume that the board closes (`board_cm3`). Without the option the master is taken as clear of the board, with silicone under it. A pocket that the board would close says so in its finding (`at_bottom`) |
| `--pressure` | bar above the atmosphere while the material sets. Adds the size of the trapped air under that pressure (Boyle's law): smaller, but the pocket is still not vented. The weight of the liquid over the pocket is left out: 100 mm of silicone add about 0.01 bar (1120 kg/m3 x 9.81 m/s2 x 0.1 m = 1100 Pa) |
| `--vacuum` | the pressure that is left under a vacuum after the pour, in mbar (above 0, at most 1013.25). Under the vacuum the trapped air swells, spills past the rim of the pocket and rises out. When the air is let back in, the pocket keeps that share of its air: 3 % at 30 mbar. This is the usual cure for a pocket that faces down. It is Boyle's law only: the liquid must stay thin until the air is back. With `--pressure` too, the pressure works on what the vacuum left |

**Level roof.** Air rises, but it does not run along a level roof. So a note gives the level roof that lies below the opening and is the roof of no pocket above (`level_roof_cm2`, `level_roof_faces`), when it is 0.1 cm2 or more. For a plate with a small boss on top, filled through the boss, that is the whole top of the plate: no pocket, but bubbles can stay there. Tilt the mold a little, or vent the face. In the silicone pour it is each face of the master that looks straight down with silicone under it. A roof is level when it leans by no more than 0.6 degrees (1 mm in 100 mm); that is our own cut. It is a note and no finding, because no source gives a size.

    mold air data/mold/examples/blind-pocket.brep.json                     # pocket down: 3.60 cm3 stay in the silicone pour
    mold air data/mold/examples/blind-pocket.brep.json --silicone-up -z    # pocket up: none

The check reads the shape alone. It takes the mold as open at its highest point, and at each high point up to 0.1 mm lower (the reader's mesh is no closer than that), and, without `--board`, the master as clear of the board. It does not judge small bubbles, viscosity or gaps that fill slowly. The volumes are measured on a grid of 200 steps along the part, so they are good to about two per cent for a pocket of ordinary size, and less good for a narrow one: a width is good to one step (1 mm on a part 200 mm long). A small pocket (up to 1600 squares of the grid, its rim included) is measured again on lines up to 8 times closer, so a round blind hole 3 mm across on a 1 mm grid is good to a few per cent, where the grid alone could be 40 per cent off; `volume_step_mm` gives the step that was used. A volume under 0.1 cm3 is printed with three decimals. The reader's own mesh still lies up to 0.1 mm off a round face. A rib or slot thinner than two steps is found by the grid's own lines, so its volume can still be well off, and one thinner than one step can read far too small. The output gives the step. A recess under 0.1 mm deep is not measured: it is counted with the small high points, and its roof is in the level roof. A pocket narrower than two steps, measured between its walls where half of its air stands, says in its own finding that its volume is not reliable (in the JSON `grid_limited`, and `width_mm` with its width). The pockets and their volumes do not depend on how the faces are divided into triangles, but the count in the note about small high points can ([decisions/1218-air-thin-dense-note.md](decisions/1218-air-thin-dense-note.md)).

### A silicone mold as a process of `mold check`

`mold check --process resin-silicone` runs the three checks of a part for a silicone mold together
(CamCraftLabs#961), and the Moldability plugin has the same process in its dialog:

```sh
mold check cup.step --process resin-silicone --silicone dragon-skin-20-nv --backing bbdino-super-elastic
```

- **Trapped air** for both pours (`mold air`, RESIN-AIR, costly): each pocket with its faces,
  height and volume. The master stands on a board, as in `mold air --board`.
- **Stretch** to let the part out (`mold stretch`, RESIN-STRETCH), beside the elongation at break
  of the silicone, and of the backing when the mold has two layers.
- **Bubbles** of the silicone and of what is cast (`mold bubbles`): sizes, no finding. A value
  that the data sheet does not give is named, never taken from another product.

The pull (`--pull`, default `+z`) is the way the mold lifts off the master: up while the silicone
is poured. The mold is turned over for the casting. `--material` is what is cast: `smooth-cast-300`
(default), `resin-own`, `jesmonite-ac100`, `jesmonite-ac830` or `filled-own`. A filled mix gets the
checks of the shape and no bubble size, and the lines say so. The command line takes the silicone
and its backing; the other values (your own viscosity, pot life and density, the label's weight
and volume, pressure, vacuum, vibration, room temperature, the silicone over the part, the box) are
fields of the plugin's dialog and of `mold::silicone_ask::SiliconeAsk`. The lines after the
findings give the numbers; `--format json` has them under `silicone`.

The lines also give the backing silicone's own bubbles, the thinnest wall of the part beside the
gap that what is cast runs through, the narrowest slot, hole or pocket of the part that was found
beside the gap that the silicone fills, the amounts (the grams of what is cast, and of silicone when
the box is given; a volume alone for a mold with a backing or with filler), and with `--all-directions` the trapped air of each pour for each of the six
axes, each pour with its own best way up. `--pull` is the way up while the silicone is poured;
`--fill-up` (`turned`, `same`, or a direction as `--pull` takes it) is the way up while the mold is
filled, chosen apart from it.

It is not a flow simulation and not a stress analysis, and the lines say so.

## Rotational molding

CamCraftLabs#618; the decision is in [decisions/618-rotational-molding.md](decisions/618-rotational-molding.md). Large hollow parts (tanks, bins, floats, cases) are molded from powder in a closed mold, so the gate, runner, shot, clamp and weld-line rules of injection do not apply.

    mold check part.step --process rotational [--material hdpe|ldpe] [--pull +z] [--parting H]

The check reads the part's outside skin, the side that the mold forms: the faces joined to the face with the highest point along X. A hollow part's inside skin is formed by the powder and is not checked for corners, draft or undercuts. An open part (a bin, an open case, a tank with a filler opening) has one skin, joined at its rim: there the face of each wall that is clearly less open to the surroundings than the face across the wall, or that lies in a hollow of the part (its rim rises above it all around, as the floor of a shallow tray), is taken as the powder side, with its neighbours that are less open than the face across their own wall, so that one skin gets one side up to the rim, when those faces are at least a quarter of the skin's area. A closed void of an open part is left out, as the inside skin of a closed part. A solid part, or one whose less open faces are only a bore or a pocket, is all outside skin. The numbers are from AMCP 706-312, Engineering Design Handbook: Rotational Molding of Plastic Powders (1975):

| Rule | Finding when | Limit |
|---|---|---|
| ROTO-CORNER | a sharp edge, or a round of the outside skin (a cylinder, a torus or a freeform face) under the radius | 3/16 in (4.8 mm); 1/4 in is better (pp. 2-7, 6-3) |
| ROTO-ANGLE | an outside corner (sharp convex edge or convex round) narrower than the limit | 90 deg, our own reading of "45 and 75 degree corners rarely fill" (p. 2-7) |
| ROTO-WALL | a face whose wall measure is under the least wall | 0.05 in (1.3 mm) (p. 6-4) |
| ROTO-PASSAGE | where the wall has the hollow behind it, the mold (outside skin to outside skin) narrower than 4 x the nominal wall | 4 x wall (p. 5-7) |
| ROTO-BOSS | a boss whose wall (radius less any hole on its axis) is over 1.5 x the nominal wall | bosses cannot be molded (p. 1-3), use inserts (p. 6-1); the 1.5 is our own |
| ROTO-PANEL (note) | a flat face of the outside skin wider than the limit in every direction | none in the source (pp. 2-7, 6-1); 250 mm is our own |
| MOLD-UNDERCUT, MOLD-DRAFT | as for injection, on the outside skin only | as for injection |

ROTO-TAPER (6-8 deg on deep ribs, joined double walls and handles, given for crosslinked PE), ROTO-THREAD (round or modified buttress threads) and ROTO-SHRINK (1.25-2.5 % on crosslinked PE) are rules of the table, not yet checked on the part. A torus has the radius that the reader gives and a freeform round the one of its exact normals (CamCraftLabs#1081); without them it is measured from the mesh at its tangent edges. A sphere face carries no radius, so it is not measured. `mold make --process rotational` is refused with the reason, and so is **Make mold** in the plugin.

## Molded rubber

CamCraftLabs#619; the decision is in [decisions/619-rubber-molding.md](decisions/619-rubber-molding.md). A seal, grommet or lip seal in one generic rubber, judged by rubber rules and not by the rigid-plastic rules of injection.

    mold check part.step --process rubber [--hardness SHORE_A] [--pull +z] [--parting H]

The numbers are from the Minnesota Rubber and Plastics design guide (2011); a reviewer of the change read the pages.

| Rule | Finding when | Limit |
|---|---|---|
| RUBBER-KNIFE-EDGE (will fail) | two faces meet in a wedge under 60 deg (our own reading), or such a wedge ends in a flat or a small round narrower than the limit | a flat of at least 0.25 mm (0.010 in; its mean width, on a straight or a round lip; a round tip is measured straight across, where it meets the sides), or it tears at demolding or deflashing (p. 2-5) |
| RUBBER-HOLE (costly) | a round hole deeper than 2 x its diameter, or narrower than 1.27 mm | depth at most 2 x diameter, diameter at least 1.27 mm (p. 2-5) |
| RUBBER-CORNER | a sharp edge, or a round, that runs along the pull: costly under 0.25 mm, a note up to 1.27 mm | 0.25 mm is possible, over 1.27 mm is better (p. 2-4) |
| RUBBER-PARTING-EDGE (costly) | a round (up to 100 deg) on an edge that lies on the parting plane: a straight edge, or the edge of a round part about an axis along the pull | keep the edge square; the guide gives no radius (p. 2-4) |
| RUBBER-UNDERCUT (costly) | a held face: its measured per cent undercut is shown | no limit is cited (OPEN-RUBBER-UNDERCUT); soft rubber stretches off the core, so it is a cost, not "will fail" (our choice: the guide warns that an extreme undercut may be impossible to take off the mold, p. 2-5) |
| RUBBER-HARDNESS (note) | `--hardness` under 30 or over 80 Shore A, and the part has an undercut | hard with complex shapes or deep undercuts (p. 2-4) |

RUBBER-INSERT (rubber over an insert at least 0.51 mm thick, p. 2-6) is a rule of the table, not yet checked on the part. No rib, boss, wall, draft or gate rule is run for rubber: the guide does not support them. A side action or a texture is refused. A hardness with any other process is refused too, as it would have no effect. `mold make --process rubber` is refused with the reason, and so is **Make mold** in the plugin.

## The page: mold render

`mold render` (CamCraftLabs#237) draws the part with its findings marked, as `machinability render` does, and with `--page` writes one HTML page like machinability's:

    mold render part.brep.json [--view iso|iso-back|top|bottom|front|back|left|right] [--pull ..] [--parting ..] [--process ..] [--material ..] [--texture ..]
    mold render part.brep.json --page [--machine morgan-g100t|tormach|pim-150a] [--shrink PCT] [--pull ..] [--parting ..] [--process ..] [--material ..] [--texture ..] > part.html

The page has, in order:

- the check: pull, parting plane, material, nominal wall and the count of problems;
- **the part**, from two corners, each finding a numbered dot (the number of its card) and its faces coloured by severity;
- **the mold pieces**, with `--machine`: the plan of `mold make` for that machine, drawn open (the moving half, above the parting plane, lifted off the fixed half) and from the top, the block halves as edges so that the cuts inside show: the cavity (the part scaled by its shrinkage) in grey, the feed (sprue, nozzle seat, runner, cold-slug well, gate) orange, vents sky blue, ejector pin holes reddish purple and dowel holes bluish green; then a legend, a table of each piece with its rule and size, and the notes of `mold make`. Without `--machine` the page says that no mold is drawn and names the machines (there is no default machine). With a casting `--process` the page checks the part only, and `--machine` is refused;
- **the findings**: one card per problem as on machinability's page (title, a close-up of the marked faces and the sketch of the rule from `data/mold/pictures/`, Where, Measured, Why it matters, the fixes with their trade-offs, the sources); with `--machine` the shot, clamp, flow and size findings of the mold are cards too.

The page has no script and makes no outside request: its content security policy is `default-src 'none'; style-src 'unsafe-inline'`, the only addresses in it are the source links that a reader follows by choice. Light or dark follows the reader's system setting. It names the part's file, not its folder.

The page reuses machinability's `page.rs` (its style, the finding card, the grouping of places) and `render.rs` (the picture: `render::picture` draws any mesh with coloured faces, lines and numbered dots; machinability's own picture is drawn with it). The mold solids are cut into triangles (32 segments round, 12 rows on a sphere), clipped to the block and split at the parting plane (`crates/mold/src/picture.rs`).

`cargo test -p mold` runs `render` (every test part's page is static and marks each finding; each stored mold case draws every kind of piece, lists every cut, note and finding; the options and their errors) and `picture` (each solid is closed with its faces out and holds its volume; the open mold stays in the block and lifts the moving half).

## Stored output and lane

`data/mold/make/` holds, for five cases (`clean` on the Morgan-Press, `draft` with added draft on the Tormach, `boss` on the PIM-Shooter, `epoxy-clean` in EC-415 on the Morgan-Press, `resin-boss` in Mold Star), the two scripts, the STEP of the halves and of the scaled part as SolidCraft 0.58.0 made them, and their reader output. The `mold make lane` workflow (the `mold_make` job of `.github/workflows/ci.yml`, CamCraftLabs#860 folded it from `mold-make-lane.yml`; it runs on a pull request that touches the mold crate or data, or by hand) installs the SolidCraft of `tools/solidcraft-cli/pin.env` by its digest, runs `tools/mold-make/make.sh` and uploads the output; the stored files are that output.

`cargo test -p mold` runs `make` (the plan: commands, shrink, draft, seat per machine, feed sizes, pins, block, findings) and `make_void`: the stored scripts are what `mold make` writes now, and the stored halves together leave exactly the scaled part plus the feed (sprue, runner, well, gate, vents, pin and dowel holes) as void, point by point on a grid, while each half holds only its own side of the parting plane. With `MOLD_MAKE_FRESH=<folder>` (set by the lane) it also checks that a fresh SolidCraft run gives the stored output.

### Resin-specific rib and boss walls

`MOLD-RIB` thickness and `MOLD-BOSS` wall limits use the selected resin's `rib_minimal` on an untextured cosmetic face, and `rib_slight` otherwise. The supporting wall and its opposite inward-ray faces determine the finish; mark the outside wall with the existing cosmetic-face setting. Texture relaxes only the face carrying it. A cosmetic face is treated as high gloss for PC. Bayer, *Part and Mold Design: Thermoplastics*, printed p. 25, Table 2-1, and p. 28 supply these guidelines. The numeric cells are in `materials.json`. The existing ABS, PC and nylon grades have values; PP, PE and every unlisted resin keep the 0.6 fallback, disclosed in a finding's reason. There is no new resin selection or setting. Thickness checks skip nominal walls at or below 1 mm; rib height, spacing and boss-joint checks still run. Between 1 and 1.5 mm the table is conservative. These are sink guidelines, not strength checks.
