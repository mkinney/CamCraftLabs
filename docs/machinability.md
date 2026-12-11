# machinability

Rates how easy a part is to mill on a 3-axis mill, and says why, with the place of each problem (CamCraftLabs#33). Findings are in the shared form of CamCraftLabs#34. Decisions: [decisions/33-machinability.md](decisions/33-machinability.md).

**Where each piece lives (CamCraftLabs#224).** The code, the web page, the Discord bot `/machinability` command, the MCP server and `data/machinability/` all stay in this repository: the plugin is released from `mkinney/solidcraft-machinability`, which holds only the release workflow (CamCraftLabs#222), and the CamCraft evaluation (CamCraftLabs#223) recommends that CamCraft run the MCP server as an outside program; CamCraft does not do so yet, because the proposal NeoTech/Camcraft#6513 waits for the maintainer. If the maintainer chooses the fold-in, the code moves into CamCraft then, by the fold-in pattern, and this note is revisited then. Decision: [decisions/224-machinability-home.md](decisions/224-machinability-home.md).

## Use

```sh
docker build -t camcraftlabs-step-reader tools/step-reader      # once; the STEP reader (OpenCascade, separate program)
cargo build --release -p machinability
target/release/machinability analyze part.step                   # text; --format json|markdown; --all, --sources
target/release/machinability analyze part.step --directions 4axis --tool-min-radius 3 --stock 80,60,30 --travel 300,200,200
target/release/machinability analyze part.step --travel 300,200,250 --workholding-height 60 --tool-length 90   # Z room for MACH-NEAR-TRAVEL
target/release/machinability analyze part.step --material stainless-304 --thread M6x1:12:16 --thread "1/4-20 UNC:10"
target/release/machinability analyze part.step --material titanium-6al4v --coolant mist   # the machine's coolant: flood (default), mist, air, none
target/release/machinability analyze part.step --finish 0.8                   # required finish Ra in µm (or 32uin); default standard, 3.2
target/release/machinability finishes                            # what each Ra choice means, with µin and sources
target/release/machinability analyze part.solidcraft             # a SolidCraft design, through SolidCraft headless
target/release/machinability render part.step --view iso-back > part.svg   # picture with the findings marked
target/release/machinability render part.step --page > part.html           # whole page: score, two pictures, findings
target/release/machinability mcp                                 # MCP server on stdio, tools analyze_part and render_findings
```

The page is one static file with no script and no outside request (its source links are plain links that a reader follows by choice): open it in a browser, the part stays on your computer. Views: `iso`, `iso-back`, `top`, `bottom`, `front`, `back`, `left`, `right`. Marked faces are coloured by severity (unsafe reddish purple, will fail vermillion, costly orange, note blue); each finding has a numbered dot, in the order of the list. MCP tool `render_findings(path, view?, format?, ...)` takes the inputs of `analyze_part` and returns the SVG (`format` `svg`, default) or the page (`html`). Decisions: [decisions/33-machinability-picture.md](decisions/33-machinability-picture.md).

A `.json` file in the reader form (`data/machinability/parts/*.brep.json`) is analyzed without the container. `MACHINABILITY_READER` replaces the `docker run` command (for a host that has the `OCP` Python package; it gets `- 0.1` as arguments and the STEP text on stdin).

A SolidCraft design (`.solidcraft` or `.sc`) is read through SolidCraft headless: the program runs `solidcraft-cli run <design> --out <temp>.step` as a separate program (nothing of SolidCraft is read, traced or linked) and sends the STEP it writes to the STEP reader; the temp files are removed before the call returns. `MACHINABILITY_SOLIDCRAFT` replaces the command, as `MACHINABILITY_READER` does; a design that cannot be read gives one error naming that variable, and the failure error keeps the temp paths out of it. The command scripts of the test parts (`tools/solidcraft-parts/*.json`) go the same way, and the designs saved from them are in `tools/solidcraft-parts/designs/`. The Discord bot `/machinability` does not run uploaded designs yet: its host keeps the memory-only rule of decision 44, and the follow-up needs the owner's call. Decisions: [decisions/33-solidcraft-input.md](decisions/33-solidcraft-input.md).

### The finding card (CamCraftLabs#269)

Each finding is shown the same way in the `render --page` file and the browser page (the CLI text and `--format markdown` follow the layout of the score table section below, CamCraftLabs#282): the rule's title in bold, then the bold labels **Where**, **Measured** and **Why it matters** with plain text after them, then **Fix** as a list with each trade-off in a lighter line under its fix, and the **Sources (n)** last, one per line, each web address a link (a new tab, `rel="noopener"`); a book stays plain text with its edition and pages. On the pages the sources sit in their own small box, closed until opened. Each card has two pictures: a close-up of this part (the renderer above, turned to the side that shows most of the finding's faces, zoomed to them, the faces drawn in the severity colour on top of the grey part; a finding that marks no face shows the whole part), and the sketch of its rule, `data/machinability/pictures/<rule id>.svg`. The sketches are our own drawings, made from scratch; none is copied from a book, web page or vendor. A test keeps one sketch for every rule id and checks that each is a small SVG with nothing that runs or loads. In the browser page, clicking the close-up selects the finding in the 3D view; the pictures are `data:` images, so the page still asks nothing of any other site. Decision: [decisions/269-finding-cards.md](decisions/269-finding-cards.md).

MCP tool `analyze_part(path, directions?, tool_min_radius?, stock?, travel?, machine?, workholding_height?, tool_length?, material?, threads?, finish?)` returns (`finish`: `"standard"`, an Ra in µm as a number or string, or `"63uin"`; its description lists each Ra choice in plain words): `score`, `verdict`, `setups`, `setup_directions` (the sides in plain words: `top`, `front`, `top-front` ...), `setups_text` (the score line's text, for example `2 setups: top, bottom`), `faces` (the B-rep faces read), `tool_min_radius` (the smallest tool radius the checks used), `checks` (the titles of the rules that ran), `summary` (the plain summary that the page, the CLI text and markdown show when there are no findings, for example `No problems found: all faces reachable in 1 setup (top). Checked: ... Not checked: see the notes below.`; with findings it starts with the problems: `2 problems in 73 places. Checked: ...`), `problems` (the problems and their places, for example `2 problems in 73 places`, or `no findings`), `deductions`, `report` (the findings), `marks` (the faces, the point and the `group` of each finding, in the same order, for a picture), `groups` and `envelope` (the part in the travel, when a travel or machine is given).

### The score table and the text report

The score table (CamCraftLabs#282) is the same in the CLI text and Markdown, `render --page` and the web page. Each row has a severity dot in the legend colour, the rule's title from `rules.json`, the rule id (short in the CLI, without `MACH-`), the findings and the points off. On the page and the web page the findings are the places, after the problems of the rule (CamCraftLabs#263): Rule, Problems, Places, Points off. Rows are sorted by points off, then by the worst severity, then by rule id. Points are whole numbers when they are whole ("8", "50"), else they have one decimal. The numbers are right-aligned. A Total row adds them up, and says "capped at 100" when more than 100 points are off, because the score stops at 0. On the page and in `render --page`, each title links to the rule's first finding card. On the web page the link also chooses the card, so the 3D view marks its faces. Each `deductions[]` entry in JSON has `title`, `severity`, `count` (the places) and `problems`.

After the table, `analyze --format text` gives one card for each problem. A problem is a group of the repeated findings below (CamCraftLabs#263), the same as the cards of the web page. Each card has a heading (CANNOT BE MADE, COSTLY, NOTE or UNSAFE, then the title, the place count and the card number), then Measured and Limit, Where (the first three places; `--all` lists every place), Why, the numbered fixes with their trade-offs under them, and the sources as [n]. `--sources` prints the sources in full at the end. Colour is used only on a terminal: there is none when the output is piped or `NO_COLOR` is set. A part with no findings gets the plain summary and the notes it points to. `--format markdown` follows the same layout. `--format json` is still the complete analysis.

### Repeated findings (CamCraftLabs#263)

Findings of one rule with the same severity, measured value, limit and reason are one problem in several places, a **group**: the 72 sharp corners of a plate with 18 slots are "1 problem in 72 places". The text and Markdown output (one card per group, its places cut to three without `--all`), the HTML page and the web page show each group once, with its count, the measured value and limit, the reason, the sources and the fixes, and then the list of its places (collapsed on the pages, `<details>` in Markdown). A group is one finding card (above): its title says its count, it has no single **Where**, its close-up shows the faces of all its places, and its list of places comes before the sources. A finding that differs (another value, another rule) is its own group. The JSON keeps every finding; `groups` lists each group with its `id`, `rule_id`, `severity`, `title`, `measured`, `limit`, `why`, `count` and `findings` (indexes in `report.findings`), and each mark names its `group`. The picture numbers each dot with its group, the number of its card. Decision: [decisions/263-grouped-findings.md](decisions/263-grouped-findings.md).

## Tool directions

The check asks which faces a tool reaches along a fixed direction, and how few directions reach them all (the setups). The choices, the same on the page, the CLI (`--directions`) and MCP (`directions`):

| Choice | `--directions` | Directions | Setups |
|---|---|---|---|
| 3-axis, one setup: from the top only (+Z) | `top` (default; also `3axis`) | +Z | one |
| 3-axis, flip the part: any of the 6 sides | `6` (also `flip`) | the 6 sides | one for each side used (the part is turned in the vise) |
| 4-axis indexing: rotary A around X | `4axis` (A around X), `4axis-b` (B around Y); a `-reclamp` suffix (`4axis-reclamp`, `4axis-b-reclamp`) adds the two ends of the rotary axis | 8 square to the rotary axis at 45 degree steps (A: top, top-front, front, bottom-front, bottom, bottom-back, back, top-back), plus the 2 ends on a re-clamp | one clamping; each rotary position used counts; a re-clamp adds the ends |
| 5-axis 3+2 (indexed) | `3+2` | the 6 sides and the 12 directions at 45 degrees between two of them | one clamping; each tilt used counts |
| a list | `+z,-x,..` | those axis directions | |

The sides are named as the views of the picture: top +Z, bottom -Z, front -Y, back +Y, right +X, left -X; a 45 degree direction joins two (`top-front`). Without a re-clamp, the 4-axis choice does not reach a face that only the end of the rotary axis sees (the `+X` side for A).

**Reach, not touch (CamCraftLabs#336).** A face counts as reached from a direction only where the tool can cut it properly from there, not where it only touches it edge-on (`src/approach.rs`):

- A plane face normal to +Z (or -Z) that the top (or the bottom) reaches over at least half its area is a floor, and is cut from the top (or the bottom). A side direction, which would only run along it, does not count for it. Only Z: the part's Z is its orientation in the vise as modelled, so a wall square to X or Y is still cut by the flank from the top and needs no side setup.
- A face that turns away from a direction somewhere (a rounded or freeform wall seen from the side) counts for that direction only where it faces the tool by about 10 degrees or more (`MIN_APPROACH` = 0.17, the sine). Along its outline the tool only grazes it. The angle is our own choice, not a number from a source.
- The wall-height checks (MACH-THIN-WALL) still use the plain contact, because the flank of a tool along a wall measures the wall.

Before this, `loft_overhang` with `--directions 6` had 3 setups (right, back, front) and no top: its block top was "reached" edge-on from the sides. Now its plan is top, right, left, back and front. 12 % of the block top under the boss that leans out is out of reach (MACH-UNDERCUT).

**The setup plan.** Each setup names the faces it cuts and how the part is held in it, in the CLI text (a `setup` line per setup under the facts line), Markdown, `render --page`, the web page (after the setups), the MACH-SETUPS finding, and JSON (`setup_plan`: `side`, `direction`, `faces`, `hold`; `setup_plan_text`). Each face that needs a tool goes to the setup that reaches most of it (the first on a tie). Stock faces (on the bounding box, see `machine_stock_faces`) need no tool and are not listed, so the top of a boss that is the top of the part is not listed either. The hold of a setup, with the part turned that side up (`src/plan.rs`):

1. **Vise:** two opposite plane faces parallel to the tool direction, facing apart, neither cut in this setup, sharing at least `min_grip` of height and `min_grip` of length; below the top of that shared band, nothing of the part sticks out past the two faces (the part does not overhang the jaws).
2. **Seat**, when there is no vise pair: a plane face at the bottom (normal against the tool), not cut in this setup, at least `min_grip` by `min_grip`, with the whole part over it (the part does not overhang it). The plan names a fixture plate with screws through the part's own holes, double-sided tape or glue, or a vacuum table (a thin plate gets this).
3. **None:** MACH-HOLD.

When a side setup cuts faces that lean out over the part (an overhang: a normal pointing down by `MIN_APPROACH` or more), the MACH-SETUPS finding names them and says to try a lollipop (undercut) end mill from the top, or a 4th axis or 3+2, before more side setups.

**Simultaneous 5-axis is not rated.** The check is reach along fixed tool directions; a part that needs continuous 5-axis motion gets findings for the faces that no fixed direction reaches.

## Machines

Pick the machine by maker and model instead of typing its travel (CamCraftLabs#276). The list is `data/machinability/machines.json`: 44 mills and routers (Tormach, Haas, DN Solutions, EMCO, Fehlmann, Mikron, Carbide 3D, Inventables, Sienci, Makera, Ooznest, SainSmart), each with its X, Y and Z stroke in mm, the figures and units the maker publishes, the source and the date it was read, and a note where the source is weak (a reseller listing, a page that was not fetched directly, makers' pages that disagree). Decisions: [decisions/276-machine-travel.md](decisions/276-machine-travel.md).

```sh
target/release/machinability machines                     # all, with travel in mm and inches; --format json
target/release/machinability machines 770                 # every word must be in the maker, model or id: the Tormach 770s
target/release/machinability analyze part.step --machine tormach-770mx   # the machine's travel, as --travel
```

`--machine` takes an id, or words that match one machine (`--machine "pcnc 440"`); words that match several give the list of their ids. `--machine` and `--travel` together are refused. MCP: `analyze_part`, `render_findings` and `apply_fix` take `machine` (instead of `travel`), and the tool `list_machines(query?)` returns the list.

The ids are CamCraft's machine file names (`assets/machines/*.mch`). Each file's travel (max minus min, `data/support/machines.toml`) was checked against the maker's stroke: `camcraft_check` is `same`, `half` (the file models the axis around home, so its span is twice the stroke; most files) or `differs` (the spec sheet is used). CamCraft files that are not mills (lathes, EDM, laser, the 1300PL plasma table), generic templates, and machines with no published travel are in `left_out`, each with the reason. Check the travel against your own machine: a machine can be an older version or have options.

On the page, "Machine" has a search field, the maker and the model; picking one fills "Machine travel" (which stays editable) and shows the travel in mm and inches with its source. "None" empties the travel again unless you changed it. A machine entry may also name its coolant (`coolant`: `flood`, `mist`, `air` or `none`, with `coolant_source`); picking it, or `--machine` / MCP `machine`, then fills the coolant setting, unless `--coolant` (MCP `coolant`) is given. No entry names one yet: the travel research did not record the coolant, so the setting stays as chosen until an entry is added from the maker's data.

**Envelope and Stock in the 3D view.** When the travel is set (a picked machine or typed values), the view has an **Envelope** toggle, on when the travel is first set: the travel as a box outline around the part, with its X, Y and Z sizes labelled. The part sits in the middle of it (the page knows no setup position). An axis on which the part is longer than the travel is drawn in the colour of "cannot be made as designed", and its label gives the part's length. Choosing the MACH-TRAVEL finding marks the box in yellow and turns it on. With a stock size, a **Stock** toggle draws the stock box the same way (MACH-STOCK marks it). The axes are those of the part as it lies in the file; MACH-TRAVEL and MACH-STOCK also try the part turned, so an axis can be marked while the part fits when turned (no finding then). The colours follow the light or dark system theme.

## Apply fix

"Apply fix" changes the part so that a finding goes away, checks it again and writes the changed part (CamCraftLabs#264). The first fix is MACH-SHARP-CORNER: the flagged inside corners are rounded with one radius, by default 1.3 times the smallest tool radius (the rule's own fix text). Decisions: [decisions/264-apply-fix.md](decisions/264-apply-fix.md).

```sh
target/release/machinability fix part.step --rule MACH-SHARP-CORNER --out fixed.step              # every sharp corner, R = 1.3 x tool radius
target/release/machinability fix part.sc --rule MACH-SHARP-CORNER --radius 2 --out fixed.step     # also writes fixed.sc (--save to name it)
target/release/machinability fix part.step --rule MACH-SHARP-CORNER --finding 3 --out fixed.step  # one finding (numbers as in the list, from 1; repeatable, or 3,5)
target/release/machinability fix part.step --rule MACH-SHARP-CORNER --like 3 --out fixed.step     # every finding of the group of finding 3 (same rule, measure and limit)
```

The CLI and the MCP tool give the fix to SolidCraft headless as one `solid.fillet` step (a point on each corner edge and the radius): on a design (`.sc`, `.solidcraft`) the step is added to the design, and the changed design is saved with its STEP; a STEP file is opened by SolidCraft (`--in`) and filleted the same way. The changed part is read and checked again before anything is written: if a chosen corner is still sharp, or the volume did not grow by the fillets' exact amount (within 2 %), nothing is written and the command says why. The answer lists the findings that are gone, those still there and any new ones, with the score before and after (`--format json` for all of it). `MACHINABILITY_SOLIDCRAFT` replaces the SolidCraft command as for `analyze`. Other options are those of `analyze`.

MCP tool `apply_fix(path, rule, out, radius?, findings?, like?, save?, ...)` does the same (and takes the settings of `analyze_part`); it returns `out`, `save`, `outcome` (score before and after, volume, findings gone, kept and new) and `script` (the SolidCraft steps).

The page has "Apply fix" too, for STEP files, without SolidCraft: its own exact fillet (see below).

The SolidCraft plugin applies the fix to the design open in SolidCraft: **Fix chosen**, **Fix all like chosen** and **Fix all sharp corners** in its panel, or **Fix corners** on the ribbon (**Fix sharp corners** in the Plugins menu) with a dialog. The fillet is a step of the design, one Undo takes it back, and a fix that fails the check is rolled back ([machinability-plugin.md](machinability-plugin.md), Apply fix).

## In the browser

`crates/machinability-web` is a static page (WebAssembly) on the evaluation site, <https://craftydevs.org/camcraft/labs/machinability/>: drop a STEP file anywhere on the page (or choose one) and get the score, the setups, the deductions, the findings and a 3D view (drag to turn, wheel to zoom). Click a finding to mark its faces in yellow (the other findings keep their colours); click it again, or Clear, to drop the mark, and use the up and down keys to move between findings. The legend entries are filters with their counts: a kind that is off hides its findings and its face colours, and "All" shows every kind again. On a wide screen the 3D view stays beside the findings list, which scrolls on its own; on a phone the view sticks to the top and the list scrolls under it. The key under the view is a list, one line per item with each colour swatch at the left of its own line (CamCraftLabs#333): the chosen finding's yellow, the filters and see-through faces, the mouse controls, Envelope and Stock, and the two colours of an axis that is too long or tight. On a wide screen the view takes what the key leaves, so the whole key stays on the screen; on a phone the key scrolls away above the list. The line under the file chooser names the file being checked ("Checking: part.step"), the same for a drop, a choice, the example part and a fixed part (`part-fixed.step`); a file that cannot be checked clears it. A repeated problem is one card (CamCraftLabs#263): click it to mark the faces of all its places, or open its list of places and click one to mark only that one. The 3D view draws the part's edges (the B-rep edges, not the mesh triangles) as thin lines: light on the dark view, dark on Solid grey faces and on the coloured faces of findings (so the edges of the chosen yellow faces show), at least 3:1 on each. Buttons over the view (#272): Edges on or off; the faces without a finding Solid (shaded grey), See-through (the default, so a hidden marked face shows) or Hidden (the edges only, a wireframe); Finding colours on or off (off: only the chosen finding stays yellow); the standard views Iso, Top, Front and Right, where a second click or a Shift-click gives the back side (Iso from the back, Bottom, Back, Left); and Fit all. Choosing a finding turns the view to look at its faces from outside and zooms to them; Fit all shows the whole part (and the shown Envelope and Stock boxes) again from that side, and a double-click resets the view. The buttons keep their choice while you pick findings and load other parts. Without WebGL the page still lists the findings; the view, its buttons and the key on how to use them are hidden. The file stays on your computer: the page asks only its own site for its files (and for an example part, if you press one of the two example buttons: the T-slot, or the demo part of CamCraftLabs#267 with every kind of finding, both STEP files of the build); nothing is uploaded. The same settings as the CLI are on the page (directions, smallest tool radius, stock, travel, vise or fixture height, tool length, material, threads). With a machine travel, an axis the part uses more than 70 % of is drawn in the costly colour on the Envelope box of the 3D view, with its share in the label, and a drawing under the score shows the part in the travel, one bar per axis, Z stacked as workholding, part and tool with its holder (MACH-NEAR-TRAVEL, CamCraftLabs#278).

```sh
rustup target add wasm32-unknown-unknown
sh crates/machinability-web/build.sh target/machinability-web     # page and the two example parts
cargo build --release -p machinability                             # the CLI, the reference
node crates/machinability-web/web/test.mjs target/machinability-web target/release/machinability
node --test crates/machinability-web/web/list.test.mjs crates/machinability-web/web/view.test.mjs crates/machinability-web/web/style.test.mjs crates/machinability-web/web/file-name.test.mjs   # list, edges, camera, colours, file name
node --test crates/machinability-web/web/files.test.mjs crates/machinability-web/web/intro.test.mjs  # files taken, page text (#330)
node crates/machinability-web/web/smoke.mjs target/machinability-web   # headless Chrome (list, layout, view buttons by pixels, view key, file name, no WebGL)
node crates/machinability-web/web/svg-labels.mjs data/machinability/pictures   # every sketch label inside its picture, none overlapping
target/release/machinability render data/machinability/parts/undercut.brep.json --page > target/theme-static.html
node crates/machinability-web/web/theme-test.mjs target/machinability-web --static target/theme-static.html   # light and dark
```

STEP files only (CamCraftLabs#330): the file chooser takes `.step` and `.stp`. A dropped SolidCraft design (`.sc`, `.solidcraft`) is not checked on the page; the status line gives one sentence that points to the [SolidCraft plugin](machinability-plugin.md), which rates the design itself, keeps its parameters and makes fixes as real features. The page no longer loads the in-page design reader of CamCraftLabs#255 (a 152 MB module); `crates/machinability-sc` and its native tests stay in the repository, unused by the page (see [decisions/330-step-only-page.md](decisions/330-step-only-page.md)). The top of the page is short: a one-line lead, the examples line, the privacy box, and the drop box with a one-sentence hint whose rest is behind "More" (`web/intro.test.mjs`; light and dark in `web/theme-test.mjs`; 1366 x 768 and a phone width in `web/smoke-intro.mjs`).

Light and dark (CamCraftLabs#270): the page follows the system setting (`prefers-color-scheme`) by default; the Auto / Light / Dark buttons in the header override it, and the choice is kept in the browser's `localStorage` (`web/theme.js`). Every colour is a CSS variable in `web/style.css`, with one light and one dark set. The 3D view reads its colours from the same variables as its legend. The view background is dark in both themes: the chosen-finding yellow cannot keep 3:1 against a light background. Marked faces are never shaded below 80%, so each severity colour and the yellow keep at least 3:1 against the view background. Text keeps at least 4.5:1 (WCAG AA) in both themes. The static `render --page` follows `prefers-color-scheme` only (it has no script). Its picture background and dot rings use the classes `mv-bg` and `mv-ring`, and pictures in a finding card follow the theme through `currentColor`, the classes `pic-paper`, `pic-ink` and `pic-line`, or white paper with near-black ink (`#ffffff`, `#222222`, `#555555`). `web/theme-test.mjs` checks all of this in headless Chrome.

No container is needed: a Rust STEP reader (`monstertruck-io`) and our own face mesher replace the OpenCascade reader, and give the CLI's findings on every test part in `expected.json` (eighteen; `tests/parts.rs` and `web/test.mjs` take the list from that file). Plane and cylinder faces are exact. B-spline faces (`B_SPLINE_SURFACE_WITH_KNOTS`, rational ones too) are meshed numerically within the 0.1 mm deflection, the interior grid refined until every triangle is that close to the surface; the SolidCraft parts `loft_boss` and `loft_overhang` (lofts) and `spline_logo` (an extruded fit spline), from `tools/solidcraft-parts/`, and the exact parts of `crates/machinability-web/tests/bspline.rs` (among them a pyramid of three-sided B-spline faces with a pole at the apex, plain and rational) pin them (CamCraftLabs#258). Cone, sphere, torus and swept faces go the same way and no test part has them yet. A face on a STEP surface kind the reader does not take is refused with the face and the kind named ("face 8: offset surface (OFFSET_SURFACE) is not supported yet"), and so is a freeform face that cannot be meshed ("face 8 (B-spline surface): ..."). Decision: [decisions/97-step-reader.md](decisions/97-step-reader.md).

"Apply fix" on the page (CamCraftLabs#264): a MACH-SHARP-CORNER finding has the buttons "Apply fix: round this corner" and "Round all N corners like this" (its group), and "Round all sharp inside corners" takes them all; the corner radius field defaults to 1.3 times the smallest tool radius. The page rounds each corner with an exact cylinder face and two circle arcs in the part's own B-rep (`src/fillet.rs`), writes the changed STEP, reads it again with its own reader, checks it (one round face of the radius per corner, the volume grown by the fillets within the mesh tolerance, no chosen corner still flagged) and only then shows the new result, the findings gone, kept and new, and "Download changed STEP". It does only the case it can do exactly: a straight corner edge between two flat walls, each end on a flat face at right angles to the edge with three edges meeting there, room on each wall for the fillet, one solid, millimetre or metre units. Anything else (an inch file, a corner that is not a straight edge between planes, two chosen corners at one point, a wall too short for the radius, an outside corner) is refused with a message and nothing changes; use the CLI with SolidCraft then. The fillet is the same part SolidCraft makes: on both test parts the page's changed part and SolidCraft's read to the same volume (`tests/fix.rs`). A SolidCraft design is fixed in SolidCraft with the plugin, or with `machinability fix <design>.sc`.

### Example reports

The report pages of the SolidCraft test parts (the table below) are at <https://craftydevs.org/camcraft/labs/machinability/examples/> (CamCraftLabs#256): an index with each part's score, verdict, finding count and what it is meant to show, and one page per part made with `machinability render <part> --page` (score, the two pictures, setups, findings with their fixes and sources). The machinability page links them.

`scripts/site/machinability_examples.py` writes them, and `scripts/site/build.sh` runs it on every site build with the CLI of that commit, so the pages follow the rules; they are deployed with the machinability folder (`labs-site.yml`). The site build reads each part from the stored output of its design (`data/machinability/solidcraft/<name>.brep.json`), so CI needs no SolidCraft; `--from-designs` reads the designs (`tools/solidcraft-parts/designs/<name>.sc`) through SolidCraft headless instead:

```sh
cargo build --release -p machinability
python3 -I scripts/site/machinability_examples.py --out target/examples --cli target/release/machinability
python3 -I scripts/site/machinability_examples.py --out target/examples --cli target/release/machinability --from-designs
MACHINABILITY_SOLIDCRAFT_TESTS=1 python3 -I -m unittest discover -s scripts/site -p 'test_machinability_examples.py'
```

The tests (`scripts/site/test_machinability_examples.py`) build the pages with the real CLI and check them against `expected.json` and the output check; with `MACHINABILITY_SOLIDCRAFT_TESTS=1` they also build them from the designs and check that both ways give the same pages.

### Why a SolidCraft design rather than a STEP file

A STEP file is the dead shape of a part; a SolidCraft design (`.sc` or `.solidcraft`) is the part as it was built. The page reads STEP files only and sends designs to the SolidCraft plugin; it says this under its drop box in one sentence, and the rest behind "More" (CamCraftLabs#330):

1. **Fixes as real features (works now).** A fix such as rounding sharp inside corners (CamCraftLabs#264) is made as a real SolidCraft feature, and you get back a changed design that you can still edit and undo. From a STEP file only the dead shape can be changed, and a fix that cannot be made exactly on it may be refused. The SolidCraft plugin, the command-line tool (`machinability fix part.sc`) and the MCP tool `apply_fix` do this now (see [Apply fix](#apply-fix)); the browser page fixes STEP files only.
2. **Parameters (works now).** The design keeps its parameters, so you can change a size and check again. The SolidCraft plugin rates the open design; the command-line tool and the MCP server read designs through SolidCraft headless (above).
3. **Thread and hole data from the design (coming).** Today threads are named by hand (`--thread`, or the threads box of the page), because a STEP file carries none. Not working yet: the design is read only as its STEP shape.

When an item starts to work, its "coming" goes from the note on the page (`crates/machinability-web/web/index.html`) and from this list; `scripts/site/test_machinability_examples.py` checks that the note and this list say the same.

## In SolidCraft

A SolidCraft plugin rates the open design with the same reader and settings and shows the findings in a docked panel; a click on a finding selects its faces. Install, use and limits: [machinability-plugin.md](machinability-plugin.md) (CamCraftLabs#220).

## Settings and defaults

| Setting | Default | Meaning |
|---|---|---|
| directions | `top` | `top` (+Z only, one setup), `6` (the 6 sides, the part flipped), `4axis[-b][-reclamp]` (4-axis indexing), `3+2` (6 sides and 12 diagonals), or a list `+z,-x`; see [Tool directions](#tool-directions) |
| tool_min_radius | 3.0 mm (a 6 mm end mill; 1 mm before CamCraftLabs#261) | smallest tool radius in use; also the room beside a wall that a tool needs; features narrower than its diameter are flagged. Common end mills: 3 mm = R1.5, 1/8 inch = R1.59, 6 mm = R3, 1/4 inch = R3.18, 3/8 inch = R4.76, 10 mm = R5, 12 mm = R6, 1/2 inch = R6.35. Molds and dies often use smaller tools: lower it for them |
| max_depth_ratio | 4 | pocket depth to width, inside radius depth to diameter |
| min_wall | 1.0 mm | thinner walls and floors are flagged |
| max_wall_ratio | 12 | wall height to thickness |
| max_hole_ratio | 3 | hole depth to diameter (Bralla 2nd ed. pp. 4.47, 4.50; Machinery's Handbook 29th ed. p. 1064; CamCraftLabs#190) |
| max_through_floor_ratio | 3 | MACH-HOLE-FLAT-BOTTOM offers "make it a through hole" only when the material under the floor is thinner than this many diameters (the example limit of CamCraftLabs#274); a `Settings` field with no flag, like `max_hole_ratio`, and the material does not change it |
| spacing | 1.0 mm | sample grid on the surface |
| machine_stock_faces | false | the faces of the stock block (planar, on the bounding box) need no tool |
| stock, travel | none | part must fit, in some orientation; `--machine` sets the travel of a listed machine (see Machines); a part that fits but uses more than 70 % of an axis of the travel loses points (MACH-NEAR-TRAVEL) |
| workholding_height | 100 mm, at most a quarter of the Z travel | height of the vise or fixture under the part (`--workholding-height`): the Z room of MACH-NEAR-TRAVEL. A round planning value, not a measured vise: set your own. On a short Z (a router with 152 mm) the default is a quarter of the travel (38 mm) |
| tool_length | 100 mm, at most a quarter of the Z travel | longest tool with its holder below the spindle (`--tool-length`): the Z room of MACH-NEAR-TRAVEL. A round planning value: set your own. A given value is used as given |
| material | `aluminum-6061` | work material, from `data/machinability/materials.json` (`--material`); sets the score factor and may make `min_wall` and `max_hole_ratio` stricter (see below) |
| coolant | `flood` | the coolant the machine has: `flood`, `mist`, `air` (air blast only) or `none` (dry) (`--coolant`, MCP `coolant`, the page's Coolant list); a picked machine whose data names its coolant fills it (else it stays as chosen). MACH-COOLANT is raised when the material wants more (see below) |
| min_grip | 3.0 mm | height a vise jaw needs to hold the part (MACH-THIN-PART), and the side of the square two clamp faces must share (MACH-CLAMP) |
| threads | none | threads the part needs, as `SPEC:DEPTH[:HOLE_DEPTH]` in mm (`--thread`, repeatable): `M6x1:12:16`, `1/4-20 UNC:10`, `#10-32:8`, `1/8-27 NPT:10`, `M8x1 LH:10`. A STEP file carries no thread data, so threads are named here; a hole depth makes it a blind hole |
| finish_ra | `standard`: Ra 3.2 µm (125 µin) | required surface finish of the whole part (`--finish`, MCP `finish`, the page's "Required surface finish"): `standard`, an Ra in µm (`1.6`, `0.8um`) or in µin (`63uin`); MACH-FINISH, see [Required surface finish](#required-surface-finish-camcraftlabs292) |

The limits are rules of thumb. They are settings, and the rules table says so.

### Required surface finish (CamCraftLabs#292)

Ra is the average height of the surface's peaks and valleys above and below its centre line, in micrometres (µm) or microinches (µin; 1 µin = 0.0254 µm); smaller is smoother. A finish callout is a maximum: any smoother surface is accepted. (Machinery's Handbook 29th ed. pp. 737, 746; Fitzpatrick 3rd ed. pp. 206, 210.)

A STEP file carries no finish callouts, so the checker takes one required finish for the whole part; the default is the standard machined finish, Ra 3.2 µm (125 µin), the usual drawing default (Machinery's Handbook 29th ed. p. 743: a drawing note that makes 3.2 the finish of all surfaces; Fitzpatrick 3rd ed. pp. 206, 210: 125 µin is standard when none is given). Per-face values are an open item: they wait until finish notes can be read from the model. The choices (page, `--finish`, MCP `finish`; `machinability finishes` prints this list):

| Ra µm | Ra µin | What it is like | Typical use |
|---|---|---|---|
| 6.3 | 250 | rough cut: tool marks easy to see and to feel | clearance faces that touch nothing, chased threads |
| 3.2 | 125 | standard machined finish (drilled, turned, milled): marks visible, fairly rough to the touch, a fingernail drawn across it leaves a trail | the usual drawing default; most machined faces: brackets, pads, bases, housing fits, faces for soft gaskets |
| 1.6 | 63 | better machined finish: faint marks, made like the standard one with one extra cut | gasket faces, datum faces for tolerances under 0.025 mm, keys and keyways, cams |
| 0.8 | 32 | quality finish: marks barely visible, the smoothest finish a fingernail still catches on | slideways, general journal bearings, push fits, sliding faces of mating parts |
| 0.4 | 16 | precision finish: smooth to a fingernail, made with abrasive work after machining | pistons, bores for O-rings, precision journal bearings, hydraulic cylinder walls, plastic mould faces |
| 0.2 | 8 | high-precision finish: very smooth, needs a second abrasive process; it may look shiny, but shine is not a measure of Ra | crankpins, valve seats, seats of rolling bearings, rolled threads |

Sources of the descriptions: Fitzpatrick, Machining and CNC Technology (3rd ed., McGraw-Hill, 2014), p. 210; Bralla (ed.), Design for Manufacturability Handbook (2nd ed., McGraw-Hill, 1999), Table 1.4.2, p. 1.28. They are in `data/machinability/finish.json`, which the page, `--help`, `machinability finishes`, the MCP description and the findings all read; a test keeps this table equal to it.

MACH-FINISH (the bands and processes are in `finish.json`, each with its printed page):

- Ra 3.2 and rougher: no finding.
- Finer than 3.2 down to 1.6 (note): a finishing pass after roughing (a light last cut with a sharp tool, a higher speed and a slower feed; 63 µin takes one extra cut: Fitzpatrick pp. 208, 210) and a wiper insert on face-milled flats (a long flat land that smooths the feed marks; best in short-chipping materials, not always successful in steel: Sandvik Coromant, Modern Metal Cutting pp. X-51, X-54). Cost: about 440 % of a rough-machined face against 200 % for 125 µin (Bralla p. 1.18).
- Finer than 1.6 down to 0.8 (costly): roughing and two finishing cuts, slower feeds, sharp tools and a rigid setup (Fitzpatrick p. 210; Sandvik p. X-58); about 720 % (Bralla p. 1.18).
- Finer than 0.8 (0.4 and 0.2; costly): milling's usual range ends at Ra 0.8 µm (Machinery's Handbook 29th ed. p. 739), so a second process follows milling. One finding for each kind of face the part has (bores, flat faces, 3D faces), naming the processes that fit that kind and the material, and why the others are left out:

| Process | Faces | Materials (finest Ra in normal practice) | Source |
|---|---|---|---|
| roller burnishing | bores, flat faces (a burnishing head) | ductile metals: steel, stainless, aluminium, copper alloys 0.2 µm (8 µin); cast iron (low ductility) only 0.46 µm (18 µin); not titanium, nickel alloys, plastics or wood | Bralla pp. 4.199-4.200, 4.203, 4.205 |
| honing | bores | steel, stainless, cast iron, aluminium and copper alloys, plastics 0.1 µm; titanium and nickel alloys 0.25 µm (10 µin) | Bralla pp. 4.187, 4.189-4.190; Machinery's Handbook p. 739 |
| surface grinding | flat faces | steel, stainless, cast iron, brass, plastics, Inconel 718 and 625 (costly to grind) 0.2 µm; not aluminium or copper (they clog the wheel); no data for titanium | Bralla pp. 4.174, 4.177, 4.182; Machinery's Handbook p. 739 |
| lapping | flat faces | steel, stainless, cast iron, titanium, nickel alloys 0.1 µm; soft materials such as aluminium and plastics lap less satisfactorily (trapped abrasive wears the mating part) | Bralla pp. 4.193-4.195 |
| polishing (final abrasive work) | 3D faces | steel and stainless (mould surfaces) 0.1 µm | Fitzpatrick p. 210; Machinery's Handbook p. 739; Sandvik p. X-59 |

The issue text said roller burnishing does not suit cast iron; Bralla p. 4.203 lists grey, malleable and nodular cast iron among the burnished materials, with a coarser finish (p. 4.205), so cast iron gets it only for a finish of about 0.46 µm and coarser. A face kind with no fitting process says so (for example a titanium or nickel-alloy bore at 0.2 µm, or any wood face). Decision: [decisions/292-surface-finish.md](decisions/292-surface-finish.md).

The material is aluminium 6061 when none is given (CamCraftLabs#33 web research pass; [decisions/33-machinability-web.md](decisions/33-machinability-web.md)). The materials are aluminium 6061 and 7075, brass C360, steels 12L14, 1018, 1045 and 4140, stainless 303, 304, 316 and 17-4 PH, titanium 6Al-4V, Inconel 718 and 625, and the plastics acetal, nylon, PEEK, polycarbonate and PTFE. Each has a machinability rating (per cent of B1112 steel, with its source) and its ISO group. Titanium and the plastics make `min_wall` 1.5 times larger; the plastics make `max_hole_ratio` two thirds of the setting (3 becomes 2).

**Coolant (CamCraftLabs#290).** Each material also names the least coolant it wants, with its source and printed page (`coolant` in `materials.json`): flood for the stainless steels, titanium and the nickel alloys; mist for aluminium (built-up edge, heat in drilling and deep cuts), brass and the steels; an air blast for the plastics (they soften and gum when the heat stays at the cut). The sources are *Machinery's Handbook* 28th ed. (pp. 598, 600 on plastics; pp. 1115-1117 on cutting fluids by material, with the table *Cutting Fluids Recommended for Machining Operations*) and Sandvik Coromant, *Modern Metal Cutting* (1994; pp. II-33 to II-36 on heat-resistant alloys, titanium and aluminium, pp. X-140 to X-142 on cutting fluid in milling). When the machine's coolant is less than the material's need, MACH-COOLANT names what suffers first, the deep holes and pockets where the chips must be carried out, and lists them: the holes deeper than 3 x D and the pockets deeper than 2 x the tool diameter (`2 x tool_min_radius`), the limits of CamCraftLabs#290; their faces are marked. It is costly, or a note where the source says that less coolant mainly costs tool life: brass (copper alloys are often cut dry, *Machinery's Handbook* 28th ed. p. 1126) and the steels (coated carbide mills them dry, *Modern Metal Cutting* p. X-140). Cast iron and wood, which the issue names as dry or air, come with the material list of CamCraftLabs#289 and get their need there.

## Rules

| Rule id | Check | Severity |
|---|---|---|
| MACH-SHARP-CORNER | concave edge of two planes along a tool axis, closed void, zero radius | will fail |
| MACH-SMALL-RADIUS | inside arc radius below `tool_min_radius` | costly |
| MACH-UNDERCUT | face (part) that no allowed direction reaches | will fail (98% or more unreachable), else costly |
| MACH-SETUPS | smallest number of directions that reach every face | note (2), costly (3 or more) |
| MACH-DEEP-NARROW | pocket or slot: depth to width over `max_depth_ratio` | costly |
| MACH-DEEP-RADIUS | inside radius: depth to diameter over `max_depth_ratio` | costly |
| MACH-THIN-WALL | thickness under `min_wall`, or height to thickness over `max_wall_ratio` | costly |
| MACH-SMALL-FEATURE | pocket, slot or engraved line narrower than the smallest tool (`2 x tool_min_radius`) | costly |
| MACH-THIN-CYL-WALL | wall of a tube or boss (bore to the round outside around it) under `min_wall`, or free height to wall over `max_wall_ratio` | costly |
| MACH-HOLE-DEEP | depth to diameter over `max_hole_ratio` | costly |
| MACH-HOLE-SIZE | diameter is not a common drill size | note |
| MACH-HOLE-FLAT-BOTTOM | blind hole with a flat bottom; fixes: a cone bottom, an end-mill pass, a flat-bottom drill, and a through hole when it fits (below) | note |
| MACH-HOLE-SLANTED | hole starts on a face that is not square to its axis | costly |
| MACH-STOCK, MACH-TRAVEL | part larger than stock or machine travel | will fail |
| MACH-NEAR-TRAVEL | part fits the travel but uses more than 70 % of X or Y, or Z with the workholding and the tool and holder (`share = (part height + workholding_height + tool_length) / Z travel`); the finding names the axis and the share, and on Z the room left above the part for the tool | costly, graded: points grow from 0 at 70 % to 8 at 100 % per axis, at most 16 |
| MACH-ODD-ANGLE | plane face or hole axis tilted from every axis (more than 0.5 degree); a single tilt of 30, 45 or 60 degrees on a plane is left out (a standard angle cutter cuts it) | note (single tilt), costly (compound angle) |
| MACH-THIN-PART | smallest size of the part under `min_grip`: too thin to hold in a vise | costly |
| MACH-CLAMP | no two opposite plane faces facing apart that share a `min_grip` square: no flat pair for vise jaws | costly |
| MACH-HOLD | a setup of the plan with no way to hold the part: no vise pair that the setup does not cut (and that the part does not overhang) and no flat face under the whole part (see [The setup plan](#tool-directions)); fixes: a plinth or tab cut off last, soft jaws, a fixture plate on the part's own holes, tape, glue or wax, a 4th axis or 3+2 (CamCraftLabs#336) | costly; will fail when no setup of the plan can be held |
| MACH-MATERIAL | work material rated under 100 per cent of B1112; carries no points itself, the score factor does | note (50 or more), costly (under 50) |
| MACH-EDGE-ROUND | convex round (cylinder, torus or sphere) or chamfer on an outside edge, with its radius or angle, length and side; a round whose axis is along a tool direction is a plain profile and is left out (CamCraftLabs#291) | note (stock corner-rounding radius, 1/32 to 3/4 in; chamfer for a 60, 82, 90, 100 or 120 degree tool), costly (any other radius, with the ball-end passes for a 0.01 mm scallop; any other chamfer angle) |
| MACH-THREAD | a named thread: tap less often stocked, no standard tap, left-hand, under 2 mm, deeper than 2 (note) or 3 (costly) diameters, too little room below a blind thread, a tough material | note or costly; each finding names the tool that fits, or says no standard tap does |
| MACH-COOLANT | the material wants more coolant than the machine has (`coolant`); lists the holes deeper than 3 x D and the pockets deeper than 2 x the tool diameter | costly, or note where the material's source says less coolant mainly costs tool life |
| MACH-FINISH | required finish (`finish_ra`) finer than the standard Ra 3.2 µm: finishing pass and wipers (to 1.6), slower feeds and more passes (to 0.8), a second process for each kind of face, chosen for the material (finer than 0.8) | note (to 1.6), costly (finer) |

Texts, fixes with their trade-offs and sources are in `data/machinability/rules.json`. The sources are named by book, edition and topic, with the printed page of each book (CamCraftLabs#164).

No rule gives the severity `unsafe` today: the severities in use are `will fail`, `costly` and `note`. The page's legend and the pictures' colours still list `unsafe` (the shared `Severity` of the findings crate keeps the kind, reddish purple in the pictures); it is kept for a rule that will need it.

A fix may name the sources that support it (`cites`: the start of one entry of the rule's `source` each, for example `"Bralla"`), and may wait for a condition that the check finds (`when`). The source check fails on a `cites` entry that names no source or two, and on an unknown condition. The one condition so far is `through_hole` (CamCraftLabs#274): MACH-HOLE-FLAT-BOTTOM offers "make it a through hole" only when rays from the floor (on the axis and round its rim) all leave the part through one plane face that is square to the axis and on the part's bounding box (not on another feature, not slanted), and the material under the floor is thinner than `max_through_floor_ratio` diameters. The finding then says the floor thickness and the exit face. The fix "use a flat-bottom drill" is always offered.

### Checking the sources (CamCraftLabs#97 item 5, CamCraftLabs#164, CamCraftLabs#190)

Twenty-three rules cite a book, and all twenty-three are checked (the table below; the web pages next to the books came with the web research pass of CamCraftLabs#33, and their Pages entry is the section heading and the date read, since a web page has no printed page); MACH-STOCK and MACH-TRAVEL are our own rules and cite none. A new rule, or a new book on a rule, is checked the same way. The pages must be read from the book itself, not from memory or a search:

1. Name the book with its edition, publisher and year in `source`, and the topic. Books are separated by `; `.
2. Find the topic in that book and write its page in `pages`, in the order of the books in `source`. Write the page as the book prints it, for example `"312"` or `"5.47"`.
3. Set `source_checked` to `true`, and add the rule's row to the table below.
4. Run `cargo test -p machinability`. It fails if a rule that cites a book is not checked (`every_rule_that_cites_a_book_is_checked`), if a checked rule has no page for one of its books or a page is empty (`the_shipped_table_passes_the_source_check`), or if a row below does not show the pages of `rules.json` (`the_docs_checklist_shows_the_pages_of_the_table`).

A finding shows the book with its page (`Book, ..., p. 312`, or `pp. 868-875` for a range or a list); a rule that is not checked would show "(page not yet checked)". The `page` number of a finding is set when the rule cites one book and its page is a plain number.

| Rule id | Books in `source` | Pages | Checked |
|---|---|---|---|
| MACH-SHARP-CORNER | Chitale and Gupta; Bralla 2nd ed.; Sandvik Coromant (web); Xometry (web) | 179-180; 4.65, 4.67; sections Roughing and Finishing, read 2026-12-10; Tip #6 Add a Radius When Designing Internal Vertical Edges, read 2026-12-10 | yes |
| MACH-SMALL-RADIUS | Chitale and Gupta; Bralla 2nd ed.; Harvey Tool (web); Hubs (Protolabs Network) (web) | 179, 181; 4.65, 4.68-4.69; list of cutter diameters, read 2026-12-10; section Internal corner radius, read 2026-12-10 | yes |
| MACH-UNDERCUT | Chitale and Gupta; Boothroyd and Knight 2nd ed.; Harvey Performance (web); Hubs (Protolabs Network) (web) | 176, 178; 417, 419; section Undercutting, read 2026-12-10; section Undercuts, read 2026-12-10 | yes |
| MACH-SETUPS | Chitale and Gupta; Bralla 2nd ed.; Hubs (Protolabs Network) (web); CNCCookbook (web); Protolabs (web) | 180-181; 4.5, 4.7; section on the number of setups and multi-axis machining, read 2026-12-10; section Setups, read 2026-12-10; feature locations on one side against the general tolerance, read 2026-12-10 | yes |
| MACH-DEEP-NARROW | Davim (ed.), ch. 8; Bralla 2nd ed.; Sandvik Coromant (web); Hubs (Protolabs Network) (web) | 234; 4.6-4.7, 4.69-4.70; overhang over 4 times the tool diameter, read 2026-12-10; section Cavities, read 2026-12-10 | yes |
| MACH-DEEP-RADIUS | Davim (ed.), ch. 8; Bralla 2nd ed.; Mitsubishi Materials (web); Sandvik Coromant (web); Harvey Tool (web) | 234; 4.6-4.7, 4.68-4.69; deflection and overhang, read 2026-12-10; overhang over 4 times the tool diameter, read 2026-12-10; reach and reduced neck, read 2026-12-10 | yes |
| MACH-THIN-WALL | Chitale and Gupta; Bralla 2nd ed.; Sandvik Coromant (web); Zawada-Michalowska et al. (web); Xometry (web) | 176; 4.6-4.7; section Shoulder milling of thin deflecting walls, read 2026-12-10; section 1 Introduction, read 2026-12-10; sections Minimum Wall Thickness and H:T Ratio, read 2026-12-10 | yes |
| MACH-SMALL-FEATURE | Chitale and Gupta; Machinery's Handbook 29th ed.; Bralla 2nd ed.; Harvey Tool (web); Protolabs (web) | 179, 181; 816, 1122-1123; 4.65, 4.68-4.69, 8.108; list of cutter diameters, read 2026-12-10; section on engraved and embossed text, read 2026-12-10 | yes |
| MACH-THIN-CYL-WALL | Chitale and Gupta; Altintas 2nd ed.; Bralla 2nd ed.; Sandvik Coromant (web) | 176; 130; 4.6-4.7; section Shoulder milling of thin deflecting walls, read 2026-12-10 | yes |
| MACH-HOLE-DEEP | Machinery's Handbook 29th ed.; Bralla 2nd ed.; Sandvik Coromant (web); Cutting Tool Engineering (web) | 1064; 4.47, 4.50, 4.56; drilling deeper than 3 times the diameter, read 2026-12-10; what counts as a deep hole, read 2026-12-10 | yes |
| MACH-HOLE-SIZE | Machinery's Handbook 29th ed.; Bralla 2nd ed.; AmesWeb (web) | 868-875; 4.49, 4.53; size series of ANSI B94.11M, read 2026-12-10 | yes |
| MACH-HOLE-FLAT-BOTTOM | Machinery's Handbook 29th ed.; Machinery's Handbook 31st ed. online (web); Harvey Performance (web); Bralla 2nd ed.; Fitzpatrick 3rd ed. | 867; point angles (printed p. 1063), read 2026-12-10; article 10 Reasons to Use Flat Bottom Tools, read 2026-12-10; 4.49-4.50; 279 | yes |
| MACH-HOLE-SLANTED | Machinery's Handbook 29th ed.; Bralla 2nd ed.; Sandvik Coromant (web) | 1125; 4.49; entry angles for solid carbide, exchangeable-tip and indexable drills, read 2026-12-10 | yes |
| MACH-ODD-ANGLE | Boothroyd and Knight 2nd ed.; Machinery's Handbook 29th ed.; Modus Advanced (web); CNCCookbook (web) | 426; 679, 814; section How Feature Alignment Determines CNC Manufacturing Approach, read 2026-12-10; sine bar, sine plate and sine vise, read 2026-12-10 | yes |
| MACH-CLAMP | Boothroyd and Knight 2nd ed.; Fitzpatrick 3rd ed.; Purdue University Bechtel Innovation Design Center (web); Haas Tooling (web) | 426; 659-661; sections Surface Types for Clamping and Soft Jaws, read 2026-12-10; items 3 and 5, read 2026-12-10 | yes |
| MACH-HOLD | Fitzpatrick 3rd ed. | 659-662 | yes |
| MACH-THIN-PART | Fitzpatrick 3rd ed.; MIT LEAP Group (web); LANG Technik (web); Tormach (web); DATRON (web) | 662; section Parallels and Vises, read 2026-12-10; clamping depth of Makro-Grip, read 2026-12-10; thin tags on tape, read 2026-12-10; vacuum table for thin parts, read 2026-12-10 | yes |
| MACH-MATERIAL | Bralla 2nd ed.; Rolled Alloys (web); Engineering ToolBox (web); Sandvik Coromant (web); Ensinger (Curbell Plastics) (web); RapidDirect (web); Hubs (Protolabs Network) (web) | 1.47-1.48; table Speed as a % of B1112, read 2026-12-10; machinability table, read 2026-12-10; ISO workpiece groups, read 2026-12-10; pp. 5, 9-10 and 22-23 of the PDF, read 2026-12-10; minimum wall thickness by material, read 2026-12-10; section Thin walls, read 2026-12-10 | yes |
| MACH-NEAR-TRAVEL | Fitzpatrick 3rd ed.; Smith Vol. II | 658, 661; 125 | yes |
| MACH-FINISH | Machinery's Handbook 29th ed.; Bralla 2nd ed.; Fitzpatrick 3rd ed.; Sandvik Coromant, Modern Metal Cutting (1994) | 737, 739, 743, 746; 1.18, 1.28, 4.174, 4.177, 4.182, 4.187, 4.189-4.190, 4.193-4.195, 4.199-4.200, 4.203, 4.205; 206, 208, 210; X-51, X-54, X-58, X-59 | yes |
| MACH-EDGE-ROUND | Machinery's Handbook 29th ed.; Shars 2022 Tool Catalog; Little Machine Shop Catalog 33; Smith Vol. III; Xometry Design Guide: CNC Machining | 812; 44, 100; 18, 20; 313; 11 | yes |
| MACH-THREAD | Machinery's Handbook 29th ed.; OSG (web); University of Pennsylvania MEAM (web); Cutting Tool Engineering (web); Nord-Lock (web); Hubs (Protolabs Network) (web) | 1072, 1816, 1919, 2015, 2031; deep hole tapping and percent of thread, read 2026-12-10; tap types and chamfer lengths, read 2026-12-10; tapping above 38 HRC and blind holes in hard material, read 2026-12-10; engagement in steel and aluminium, read 2026-12-10; section on threads, read 2026-12-10 | yes |
| MACH-COOLANT | Machinery's Handbook 28th ed.; Sandvik Coromant, Modern Metal Cutting (1994) | 598, 600, 1115-1117; II-33, II-34, II-35, II-36, X-140, X-141, X-142 | yes |

CamCraftLabs#164 replaced Bralla (*Design for Manufacturability Handbook*) and Boothroyd and Knight (*Fundamentals of Machining and Machine Tools*), which were not in the library then, with books that state the same guideline (`docs/decisions/164-rule-pages.md`). CamCraftLabs#190 adds the two books back, read from the library copies, next to those substitutes: Bralla 2nd ed. (McGraw-Hill, 1999; pages are printed as chapter.page, for example `4.50`) and Boothroyd and Knight 2nd ed. (Marcel Dekker, 1989). The numbers each book gives, and the one threshold that changed (`max_hole_ratio` from 5 to 3), are in `docs/decisions/190-library-pages.md`.

## Score

100 minus the weight of each rule that fires (will fail 25, costly 8, note 2); a further problem of one rule (another value) adds a quarter of its weight, a further place of one problem (a repeated finding, see above) adds 5 per cent of its weight up to a quarter for that problem, and one rule costs at most twice its weight. So 72 equal sharp corners cost 31.25 points, and two different ones 31.25 too. MACH-NEAR-TRAVEL is graded: each of its findings costs `8 x (share - 0.7) / 0.3` (0 at 70 % of the axis, 8 at 100 % and more) instead, and the rule's total is capped at 16 like the others ([decisions/278-near-travel.md](decisions/278-near-travel.md)). A `will fail` finding caps the score at 39 and the verdict is "impossible on 3-axis as designed". Above 89 is "easy", above 69 "moderate", else "hard". The weights are in `rules.json`.

The material then multiplies the score by a factor: 1 for a rating of 100 per cent of B1112 or more, falling in a straight line to `material_floor` (0.6, in the weights of `rules.json`) at a rating of 0. Titanium 6Al-4V (21) gives 0.684, stainless 304 (50) gives 0.8; aluminium, brass and 12L14 give 1, and so do the plastics, which have no rating on that scale. The points lost show as a MACH-MATERIAL deduction. The factor is our own weighting, not a number from a source.

## Test parts

`tools/step-reader/make_parts.py` writes the parts; `data/machinability/expected.json` has the expected findings of each, with the six sides allowed (`--directions 6`), so that the side features are checked too (the default, top only, would report them as undercuts; `crates/machinability/tests/directions.rs` checks the other choices on `three_setups`):

| Part | Expected |
|---|---|
| clean | no findings, score 100 |
| sharp_corner | 4 x MACH-SHARP-CORNER (square pocket) |
| undercut | 10 x MACH-UNDERCUT (a closed T-slot; the face with normal -Z is among them) |
| deep_slot | MACH-DEEP-NARROW, 2 x MACH-DEEP-RADIUS (3 mm wide, 20 mm deep) |
| thin_wall | MACH-THIN-WALL (1 mm rib, 15 mm high) |
| deep_hole | MACH-HOLE-DEEP, MACH-HOLE-FLAT-BOTTOM (D4, 24 mm; the 6 mm floor comes out on the bottom face, so the flat-bottom finding has all four fixes, the through hole among them) |
| odd_hole | MACH-HOLE-SIZE, MACH-HOLE-SLANTED (D6.3 on a 20 degree ramp) |
| three_setups | MACH-SETUPS: 3 setups (top, right, front); top only: 1 setup and the side pockets unreachable; 4-axis (A): 2 setups (top, front) and the right pocket unreachable |
| small_features | 3 x MACH-SMALL-FEATURE (engraving 0.6 mm wide, 0.4 mm deep: two lines across the top, one closed slot) |
| thin_tube | MACH-THIN-CYL-WALL (tube R8 with a 0.5 mm wall, 20 mm high, on a plate; the bore goes through) |
| thin_plate | MACH-THIN-PART, MACH-THIN-WALL (plate 80 x 50 x 2) |
| no_clamp | MACH-CLAMP (block 60 x 40 x 30 leaning on a 30 degree ramp and turned, so no two faces are opposite) |
| compound_angle | 2 x MACH-ODD-ANGLE (block 60 x 40 x 25 with a corner cut at a compound angle, normal (1, 1, 1.5), and a 17.5 degree bevel) |
| slot_plate | 72 x MACH-SHARP-CORNER in one group, MACH-THIN-WALL (plate 120 x 80 x 4 with 18 slots 4 x 12 through it, square corners; the plate is 4 mm thick and 80 mm high on its side) |
| machinability_demo | the demo part of CamCraftLabs#267, one of every kind of finding: 11 x MACH-SHARP-CORNER, 8 x MACH-UNDERCUT, MACH-DEEP-NARROW, MACH-THIN-WALL, MACH-THIN-CYL-WALL, 2 x MACH-SMALL-FEATURE, MACH-HOLE-DEEP, 3 x MACH-HOLE-FLAT-BOTTOM, MACH-HOLE-SIZE; score 0, "impossible on 3-axis as designed" |
| edge_round | 3 x MACH-EDGE-ROUND (stepped block 60 x 40 x 20 with an R3.175 (1/8 in) round on a top edge: note; a 45 degree chamfer 3 mm on the step's riser: note; an R7 round on the step's edge: costly, 28 passes of an R3 ball) |

`expected.json` gives the place count of each group of a part where it matters (`groups`: rule id to the counts of its groups, in order).

`slot_plate` (CamCraftLabs#264, the many-findings part of CamCraftLabs#263) is made only in SolidCraft (`tools/solidcraft-parts/slot_plate.json`); `data/machinability/parts/slot_plate.*` are copies of its stored SolidCraft output.

`machinability_demo` (CamCraftLabs#267) is the demo part: one 120 x 80 x 40 mm block with every kind of finding and some normal features — four D12 through holes and an R4-cornered pocket that are fine, a sharp-cornered pocket, a closed T-slot, a slot 3 mm wide and 16 mm deep, a D3 blind hole 15 mm deep, a D5.13 hole, a pocket 0.6 mm from the outside wall, a slot 1.2 mm wide and 2 mm deep, and a tube boss with a 0.5 mm wall. Its command script is `tools/solidcraft-parts/machinability_demo.json` (the timeline of the issue, written as `solid.*` commands), made with `sh tools/solidcraft-parts/make.sh machinability_demo`; `data/machinability/parts/machinability_demo.*` are copies of its stored SolidCraft output, as for `slot_plate`. It is the page's second example button ("Load the demo part (every kind of finding)", which loads its STEP: the page reads STEP only, CamCraftLabs#330) and one of the example report pages. The page and the CLI give it the same findings at the same settings (the tool radius decides the counts: at the default 3 mm, 11 sharp corners and 8 undercuts; at 1 mm, 19 and 7 — the reachability of the narrow features changes with the tool); `crates/machinability-sc/tests/designs.rs` checks that on every design.

`tools/solidcraft-parts/make_fixed.sh` runs `machinability fix` on the `sharp_corner` and `slot_plate` designs and stores the changed parts as `data/machinability/fixed/<name>.{step,brep.json}`, which `crates/machinability/tests/fix.rs` and `crates/machinability-web/tests/fix.rs` check in every CI.

`odd_hole` also gives a MACH-ODD-ANGLE note now (its 20 degree ramp). The material and threads are settings, not geometry, so their checks are tested with settings on the `clean` part (`crates/machinability/tests/material_threads.rs`). The coolant is a setting too: MACH-COOLANT is tested on `deep_hole`, `deep_slot` and `clean` (`crates/machinability/tests/coolant.rs`).

`small_features` and `thin_tube` are written by `tools/step-reader/make_parts_plain.py` (Python standard library only: STEP and the reader JSON from one face list). Run `python3 -I tools/step-reader/make_parts_plain.py data/machinability/parts` to write them again. They stand in for SolidCraft headless, which was not on the machine. `thin_plate`, `no_clamp` and `compound_angle` are written by `tools/step-reader/make_parts_plain2.py` the same way (`python3 -I tools/step-reader/make_parts_plain2.py data/machinability/parts`); it builds a convex solid from planes, which `make_parts_plain.py` (now able to write tilted planes) turns into faces. `edge_round` (CamCraftLabs#291) is written by `tools/step-reader/make_parts_plain3.py` (`python3 -I tools/step-reader/make_parts_plain3.py data/machinability/parts`): a profile of lines and quarter arcs extruded along Y, so its rounds are partial cylinders. `crates/machinability/tests/edge_round.rs` turns it over (the rounds on the bottom: they need the part turned and count in the setups), tilts it 10 degrees (the chamfer then needs no stock tool), tilts it 4 degrees (the chamfer takes an 82 degree tool from a side that is not a setup of the rest of the part: one setup more), scales it three times (an R21 round, larger than any stock cutter) and stands it up (the rounds become a plain profile).

The first eight parts are made again in SolidCraft: `tools/solidcraft-parts/*.json` are command scripts for `solidcraft-cli run` (the same part as `make_parts.py`, with the same note), and `tools/solidcraft-parts/make.sh` stores their STEP and reader output as `data/machinability/solidcraft/<name>.{step,brep.json}` (SolidCraft on PATH or `SOLIDCRAFT=<command>`; the reader as above). The same parts are saved as designs too (`make.sh` writes `tools/solidcraft-parts/designs/<name>.sc` with `run <script>.json --save`; the design zip stores SolidCraft's model cache, whose measured times and build ids change from run to run, so the STEP is the gate). `cargo test -p machinability` checks that stored output against the same `expected.json` findings in every CI; the scripts and the designs were checked to write byte-identical STEP under SolidCraft 0.57.0.

`small_features` and `thin_tube` have command scripts too (`tools/solidcraft-parts/{small_features,thin_tube}.json`, the same parts as `make_parts_plain.py`), and their stored SolidCraft output is made: `sh tools/solidcraft-parts/make.sh small_features thin_tube` wrote `data/machinability/solidcraft/{small_features,thin_tube}.{step,brep.json}` and the two designs (with no names, `make.sh` makes every part), under SolidCraft 0.58.0, and the two names have left `AWAITING_OUTPUT` in `crates/machinability/tests/solidcraft.rs`. `thin_plate`, `no_clamp` and `compound_angle` (CamCraftLabs#33 web research pass) and `edge_round` (CamCraftLabs#291; its script uses `solid.fillet`) have command scripts but no stored SolidCraft output yet, so they are on that list; the tilted sketch plane of `compound_angle.json` is not yet checked against SolidCraft. `every_test_part_has_its_solidcraft_files` fails when a part in `expected.json` has no command script, or no stored STEP, reader output or design while it is not on that list, or has them while it still is.

A feature that is narrower than the smallest tool has walls that the tool cannot get beside, so it is reported once as MACH-SMALL-FEATURE and not also as MACH-UNDERCUT. The smallest tool is the setting `tool_min_radius`; to engrave with a smaller tool, lower it (`--tool-min-radius 0.2`).

Tests: `cargo test -p machinability` (parts from the stored reader output, the SolidCraft parts from their stored output, settings, MCP; `tests/solidcraft_stub.rs` pins the SolidCraft argument contract, the bytes, the temp-file cleanup and the failure error in every CI, with stand-in commands and no SolidCraft or Docker). `MACHINABILITY_DOCKER_TESTS=1 cargo test -p machinability --test step_reader` runs the STEP files through the container. `MACHINABILITY_SOLIDCRAFT_TESTS=1 cargo test -p machinability --test solidcraft` runs the command scripts (a part still on `AWAITING_OUTPUT` is checked only against its expected findings) and the stored designs through `reader::load` (plus one part under the `.solidcraft` extension) through SolidCraft headless and a fresh read (it skips with a message when the variable is not `1`: SolidCraft is a desktop program CI does not have).

## Limits

Reachability is by point probes on a mesh, not by a swept tool, so it is a screen, not a proof: it does not model tool length, holder collision or tool diameter beyond the smallest-radius clearance beside walls. Small features are found on pocket and slot floors that a tool direction reaches (a groove or text stroke that has a wall on both sides); a narrow rib or pin is judged by MACH-THIN-WALL, and a narrow round feature by the hole and radius rules. Thin round walls are found around a full round bore (a tube, or a boss with a hole) when the outside is a coaxial cylinder; a thin wall of a part that is not round is MACH-THIN-WALL. The SVG picture is drawn far to near without exact hidden-surface removal (the web page has a depth-tested 3D view). The web page reads cone, sphere, torus and freeform faces with a numeric mesh that no test part pins yet, and does not assemble parts that a STEP assembly places by a transform.

Edge rounds and chamfers (MACH-EDGE-ROUND): the STEP reader gives the radius of a cylinder but not of a torus or sphere, so the radius of a rounded corner is read from the curvature of its mesh (within about 2 %, and matched to a stock size within 2 %), and its swept angle is taken as 90 degrees. The sign of the curvature is that of most of the mesh edges near the largest size, so one odd edge does not turn a convex round concave. A sphere face is a corner round (no length of its own) when it is at most a quarter of its sphere; a larger piece (a dome) is not an edge round. Touching round faces of one radius are one finding: a mesh-read corner sphere joins an exact cylinder within 2 %, and a face between two chains joins them, whatever order the faces come in. Each pair of touching neighbours is compared, so a chain can hold radii that differ by more than that end to end. The finding takes its radius from an exact round of the chain when it has one (the lowest face id), so a mesh-read sphere never sets the stock size of an exact cylinder. The stock sizes are the inch corner-rounding cutters (1/32 to 3/4 in) and the 60, 82, 90, 100 and 120 degree chamfer tools of the cited pages; no catalogue read lists a metric corner-rounding radius, so a metric round such as R3 mm is costly. The 45 degree double-angle cutters of Machinery's Handbook p. 814 are arbor cutters for a horizontal mill, not shank tools, so they are not a stock chamfer angle here. A round or chamfer reached only from a side that the rest of the part does not need is reported as one setup more. The passes are for a ball of `tool_min_radius` across the arc (our own geometry, `edgegeo::passes`, which matches the flat scallop formula on a large radius); when that radius is not larger than the 0.01 mm scallop, the finding says that no pass count is given. A chamfer is a narrow plane between two plane faces, or a cone round a tool direction; a chamfer on a curved edge between a plane and a cylinder is not found. A chamfer face that MACH-EDGE-ROUND reports is not reported again by MACH-ODD-ANGLE.
