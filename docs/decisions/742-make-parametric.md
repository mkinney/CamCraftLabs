---
issue: 742
summary: "Make Parametric 0.1 (SolidCraft plugin): sketch dimensions are in (each is a model parameter that `parameters.list` lists and `parameters.change` sets, no permission group); the scan reads `parameters.list`, `document.inspect`, `sketch.inspect` per sketch and `timeline.inspect` per extrude; equal values of one kind make one group, ticked when used more than once or a main size; names from feature type and field, `m6_clearance` / `m5_tap` from the machinability crate's cited drill tables; text in a language catalog from the start; no new outside dependency"
---

## CamCraftLabs#742 - Make Parametric 0.1: what it reads, how it groups and names

The plugin is CamCraftLabs#742; the API check that it rests on is
[the issue's comment](https://github.com/mkinney/CamCraftLabs/issues/742#issuecomment-7868544487).
This file covers the scan, the groups and the names (the first PR); the apply step has its own
file, `742-make-parametric-apply.md`.

**Decided: sketch dimensions are in 0.1.** A plugin can read a sketch's driving dimensions and
set them to expressions, with no SolidCraft change and no permission group. In SolidCraft each
driving sketch dimension is a model parameter (`d1`, `d2`, …) that the dimension reads:
- read: `parameters.list` lists it with `source: "sketch"`, its expression, unit and value
  (`crates/engine/src/cmd/parameters.rs`, `list`; `crates/doc/src/params.rs`,
  `param_rows_inner`, v0.67.0); `sketch.inspect` lists the sketch's constraints, each dimension
  with the parameter that drives it (`param`), its expression and its kind (`name`, such as
  `DiameterDimension`; `crates/engine/src/schema/inspect.rs`, `SketchConstraint`);
- write: `parameters.change` with that name and a new expression sets it like any parameter
  (`crates/doc/src/params.rs`, the `next.params` branch of the batch change); a driven (reference)
  dimension is read-only and refused, so the scan leaves those out (`read_only`);
- neither command is in a plugin command group (`crates/engine/src/plugin.rs`, `command_group`:
  only `plugin`, `doc`, `file`, `library`, `markup`, `settings`, `ui`, `diagnostics` and the
  file commands are).
This is from SolidCraft's source at tag v0.67.0. A headless run that changes a parametrised sketch
dimension and measures the part is part of the apply PR's CI (`plugin test` and the sequence
check), because solidcraft-cli could not be run on the machine that wrote this PR.

**Decided: one reading of the design.** The scan reads `parameters.list` (every parameter:
feature inputs, sketch dimensions, user parameters), `document.inspect` with
`timeline: "summary"` (each feature's type), `sketch.inspect` once per sketch (each dimension's
kind) and `timeline.inspect` once per extrude (its operation: a cut is a pocket). Every feature
input is a named model parameter (`name_all_feature_inputs` names each one), so feature inputs
and sketch dimensions are the same kind of row and one `parameters.change` can set both.

**Decided: a plain number.** An expression is a plain number when it is only a number with an
optional unit (`6.6`, `6.6 mm`, `0.25in`, `90 deg`). Anything else (`wall*2`, `d3`, `10 + 2`) is
already an expression and is skipped, as are driven dimensions, text parameters, user
parameters and parameters that do not evaluate.

**Decided: groups.** Inputs make one group when they are the same kind of number and the same
value (equal within 1e-9 relative, on the mm or degree value). The kind comes from the feature
type and the field: hole diameter, hole depth, fillet radius, chamfer distance, shell thickness
(`wall`), extrude distance (a cut is `pocket_depth`, a join `boss_height`, a new body
`<name>_thickness`), a primitive's sizes (`<name>_length`, `_width`, `_height`, `_dia`), and for
sketches the dimension kind (`_dia`, `_radius`, `_angle`, horizontal `_length`, vertical
`_width`). Other inputs fall back to `<type>_<field>`. A group is ticked when more than one input
uses it or when it is a main size of the part (a primitive's sizes, a new body's extrude
distance); a value used once is listed unticked, so the user can still tick it.

**Decided: names.** A name comes from the kind; a feature or sketch the user named gives its own
name (`Plate` gives `plate_thickness`, `PlateSketch` gives `plate_length`), a numbered one
(`Box3`, `Sketch1`) the type's. A hole diameter that is a metric screw's clearance drill (the close
to normal fit of the cap screw table, with its slack) is `m6_clearance`, one that is a metric tap
drill `m5_tap`; a size that fits both, or an inch size, stays `hole_dia`. The sizes are the
machinability crate's tables, which already cite their sources: Machinery's Handbook 31st ed.
p. 1744 (`data/machinability/counterbores.json`, whose metric table is marked not yet compared
with the page except the M6 and M8 rows) and Starrett Bulletin 1317 (`tapdrills.rs`). A name only
names a parameter, so a row not yet checked cannot make a wrong part. Names follow SolidCraft's
rule (ASCII letters, digits and `_`, not starting with a digit, at most 64 bytes; its parameters
guide), avoid its unit and function names, and are made unique against every parameter of the
design and the earlier groups (`hole_dia`, `hole_dia_2`).

**Decided: text in a catalog from the start.** Every user-visible string is in
`locales/en.json`, keyed by stable ids (CamCraftLabs#711's rule). A test fails when a key the code
asks for is missing, when a catalog key is unused, or when the code holds a literal that reads as
a sentence. An unknown language uses English; SolidCraft does not yet tell a plugin its language.

**Dependencies.** No new outside crate. The plugin uses our own `machinability` (for the two
drill tables), our own `plugin-panel` (the panel's cell type and WIT glue) and the workspace's
`serde_json`.

**Dropped.** Reading the design from `parameters.export` with `include_model` (it names each
sketch dimension's owner in one call) needs the `file` command group, which an install would
have to ask the user for; `sketch.inspect` per sketch needs none. Editing feature fields with
`timeline.edit` field by field: `parameters.change` on the input's parameter does the same for
feature inputs and sketch dimensions alike. Grouping across kinds (a 6 mm hole and a 6 mm
fillet): the same number in a different role is a different size. Relations between groups
(hole spacing = length - 2 x margin) are left for 0.2.

**Cost to change.** The kinds and names are one table in `names.rs`; grouping is `group.rs`.
A change to SolidCraft's reply fields would touch `scan.rs` only.
