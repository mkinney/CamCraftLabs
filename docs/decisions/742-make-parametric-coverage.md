---
issue: 742
summary: "Make Parametric coverage: one CI case per SolidCraft 0.67 feature kind with numeric inputs (30 pass), each scanned, applied, changed and compared with the part drawn with the new number; mirror and loft have no numeric input and are listed as skipped with the reason; the scan reply gains `skipped` and each group's `quantity`"
---

## CamCraftLabs#742 - Make Parametric: coverage of SolidCraft's feature kinds

Until now the tests used one synthetic plate (four holes, fillets, a pocket) and refusal cases.
This PR sweeps SolidCraft's feature kinds instead. It adds to the scan reply that agents read (`skipped`, `quantity`), so it records its
decisions here.

**Decided: the list of kinds comes from SolidCraft 0.67.0's own definitions.** A feature's numeric
inputs are the fields of `FeatureKind` (crates/doc/src/document.rs at tag v0.67.0) marked
`#[walk(length|angle|unitless = "<label>")]`. Each one becomes a model parameter (`dN`) that
`parameters.list` lists with `source: feature`, `input: <label>`, and unit `mm`, `deg` or empty
(crates/doc/src/params.rs). Sketch dimensions are parameters with `source: sketch`. The command
parameters of each case come from SolidCraft's schemas (crates/engine/src/schema) and its own
tests. The kinds asked for, with their numeric fields (label, quantity):

| kind | numeric fields in 0.67.0 |
|---|---|
| solid.box | Length, Width, Height (length) |
| solid.cylinder | Radius, Height (length) |
| solid.sphere | Radius (length) |
| solid.cone | Radius, Top radius, Height (length) |
| solid.torus | Major radius, Minor radius (length) |
| solid.wedge | Length, Width, Height, Top x min, Top x max, Top z min, Top z max (length) |
| solid.extrude, cut, thin | Distance, Distance 2, Start offset, To offset, To offset 2 (length); Taper angle, Taper angle 2 (angle); thin: Thickness, Thickness 2 (length) |
| solid.revolve | Angle, Angle 2 (angle) |
| solid.sweep | Twist (angle); Scale (no unit) |
| solid.loft | none |
| solid.hole | Diameter, Depth, Thread depth (length); drilled: Tip angle; counterbore: Counterbore diameter, Counterbore depth, Bridge layer (length), Tip angle; countersink: Countersink diameter, Head clearance (length), Countersink angle, Tip angle (angle); far side: Far counterbore diameter and depth, Far countersink diameter and angle. A tapped hole's thread size is a designation (text), not an input |
| solid.fillet | Radius (or the style's label), Edge radius per edge (length) |
| solid.chamfer | Distance, Distance 2 (length), Angle (angle) |
| solid.shell | Thickness (length) |
| solid.draft | Angle (angle) |
| solid.pattern.rectangular | Quantity, Quantity 2 (no unit); Spacing, Spacing 2, Extent, Extent 2, Spacing list (length) |
| solid.pattern.circular | Quantity (no unit), Total angle (angle) |
| solid.pattern.path | Quantity (no unit), Distance (length) |
| solid.mirror | none |
| solid.offset_face | Distance (length) |
| surface.thicken | Thickness (length) |
| sheet.flange (edge) | Height, Bend radius, Corner relief, Offset, Start and End set-back, Start and End extension, Bend allowance (length); Angle (angle); K-factor (no unit). The base flange has none |
| sketch.dimension | one parameter per driving dimension: LinearDimension, DiameterDimension, RadialDimension (length), AngularDimension (angle) |

**Decided: one case per kind, run in CI, compared with the part drawn with the new number.** Each
case (`crates/make-parametric-plugin/coverage/*.json`) builds its design from commands, with no
design file. `ci/coverage_check.py` runs it through solidcraft-cli 0.67.0 (the CI install, checked
by digest) and checks three things:
- the scan finds exactly the case's fields with the right quantity, and every nonzero plain input
  that `parameters.list` lists for the feature;
- after `apply` the part measures as before;
- after `parameters.change` to a new value the part measures like the reference design: body
  count, volume, bounding box and, where asked, the radii of its cylindrical faces from
  `model.faces`.

A case fails if the change leaves the part unchanged, so a vacuous "follows" cannot pass. Comparing
with a design drawn with the new number needs no volume formula (the rule of
742-make-parametric-apply.md). Two worked examples (`examples/`: a bracket with two hole patterns
and rounded corners, and a turned knob with a chamfer and a bore) change several parameters at
once, and run in the same step.

**Decided: a kind with no numeric input is skipped with its reason, not an error.** In 0.67.0,
`solid.mirror` and `solid.loft` have no `#[walk(length|angle|unitless)]` field, so
`parameters.list` has no row for them. The scan now ends its reply with `skipped`:
`{owner, type, field, param, reason, why}`. Reasons: `no_numeric_input` (a feature other than a
sketch with no row), `no_dimension` (a sketch with no driving dimension: it can have numbers, so
the reply says to add a dimension and scan again; coverage case 33), `expression`, `driven`,
`zero`, `error`, `text`. This is also where an agent learns why a number it expected is not
offered. The coverage cases 12-loft and 26-mirror check it. Each group of the
reply also carries `quantity` (`length`, `angle`, `count`; "count" includes a factor such as a
sweep's Scale, which has no unit either).

**Decided: the PR is stacked on CamCraftLabs#752.** Its base is #752's branch, so its diff is the
sweep only and can be reviewed on its own. When #752 merges, GitHub moves the base to main. It
touches #753 and #764 only at the workflow's last step and one new block of en.json keys.

**Result (CI on this PR).** 30 kinds pass (scanned, applied, follows). 2 are skipped as
`no_numeric_input`: solid.mirror and solid.loft. Both examples pass.

**Dropped.** Formula checks of each volume: a reference design is simpler and covers every kind
the same way. Cases for every kind of 0.67.0, including ribs, bosses, frames, cell grids, the
surface commands, gears and the other sheet-metal commands: they are read through the same
`parameters.list` rows, so the scan sees them, but each would need its own design. They wait
until someone needs one. Placement coordinates (a primitive's corner or base, a hole's
`position`) are not model parameters in 0.67.0 (`#[walk(placement)]`, no `dN` name), so Make
Parametric cannot offer them. They are not listed as skipped, because `parameters.list` has no
row to read.

**Cost to change.** A new kind is one JSON file in `coverage/` and a row in the crate README (a
test fails without it). A SolidCraft release that adds inputs to a kind makes its case fail with
the field the scan now finds, which is the signal to update the case.
