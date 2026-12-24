# Make Parametric (SolidCraft plugin)

Make Parametric finds the plain numbers in a design's feature inputs and sketch dimensions. It
groups equal numbers of one kind, proposes a name for each group, and on Apply turns the ticked
groups into user parameters that the inputs follow. It all happens in one undo step. See
CamCraftLabs#742; the decisions are in `docs/decisions/742-make-parametric*.md`.

## Tidy history

A script or another plugin leaves a long row of steps named `Box7`, `Extrude12`, `Fillet3`. Two
panel buttons tidy it (CamCraftLabs#989; the decisions are in `docs/decisions/989-tidy-history.md`):

1. **Tidy history** shows the plan in the panel and changes nothing:
   - **Names.** Each step with a default name gets one from the body it makes or changes, and
     what it does: `Table, box 1`, `Table, cut 3`, `Leg, fillet 1`. Names you gave stay.
   - **Folders.** Each run of steps of one body that follow each other becomes a folder named
     after the body (`Table`, `Leg`, `Table (2)`). Nothing is reordered, folders you made stay,
     and a design with one body gets no folder.
   - **Warnings.** Each step with a warning, in plain words. For "the joined piece doesn't touch
     ...", which leaves pieces that do not touch in one body, it says what to do: make the
     piece a body of its own, or move it until it touches. The plugin never changes it.
2. **Apply tidy** makes the names and folders of the last preview, in one undo step. It checks
   that every body has the same volume and box afterwards, and takes everything back if not. If
   the history changed after the preview, it asks for a new one.

Steps after the timeline marker and linked or imported parts are left alone. One run reads the
details of at most 230 steps (sketches are not counted) and makes at most 230 changes (SolidCraft allows a plugin 256 calls per run); a
larger design is refused with its count. Agents can call the entries `tidy` and `tidy-apply`
directly; the reply of `tidy` lists every rename, folder and warning.

CI runs both buttons in SolidCraft on three designs (`designs/tidy.json`, `plate.json`,
`rows.json`; `sequence-tests/tidy-*.json`): the part measures the same after Apply and after Undo,
and one Undo puts the old names back and takes the folders away.

## Which SolidCraft features it covers

CI builds a small design for each feature kind from commands (`coverage/*.json`; no design
files) and runs it through SolidCraft headless 0.67.0 (`ci/coverage_check.py`). For each kind:

- **scanned**: `scan` finds every nonzero plain-number input of the feature, with its quantity.
  A length is in mm, an angle in deg, and a count or factor has no unit. The runner also reads
  `parameters.list` in the same run: an input that SolidCraft lists but the scan misses fails the
  case.
- **applied**: `apply` makes the case's parameters, and the part measures the same as before. A
  case applies only the inputs that its notes name as changed; its other inputs are only scanned.
- **follows**: each parameter is set to a new value and the design rebuilds. The part must then
  measure like the same design drawn with the new number: same body count, same volume (within
  1e-6, relative), same bounding box, and, where the case asks for it, the same cylinder radii
  (`model.faces`). A case also fails if the change leaves the part as it was.

A kind with no numeric input in SolidCraft 0.67 is **skipped**: the scan runs without error,
offers nothing for it, and lists it under `skipped` with the reason. The scan reply's `skipped`
list also shows what it leaves out for other reasons: an input that is already an expression, a
driven dimension, a zero, a text, an error, and a sketch with no driving dimension yet (add one
and scan again).

| case | kind | fields (unit) | scanned | applied | follows | notes |
|---|---|---|---|---|---|---|
| 01-box | `solid.box` | Length (mm), Width (mm), Height (mm) | yes | yes | yes | changed: Length to 55 mm |
| 02-cylinder | `solid.cylinder` | Radius (mm), Height (mm) | yes | yes | yes | changed: Radius to 12 mm; radii checked |
| 03-sphere | `solid.sphere` | Radius (mm) | yes | yes | yes | changed: Radius to 14 mm |
| 04-cone | `solid.cone` | Radius (mm), Top radius (mm), Height (mm) | yes | yes | yes | changed: Top radius to 8 mm |
| 05-torus | `solid.torus` | Major radius (mm), Minor radius (mm) | yes | yes | yes | changed: Minor radius to 5 mm |
| 06-wedge | `solid.wedge` | Length, Width, Height, Top x min, Top x max, Top z min, Top z max (all mm) | yes | yes | yes | changed: Top x max to 30 mm |
| 07-extrude | `solid.extrude` | Distance (mm) | yes | yes | yes | changed: Distance to 16 mm |
| 08-extrude-cut | `solid.extrude` (cut) | Distance (mm) | yes | yes | yes | changed: Distance to 6 mm |
| 09-extrude-taper | `solid.extrude` (taper) | Distance (mm), Taper angle (deg) | yes | yes | yes | changed: Taper angle to 8 deg |
| 10-revolve | `solid.revolve` | Angle (deg) | yes | yes | yes | changed: Angle to 180 deg |
| 11-sweep | `solid.sweep` | Scale (no unit) | yes | yes | yes | changed: Scale to 1.5; Twist (deg) is an input too when given |
| 12-loft | `solid.loft` | none | skipped | - | - | not parametrizable in 0.67: no numeric input (its sections are sketches) |
| 13-hole-simple | `solid.hole` (simple) | Diameter (mm), Depth (mm) | yes | yes | yes | changed: Diameter to 8 mm; radii checked |
| 14-hole-drilled | `solid.hole` (drilled) | Diameter (mm), Depth (mm), Tip angle (deg) | yes | yes | yes | changed: Tip angle to 90 deg |
| 15-hole-counterbore | `solid.hole` (counterbore) | Diameter (mm), Counterbore diameter (mm), Counterbore depth (mm) | yes | yes | yes | changed: Counterbore diameter to 9 mm; radii checked |
| 16-hole-countersink | `solid.hole` (countersink) | Diameter (mm), Depth (mm), Countersink diameter (mm), Countersink angle (deg) | yes | yes | yes | changed: Countersink diameter to 10 mm |
| 17-hole-tapped | `solid.hole` (tapped, `thread: M6`) | Diameter (mm), Depth (mm) | yes | yes | yes | changed: Depth to 6 mm; the thread size is a designation, not a number |
| 18-fillet | `solid.fillet` | Radius (mm) | yes | yes | yes | changed: Radius to 5 mm; radii checked |
| 19-chamfer | `solid.chamfer` | Distance (mm) | yes | yes | yes | changed: Distance to 3 mm |
| 20-chamfer-angle | `solid.chamfer` (distance and angle) | Distance (mm), Angle (deg) | yes | yes | yes | changed: Angle to 40 deg |
| 21-shell | `solid.shell` | Thickness (mm) | yes | yes | yes | changed: Thickness to 3 mm |
| 22-draft | `solid.draft` | Angle (deg) | yes | yes | yes | changed: Angle to 8 deg |
| 23-offset-face | `solid.offset_face` | Distance (mm) | yes | yes | yes | changed: Distance to 8 mm |
| 24-pattern-rectangular | `solid.pattern.rectangular` | Quantity (no unit), Spacing (mm) | yes | yes | yes | changed: Quantity to 5, Spacing to 12 mm; radii checked |
| 25-pattern-circular | `solid.pattern.circular` | Quantity (no unit), Total angle (deg) | yes | yes | yes | changed: Quantity to 8 |
| 26-mirror | `solid.mirror` | none | skipped | - | - | not parametrizable in 0.67: no numeric input (its plane and features are references) |
| 27-thicken | `surface.thicken` | Thickness (mm) | yes | yes | yes | changed: Thickness to 3 mm |
| 28-sheet-flange | `sheet.flange` (edge flange) | Height (mm), Angle (deg), Bend radius (mm) | yes | yes | yes | changed: Height to 50 mm |
| 29-sketch-linear | `sketch.dimension` (horizontal, vertical) | LinearDimension (mm) x 2 | yes | yes | yes | changed: the 40 mm one to 55 mm |
| 30-sketch-diameter | `sketch.dimension` (diameter) | DiameterDimension (mm) | yes | yes | yes | changed: to 30 mm; radii checked |
| 31-sketch-radius | `sketch.dimension` (radius) | RadialDimension (mm) | yes | yes | yes | changed: to 12 mm; radii checked |
| 32-sketch-angle | `sketch.dimension` (angle) | AngularDimension (deg) | yes | yes | yes | changed: to 45 deg |
| 33-sketch-no-dimension | sketch without dimensions | none yet | skipped | - | - | `no_dimension`: add a dimension and scan again (cases 29 to 32) |
| bracket | example: bracket | 10 inputs of 6 features | yes | yes | yes | five parameters changed together; see examples/README.md |
| knob | example: knob | 4 inputs of 3 features | yes | yes | yes | three parameters changed together; see examples/README.md |

**30 kinds pass and 2 are skipped** (loft and mirror). Case 33 is not a kind: it checks the
reason the scan gives for a sketch with no dimension. Every case and both examples run in CI on each pull
request that touches the crate (`.github/workflows/make-parametric-plugin.yml`, step "Coverage
sweep"). The step prints, for each case, the inputs it scanned and the volume and box before
the change, after it, and of the reference. A test (`tests/coverage.rs`) fails when a case file
has no row here.

**Not covered: numbers that are not model parameters in SolidCraft 0.67.** A primitive's
placement (a box's `corner`, a cylinder's `base`), a hole's `position`, and the points that pick
edges and faces are coordinates, not inputs. `parameters.list` has no row for them, so a scan
cannot see them and a change of a parameter does not move them. A kind that is in SolidCraft
0.67 but not in the table (for example ribs, bosses, frames, cell grids, the surface commands
other than thicken, and the other sheet-metal commands) is read the same way, through
`parameters.list`, but has no case yet.

## Languages

The texts are in `locales/<language>.json`: English and 23 translations (Arabic, Bulgarian, Czech,
Danish, Dutch, Finnish, French, German, Hindi, Hungarian, Italian, Japanese, Korean, Norwegian
Bokmål, Polish, Portuguese, Romanian, Russian, Simplified Chinese, Spanish, Swedish, Turkish and
Ukrainian).
The translations are our own, with the shop terms of `data/glossary`. No native speaker has reviewed
them; corrections are welcome. The plugin speaks English until SolidCraft's plugin API tells it the
interface language (`LANGUAGE` in `src/text.rs`). Parameter names stay the same in every language,
because they are part of expressions.

A new English text needs its translation in each file; `tests/translations.rs` fails until it has
one. A new language is a new file and its line in `CATALOGS`.

## STEP fixtures and the replay-and-compare check

The prismatic coverage cases (box, extrude, extrude-cut, the four non-tapped hole kinds, fillet,
chamfer, both patterns, mirror) each have their SolidCraft STEP export committed next to their
script (`coverage/<case>.step`). A case keeps its commands under `design`, so wrap them to export one:

```sh
python3 -c 'import json,sys; print(json.dumps({"commands": json.load(open(sys.argv[1]))["design"]}))' \
  coverage/01-box.json > box-script.json
solidcraft-cli run box-script.json --out box.step
```

`ci/step_replay_check.py` replays a script on a fresh design, imports the STEP and runs
`inspect.compare` on every body, replayed against imported, matched by name. Before comparing it
inventories the imported bodies and fails when the STEP does not carry exactly the bodies the
script rebuilds. It reports the volume and bounding-box difference of each part and fails when
the kernel does not call it identical within its own 0.01 mm tolerance.
Scripts must be JSON objects with a nonempty `commands` or `design` list of objects.
A malformed script fails its pair with the filename; later pairs still run, the batch exits 1,
and `GITHUB_STEP_SUMMARY`, when set, receives the failures.
`ci/step-fixtures.json` lists the committed pairs:

```sh
# the self-check: every fixture's own script against its own STEP
python3 -I crates/make-parametric-plugin/ci/step_replay_check.py \
  --pairs crates/make-parametric-plugin/ci/step-fixtures.json \
  --solidcraft solidcraft-cli --scratch target/make-parametric-plugin/step-replay
# or one pair of your own: a STEP and the script that draws it ({"commands": ...} or a case's "design")
python3 -I crates/make-parametric-plugin/ci/step_replay_check.py \
  --step my-part.step --script my-part.json \
  --solidcraft solidcraft-cli --scratch target/make-parametric-plugin/step-replay
```

This is the check a STEP-reconstruction tool (CamCraftLabs#952, for tangency-labs/solidcraft#11151)
runs against its emitted script: the script must rebuild the STEP to the same part.

### Trial edits, and trees that are wrong on purpose

A pair in a pairs file can also name trial edits. After the comparison passes, the check replays the
script again, changes one dimension and rebuilds:

```json
{"step": "plate.step", "script": "plate.json",
 "edits": [{"edit": {"command": "timeline.edit", "params": {"feature": "Corner", "set": {"radius": 5}}},
            "holds": ["envelope", {"through": [12, 12, 0], "radius": 3}],
            "gives": [{"through": [35, 19, 0], "radius": 5}]}]}
```

- `edit` is a `timeline.edit` that sets one field, or a `parameters.change` of one parameter.
- `holds` is what must stay fixed: `envelope` (the box of each body), or a cylinder, given by a point on
  its axis and its radius. A held cylinder keeps its axis, radius and area.
- `gives` is the cylinders that the edit must make, so an edit that changes nothing fails.

`"expect": "wrong_shape"` or `"wrong_on_edit"` marks a tree that is wrong on purpose. Such a pair passes
only when the check finds the fault. `ci/trial-edits.json` has one pair of each kind, all against
`replay/plate.step` (a 40 x 24 x 10 mm plate with one R3 corner and one 6 mm bore):

| script | what it is | the check |
|---|---|---|
| `plate.json` | the right tree | passes; R3 to R5 keeps the envelope and the bore, 6 to 8 mm keeps the envelope and the corner |
| `plate-bore-moved.json` | the bore 4 mm to the side: same volume, area, face count and box | the comparison fails it |
| `plate-width-drifts.json` | the same part as the STEP, but its length is 37 mm + the corner radius | the comparison passes it; the edit to R5 fails it, because the plate becomes 42 mm long |

## Running it

```sh
cargo test -p make-parametric-plugin
python3 -I -m unittest discover -s crates/make-parametric-plugin/ci -p 'test_*.py'
# with solidcraft-cli 0.67.0 and wasm-tools on PATH (release/solidcraft-make-parametric/repo/ci/install-tools.sh):
sh crates/make-parametric-plugin/package.sh target/make-parametric-plugin/make-parametric
python3 -I crates/make-parametric-plugin/ci/coverage_check.py \
  --package target/make-parametric-plugin/make-parametric \
  --cases crates/make-parametric-plugin/coverage,crates/make-parametric-plugin/examples \
  --solidcraft solidcraft-cli --scratch target/make-parametric-plugin/coverage
python3 -I crates/make-parametric-plugin/ci/step_replay_check.py \
  --pairs crates/make-parametric-plugin/ci/step-fixtures.json \
  --solidcraft solidcraft-cli --scratch target/make-parametric-plugin/step-replay
python3 -I crates/make-parametric-plugin/ci/step_replay_check.py \
  --pairs crates/make-parametric-plugin/ci/trial-edits.json \
  --solidcraft solidcraft-cli --scratch target/make-parametric-plugin/trial-edits
```
