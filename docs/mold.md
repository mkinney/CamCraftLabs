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
| `--parting` | Height of the flat parting plane along the pull, in mm | the lowest point of the part |
| `--material` | `pp`, `hdpe`, `ldpe`, `ps` or `abs`, or an engineering resin (CamCraftLabs#609): `pom` (acetal), `pa66`, `pa66-gf`, `pa6`, `pa6-gf` (nylon, unfilled and glass-filled), `pc` or `tpu` (`data/mold/materials.json`). The glass-filled grades need at least 1 deg of draft on every face along the pull, and a sharp inside corner gets their note on L and U bends. No cited page gives the engineering resins a wall range, so their wall is not checked (a note says so, `OPEN-RESIN-WALL`), and unfilled `pa66` strips no undercut (`OPEN-PA66-STRIP`). `mold make` takes the first five only | `pp` |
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

The rules, their texts, sources and limits are in `data/mold/rules.json`, the rule table of CamCraftLabs#231 (its pages re-checked from the books there). The rules below carry a `limits` map that the part check reads by name; the other rules of the table are not checked on a part yet. A test reads every limit key from the code, so no limit in the table is unused. The plastics' wall range and strip limit are the `wall` and `strip_undercut` values of the plastic rows of `data/mold/materials.json`.

| Rule | Fires when | Limit (rules.json) |
|---|---|---|
| `MOLD-DRAFT` | A face along the pull has less draft than the limit. Inside (core) faces are told apart from outside (cavity) faces by a sideways ray that meets the part again. One finding per group; its first suggestion is the `solid.draft` step | outside 0.5 deg, inside 1.0 deg |
| `MOLD-DRAFT-TEXTURE` | As MOLD-DRAFT, on textured faces, with the texture's extra draft added | 1.5 deg more per 0.025 mm of texture depth |
| `MOLD-DRAFT-SHUTOFF` | A shut-off face named with `--shutoff` is closer to the pull than the limit: the angle to the pull that three quarters of the face's area reaches (an area-weighted lower quartile over its triangles, so no sliver triangle decides it; 0 deg: along the pull). A curved face counts as at a limit when it is up to 0.25 deg under it, because its facets lean less than the surface. One finding per face (a face named twice counts once), marked on the face, with its angle and limit; the face is left out of MOLD-DRAFT, but a textured one keeps MOLD-DRAFT-TEXTURE, which can ask more. `mold make` refuses shut-off faces: it splits the mold at one flat plane. The fix designs to about 7 deg, or moves the feature into the main parting plane (CamCraftLabs#623) | under 3 deg costly (Protolabs, Xometry); 3 to 5 deg a note: it molds but wears and flashes (two design notes give 5 deg as the floor and 7 deg to design to; costly against note is our own choice) |
| `MOLD-UNDERCUT` | Part of the part is held: a ray from a sample along its way out (+pull above the parting plane, -pull below) meets the part again. Held faces are grouped by connectivity. Per cent undercut is above the material's strip limit | will fail |
| `MOLD-STRIP` | As MOLD-UNDERCUT, with a per cent undercut under the material's strip limit, so the part can be pushed off | `strip_undercut` of the material |
| `MOLD-SIDE-ACTION` | As MOLD-UNDERCUT, too deep to strip, and a side action of `--side-action` frees it: a ray from every held sample along the side action's direction leaves the part. Costed, not "cannot be made". The finding sizes an angle-pin slide: depth along the side action (the spread of the faces' corners), travel = depth + clearance, working pin length along the pin = travel / sin(pin angle), heel block 2 deg steeper | pin 20 deg (books: 15-25 deg), heel +2 deg, clearance 2 mm (our own choice) |
| `MOLD-THREAD` | A thread marked with `--thread` (injection only): internal (an unscrewing or collapsible core); external with its axis off the parting plane (slides); pitch under 0.8 mm; a note when the marked cylinder runs straight into a flat face (no plain stop). An external thread with its axis in the parting plane has no costly finding for its mold action. Marked faces are not judged as an undercut or for draft. A mark takes in the other pieces of its cylinder around the same length, not a plain length before or after it | pitch at least 0.8 mm; axis within 0.1 mm of the parting plane (our own choice) |
| `MOLD-WALL` | The nominal wall is outside the material's wall range, or faces are thinner than its minimum | `wall` of the material |
| `MOLD-HOLE-FLOOR` | Blind-hole floor along the pull, measured to the first material exit; marks the hole, floor and opposite faces | costly below 0.2 x diameter; note below nominal wall; below resin minimum is MOLD-WALL |
| `MOLD-WALL-UNIFORM` | The wall steps from one thickness to another faster than the taper limit: the change happens within less than 3 x the change | taper 3 : 1 |
| `MOLD-WALL-VAR` | The main walls vary too much overall, even when every change is tapered (CamCraftLabs#649): (thickest - thinnest) / nominal wall. The main walls are the regions of like thickness in the wall measures whose two skins are within about 14 deg of parallel, each at least 5 % of the wall area (our own choice), without ribs, bosses, sections that `MOLD-THICK` reports and faces marked with `--flow-leader`. The taper that the required draft gives a wall along the pull does not count (our own choice): such a wall counts with the thickness in its height that is nearest to the other walls. A gate in the thinner wall is named in the finding: fill from thick to thin. A marked flow leader more than 25 % thicker than the nominal wall is a note | 25 % for amorphous and filled resins (Bayer p. 20); 12.5 % for unfilled semicrystalline ones, our own reading of the source's "less" (`OPEN-WALL-VAR-CRYSTALLINE`). The family is the `family` of the material's row |
| `MOLD-THICK` | A section is much thicker than the nominal wall (a sink and void risk) | wall above nominal / 0.6 (our own choice: the upper end of the Protolabs guide's neighbouring walls 40-60 %, research file section 2.1; not from the cited books) |
| `MOLD-CORNER` | A sharp inside corner, or an inside radius below the limit; or the outside corner behind a rounded inside corner is too thick (CamCraftLabs#614): a ray from the middle of the inside rounding along the corner's bisector measures the section across the corner to the outside, which should be the inside radius plus the wall (Rosato p. 727, Fictiv p. 12, Bayer p. 21, Ticona TDM-1 p. 64). For a right corner of wall T, inside radius ri and outside radius ro the section is sqrt(2) (T + ri) - ri - (sqrt(2) - 1) ro, which is T when ro = ri + T; the issue's box (T 2, ri 1, square outside) measures 3.24 mm, 1.62 x T. Corners that share a wall are one finding. Left out: an outside edge that lies in the parting plane (it stays sharp for the shut-off), a rounding next to a rib side or a boss (a joint, not a corner between two walls), and a ray that leaves through no outside corner. A sharp inside corner is reported as before; Round corners rounds it and the outside corner behind it together | inside 0.5 x nominal wall, at least 0.8 mm; outside section at most 1.25 x T (our own choice: the cited pages give the radius, not a limit) |
| `MOLD-RIB` | A rib (two opposite flat faces on a common face) is too thick or too tall for the nominal wall; or two neighbouring parallel ribs on one level, whose lengths overlap, stand too close centre to centre (CamCraftLabs#568) | thickness by resin/finish (0.6 x T fallback), height 5 x T; spacing under 2 x T costly, 2 to 3 x T a note (Malloy Fig. 4.33 gives 2-3 x T; which end is costly is our own choice) |
| `MOLD-RIB-TIP` | A rib of `MOLD-RIB` thins, through its draft, to less than the material's least wall; or it is tall for its base (CamCraftLabs#643). The thin edge is the least thickness of the rib's outer half, taken across the rib at the corners of its two sides; a rounded or stepped top is also measured 0.5 mm below its surface, beside each corner that lies over the rib, so a step is found wherever across the rib it stands. A step that is itself a rib gives its own finding only when the rib under it was not measured through it. The base is the thickness where the sides meet the face the rib stands on, as if there were no root fillet. A rib split at the parting plane is measured once for each half. One finding for each rib | thin edge under the low end of the material's `wall`: costly (our own choice: no source gives a least tip); height over 3 x the base thickness: a note (LANXESS p. 23). `MOLD-RIB` keeps its 5 x T until the owner picks one (`OPEN-RIB-HEIGHT`). The two pages of this rule (LANXESS p. 23, Malloy p. 226) are as the issue gives them and not yet read, so its findings say "page not yet checked" (`OPEN-RIB-TIP-PAGES`) |
| `MOLD-HOLE-EDGE` | The web from the side of a hole to a flat side face of the part within about 10 degrees of its axis, so a face with draft counts and is judged by the thinnest web over the depth of the hole (the limit of 10 degrees is our own choice; the web is measured to the nearest point of the face, in any direction around the axis, and a ray from the hole wall to that point must meet the face first), or to the side of another hole with a parallel axis over their common depth (a ray from one wall must meet the other hole's wall first, so a notch between the holes gives no finding), is under the limit (CamCraftLabs#613). One finding for each hole (its thinnest web to a side face) and one for each pair; it marks the hole and the side face, or both holes. A hole that breaks out of the side and the core hole of a boss (MOLD-BOSS's) are left out. Two holes are judged by the larger diameter, and by 3 x when one of them is threaded (both our own choices); the web is measured from the side of the hole, the stricter reading, as the source does not say. Costly with `--glass-filled` or in a glass-filled grade of the material table (`pa66-gf`, `pa6-gf`), a note otherwise (our own choice: the source covers glass-filled plastics). The page of the source was taken from the issue and is an open question (`OPEN-HOLE-EDGE-PAGE`) until it is read from the handbook: the rule has `source_checked: false`, and a finding shows "page not yet checked" | web 1 x D; 3 x D for a `--threaded` hole |
| `MOLD-GUSSET` | A gusset (two opposite flat faces on a common base, a leaning face along its free edge, and a side face that fills under 90 % of its bounding box, running into a boss, wall or rib; a gusset is not also taken for a rib) is higher than 95 % of the boss, wall or rib it braces (costly), thicker than 2/3 of the nominal wall (costly), from 1/2 to 2/3 of the wall (note: a sink may show where it matters), or meets the boss at a sharp inside corner (note: air is trapped; the radius is the MOLD-CORNER limit). Each finding carries the height ratio and the thickness ratio; a base along the wall of about 2 x T is a tip in the text, not a finding (CamCraftLabs#624). A gusset on a wall meets the floor and the wall: the base is the face most square to the pull, then the larger one. The braced height runs from the base to the top of the feature, a chamfer or round on it included | height 0.95 x the braced feature, thickness 0.667 x T, thickness note from 0.5 x T (sources as named in the table; the books and slides were not re-read for this rule) |
| `MOLD-SHRINK-ANISO` | A fibre-filled resin (a `shrink_glass` value in its row) and a flow that runs one way for more than the limit along the part's long side: one gate within a quarter of that side from an end (the suggested gate when none is set). A note instead: another gate place, several gates, a nominal wall over a tenth of the long side, or an outline along the pull that covers less than three quarters of its convex hull. No shrinkage number for each direction is given yet (CamCraftLabs#645) | flow 50 mm (our own) |
| `MOLD-BOSS` | A boss (a round convex cylinder standing on a face) has a wall, from its outside to its core hole, thicker than the limit; or a boss joined to a wall or rib (a cylinder at least half round that meets a face along its axis at a sharp inside edge) makes a thick section there: the thickest section of the boss, its hole and the joined faces within its radius plus T of its axis is above the MOLD-THICK limit. The fix offered is a connecting rib within the resin/surface limit (0.6 x T fallback); no boss-to-wall distance is given, as the cited books give none (CamCraftLabs#568) | wall by resin/finish (0.6 x T fallback); joint as MOLD-THICK |
| `MOLD-SNAP` | For each arm of `--snap` (only a picked arm is checked). The arm bends across its broadest flat sides; its length runs along the other flat direction in which the faces reach furthest. The outline of the arm comes from its side faces only (so a broad face that goes on into the wall does not make L longer). h is the gap between the two broad faces, Y is how far the hook stands out past them at its highest (from the contact face to the tip), the root is the end of the outline that the contact face looks toward, and L runs from the root to that face (not to the free tip; Ticona Fig. 9.01). An arm whose thickness is not one value from the root to the hook (a thick root, a step, a taper longer than h) is refused. The finding shows L, h, Y, the strain and the limit. The method and its limits are in `docs/decisions/615-snap-fit.md`. Strain = 3 x Y x h / (2 x L^2) (Ticona TDM-1 p. 67, straight arm). Will fail over the plastic's limit for one assembly; a note for one assembly only (over 60 % of it), a note when it passes both, and a note with no limit for a plastic that has none (PP, PE, PS, POM, TPU). A pick that is not an arm (no broad face, no side face, no hook) is refused, with the assumption that failed | `strain_<row>_pct` (ABS 1.8; PC 4.0; dry PA 4.0 for PA6 and PA66; dry PA with 30 % glass 1.5 for PA6 GF and PA66 GF), `repeated_share` 0.6 (Bayer p. 86; PC/ABS 2.5 is in the cited text and has no plastic yet) |
| `MOLD-SNAP-ROOT` | For each arm of `--snap`: the arm is thicker than 2/3 of the wall it stands on (costly; a note when MOLD-RIB already reports the same arm as too thick, so the score counts it once), or from 1/2 to 2/3 of it (note: a sink may show), or an inside corner at its root is sharp or has a radius under 0.38 mm (note: MOLD-CORNER reports the corner with its larger limit and is the cost). The wall is measured through the part from just beside the arm, on both of its broad sides, and the thinner one counts. An arm that goes on from the edge of a wall has no wall beside it, so its thickness is not judged; a root with a chamfer gets no radius | `thickness_ratio` 0.667, `thickness_note_ratio` 0.5, `root_radius_mm` 0.38 (Bayer p. 87, from CamCraftLabs#615, page not yet checked: OPEN-SNAP-ROOT-PAGE) |
| `MOLD-BOSS-GAP` | A boss stands less than 3 mm clear of a side wall that it does not touch (a plane face square to the boss axis that turns to the boss and rises over at least half its height), or two bosses stand less than 2 x T clear of each other. The gap is measured from the outside of the boss to the inside face of the wall, or boss outside to boss outside: our own reading, as the sources do not say if it runs to the boss side or its centre. A wall that the boss runs into is left out (the MOLD-BOSS joint finding, so there is no double finding), and so is a wall that a rib ties to the boss (two opposite faces that the boss meets, one of which runs over at least half of the gap); each other wall near the same boss is still measured. The round strokes of molded lettering (a dot, an O; what MOLD-TEXT groups) are not bosses here (CamCraftLabs#625) | wall gap 3 mm, boss gap 2 x T (Draft angle design notes PDF p. 13 and EMME361 slides PDF p. 46; the pages are those given on CamCraftLabs#625, and `source_checked` rests on them: they were not re-read for this rule) |
| `MOLD-HINGE` | A living hinge that the user marks (CamCraftLabs#626): `--hinge F6,F11,F12` (once for each hinge; MCP `hinges`, a list of face-id lists) names the faces of the thin web, best with its groove walls and rounds. The check finds the flat face that faces the marked one (the web is the gap between them, the nearest pair of the marked flat faces), takes the land from the smaller of the two (its short side; the long side is the hinge line), and takes the shoulder radius from the smallest round along the line among the marked faces and their neighbours; no round found reads as a sharp shoulder. The marked faces are left out of MOLD-WALL and MOLD-THICK. Costly: land under 3 x the web; shoulder radius under 0.38 mm; with a gate set (`--gate`), a gate nearer than one land length to the web, or a weld-line hint that touches the hinge faces. Notes: web outside 0.38 to 0.51 mm (light duty only, so a note: our own choice); a material other than PP (the source shows PP only: our own choice). Each finding's text gives web, land, radius and gate distance against the limits. A marked hinge that passes gives no finding; a mark with no flat web face, or with a face that is not the part's, is refused; a casting check refuses a hinge mark. Left as it is: MOLD-WALL-UNIFORM and MOLD-CORNER still read the groove | land 3 x web, radius 0.38 mm, web 0.38 to 0.51 mm, gate 1 x the land (EMME361 slides PDF pp. 55-60; the pages were not re-read for this rule; the gate distance is our own choice) |

### Casting: hot spots where walls meet

With a gravity casting process, `CAST-JUNCTION` (CamCraftLabs#646, [decisions/646-cast-junction.md](decisions/646-cast-junction.md)) compares the largest circle that fits where walls meet with the thickest of those walls (the inscribed-circle method of the US Navy Foundry Manual and Campbell). Above 1.2 x it is costly: the junction freezes last and can shrink inside. Two walls at an angle are an L, three a T, four or more an X; for an X the first fix is to stagger the walls into two T junctions or to core the crossing.

- The part is cut square to each straight inside corner (a sharp edge or a rounding) at three places along it, and the circle is found on the outline of the cut, not on samples. The cuts of one junction are one finding.
- Equal walls in a T give 1.25 x with sharp corners, 1.31 x with R0.5 and 1.5 x with R2 on a 4 mm wall: a larger fillet makes the hot spot larger. A joining wall of about 0.6 x the other with an R0.8 fillet gives 1.18 x, which is no finding.
- A junction within 2 x the section of a feeder that `CAST-RISER` asks for, measured across the pull, counts as fed.
- `mold make` makes the same comparison where its risers and ingates stand on the part. One planted on a wall that runs past it on both sides is a T; one on the end of a section is not.
- Not seen: a junction along a curve (a round boss on a plate), which is `CAST-RISER`'s when it is thick, and one whose walls are shorter than 2.5 circle radii.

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

A wall measure counts where the hit face faces back (the two normals oppose by 0.7 or more) and the ball is at least half the ray. The section is the smaller of the two. The **nominal wall** is the median of the wall measures. Near drafted or sloped edges the ray meets a slanted face and reads a wedge; the faces-back test keeps those samples from reading as a thickness change.

### Limits of the geometry

- One flat parting plane, square to the pull. Stepped parting lines are not modelled: the check finds no step, and the shut-off faces of a step are checked only when you name them (`--shutoff`). A side action is modelled only as the user names it (`--side-action`): the check does not choose one, does not check the draft of the faces the slide forms, and `mold make` does not draw the slide.
- Rib spacing is checked between parallel ribs on one level only; the space between a rib and a wall, and the height of the steel between ribs, are not checked.
- A rib between two walls that is as high as they are splits both walls and the floor, and is not found as a rib (no `MOLD-RIB`, no `MOLD-RIB-TIP`). For a resin with no known wall range, the thin edge of a rib is not checked; the height note says so.
- A boss joined to a wall or rib is found when it goes at least half round (our own choice); a less-than-half cylinder on a wall is not a boss, and a thick section there can show as MOLD-THICK.
- `MOLD-WALL-VAR` takes no main wall from a region under 5 % of the wall area, so a part made only of many small panels of different thickness gets no finding. Nor does a deep wall that tapers far by its required draft alone. The web page has no field for flow leaders.
- Thickness and draft come from samples: a face smaller than the spacing can be missed.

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
- `sources`: the rule table holds the rules with sources, the material table is whole, every limit is used;
- `cast_junction`: the circle of L, T and X junctions against the one worked out by hand, the junctions under the limit, the fed ones, and the risers and ingates of the gravity mold;
- `solidcraft`: every part has a script and a SolidCraft output or is listed as awaiting it; the scripts use only known SolidCraft commands; the stored output gives the expected findings; the offered `solid.draft` steps, run through SolidCraft on the `draft` part, leave no MOLD-DRAFT finding.

Two lanes are opt-in:

- `MOLD_DOCKER_TESTS=1 cargo test -p mold --test step_reader` reads each STEP file through the reader container and checks the findings, and that the stored `.brep.json` matches a fresh read. CI runs it in the `machinability-step` job.
- `MOLD_SOLIDCRAFT_TESTS=1 cargo test -p mold --test solidcraft` runs SolidCraft headless on every script and design, and runs the check's offered `solid.draft` steps through SolidCraft on the `draft` part.

# mold make

`mold make` writes a SolidCraft command script that `solidcraft-cli run` builds into the two halves of an injection mold for one part and one machine (CamCraftLabs#234; the decision is in [decisions/234-mold-make.md](decisions/234-mold-make.md)).

    mold make part.brep.json --machine morgan-g100t --out part.mold.json [--part-out part.part.json]
              [--part-body NAME] [--material pp] [--pull +z] [--parting Z] [--shrink PCT] [--add-draft] [--format text|json] [--cavities 1|2|4]
              [--gate edge|fan|tab|tunnel|pin]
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

### Where the gate goes (CamCraftLabs#578)

    mold make ... [--gate-at -x|+x|-y|+y|X,Y] [--cosmetic F1,F2]

The edge gate sits on the parting line, at one of the four sides of the part. The candidates are the middle of each side's outermost edge and points a sixth of that edge apart. Each is measured: the wall the melt enters there (the thinner of the part's height and depth just inside the gate), the straight flow path to the farthest point of the part over the nominal wall, and the face it opens into. The choice, in this order:

1. No gate on a face named by `--cosmetic` (faces as `mold check` numbers them).
2. A candidate within the material's flow ratio (`materials.json`, as MOLD-FLOW) before one above it.
3. The thickest wall, within 5 % of the thickest candidate: gate into the thick section and fill thick to thin (Menges 5.7.1; Jones pp. 355-364).
4. An end of the part's long axis, when one side is more than 5 % longer: the melt fills one way along the length (Rees and Catoen pp. 46-47; Jones).
5. The shortest longest flow path (Dangel pp. 92-100), then -X, +X, -Y, +Y.

`--gate` is the gate type of CamCraftLabs#577; `--gate-at` is the place. `--gate-at` names a side (its best candidate) or a point on the outermost edge of a side at the parting plane (within 1 mm of that edge; a point on a curved or set-back part of the outline is refused). The mold layout (sprue, runner, well, vents, dowels) is drawn the same way for each side, turned by 90 degree steps; the cavity vent goes on the side across from the gate. The plan's `gate_place` holds the chosen place, the reason, the next two candidates with their numbers, and the weld-line risks: a hole in the part's section at mid-wall splits the melt, and the fronts meet behind it, on the far side from the gate, out to the part's edge. Both the choice and each weld-line risk are MOLD-GATE notes among the findings, so the panel and the page list them. The weld line is an estimate from straight flow paths, not a fill simulation; a hole smaller than the section grid (a fortieth of the part's smaller size, 0.25-2 mm) is not seen. The hole test marks a grid point off the part that has part material on all four axis rays, so a notch closed on all four rays (the inner corner of an S- or spiral-shaped outline) can be marked as a hole. Only the four outermost sides are candidates: a thick section set back from the outline gets the nearest side. Silicone and gravity molds keep their own gates.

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

**Where the gate goes.** On a flat face of the part that faces the floating plate (-Z, at or below the parting plane), where the longest flow path is shortest, not on a `--cosmetic` face and not into a section thinner than the wall when another place is free. `--gate-at X,Y` names the point (a side is refused). The part must be at least 0.55 mm thick there. With several cavities the gate is at the same place under each. The plan's `three_plate.gate_place` says where and why; the notes name the weld-line risks behind holes.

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

## Rotational molding

CamCraftLabs#618; the decision is in [decisions/618-rotational-molding.md](decisions/618-rotational-molding.md). Large hollow parts (tanks, bins, floats, cases) are molded from powder in a closed mold, so the gate, runner, shot, clamp and weld-line rules of injection do not apply.

    mold check part.step --process rotational [--material hdpe|ldpe] [--pull +z] [--parting H]

The check reads the part's outside skin, the side that the mold forms: the faces joined to the face with the highest point along X. A hollow part's inside skin is formed by the powder and is not checked for corners, draft or undercuts. An open part (a bin, an open case, a tank with a filler opening) has one skin, joined at its rim: there the face of each wall that is clearly less open to the surroundings than the face across the wall, or that lies in a hollow of the part (its rim rises above it all around, as the floor of a shallow tray), is taken as the powder side, with its neighbours that are less open than the face across their own wall, so that one skin gets one side up to the rim, when those faces are at least a quarter of the skin's area. A closed void of an open part is left out, as the inside skin of a closed part. A solid part, or one whose less open faces are only a bore or a pocket, is all outside skin. The numbers are from AMCP 706-312, Engineering Design Handbook: Rotational Molding of Plastic Powders (1975):

| Rule | Finding when | Limit |
|---|---|---|
| ROTO-CORNER | a sharp edge, or a round (cylinder) face of the outside skin under the radius | 3/16 in (4.8 mm); 1/4 in is better (pp. 2-7, 6-3) |
| ROTO-ANGLE | an outside corner (sharp convex edge or convex round) narrower than the limit | 90 deg, our own reading of "45 and 75 degree corners rarely fill" (p. 2-7) |
| ROTO-WALL | a face whose wall measure is under the least wall | 0.05 in (1.3 mm) (p. 6-4) |
| ROTO-PASSAGE | where the wall has the hollow behind it, the mold (outside skin to outside skin) narrower than 4 x the nominal wall | 4 x wall (p. 5-7) |
| ROTO-BOSS | a boss whose wall (radius less any hole on its axis) is over 1.5 x the nominal wall | bosses cannot be molded (p. 1-3), use inserts (p. 6-1); the 1.5 is our own |
| ROTO-PANEL (note) | a flat face of the outside skin wider than the limit in every direction | none in the source (pp. 2-7, 6-1); 250 mm is our own |
| MOLD-UNDERCUT, MOLD-DRAFT | as for injection, on the outside skin only | as for injection |

ROTO-TAPER (6-8 deg on deep ribs, joined double walls and handles, given for crosslinked PE), ROTO-THREAD (round or modified buttress threads) and ROTO-SHRINK (1.25-2.5 % on crosslinked PE) are rules of the table, not yet checked on the part. Sphere and torus faces carry no radius from the reader, so their radius is not measured. `mold make --process rotational` is refused with the reason, and so is **Make mold** in the plugin.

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

`data/mold/make/` holds, for five cases (`clean` on the Morgan-Press, `draft` with added draft on the Tormach, `boss` on the PIM-Shooter, `epoxy-clean` in EC-415 on the Morgan-Press, `resin-boss` in Mold Star), the two scripts, the STEP of the halves and of the scaled part as SolidCraft 0.58.0 made them, and their reader output. The `mold make lane` workflow (`.github/workflows/mold-make-lane.yml`, on a pull request that touches the mold crate or data, or by hand) installs SolidCraft 0.58.0 by its pinned digest, runs `tools/mold-make/make.sh` and uploads the output; the stored files are that output.

`cargo test -p mold` runs `make` (the plan: commands, shrink, draft, seat per machine, feed sizes, pins, block, findings) and `make_void`: the stored scripts are what `mold make` writes now, and the stored halves together leave exactly the scaled part plus the feed (sprue, runner, well, gate, vents, pin and dowel holes) as void, point by point on a grid, while each half holds only its own side of the parting plane. With `MOLD_MAKE_FRESH=<folder>` (set by the lane) it also checks that a fresh SolidCraft run gives the stored output.

### Resin-specific rib and boss walls

`MOLD-RIB` thickness and `MOLD-BOSS` wall limits use the selected resin's `rib_minimal` on an untextured cosmetic face, and `rib_slight` otherwise. The supporting wall and its opposite inward-ray faces determine the finish; mark the outside wall with the existing cosmetic-face setting. Texture relaxes only the face carrying it. A cosmetic face is treated as high gloss for PC. Bayer, *Part and Mold Design: Thermoplastics*, printed p. 25, Table 2-1, and p. 28 supply these guidelines. The numeric cells are in `materials.json`. The existing ABS, PC and nylon grades have values; PP, PE and every unlisted resin keep the 0.6 fallback, disclosed in a finding's reason. There is no new resin selection or setting. Thickness checks skip nominal walls at or below 1 mm; rib height, spacing and boss-joint checks still run. Between 1 and 1.5 mm the table is conservative. These are sink guidelines, not strength checks.
