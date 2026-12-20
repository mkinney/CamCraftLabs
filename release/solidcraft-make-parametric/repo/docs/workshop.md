# Make Parametric

Make Parametric turns the numbers typed into a finished design into named parameters. You drew a
plate, drilled four equal holes and rounded two edges at 3 mm; now the edges must be 10 mm. Instead
of opening each fillet, you scan the design once, apply, and from then on both edges follow one
parameter. Once installed, it is the **Make Parametric** button on the ribbon's **Model** tab.

![The sample plate twice: as drawn, 100 mm long with 3 mm rounded edges, and after two parameters changed, 140 mm long with 10 mm edges](docs/cover.png)

## Scan

**Scan** reads every feature and the dimensions of up to 105 sketches, and lists the numbers that
are typed in. Equal numbers of the same kind make one row: four 6.6 mm holes are one row. Each row
gets a name from what it is: `m6_clearance` for a hole that fits an M6 screw, `fillet_radius`,
`plate_thickness`, `plate_length` for a length in a sketch named Plate.

![The Make Parametric panel after Scan on the sample plate: eight rows, the four used more than once ticked](docs/images/03-scanned-rows.png)

## Tick and name

Rows used more than once, and the main sizes, are ticked already. Click a row to tick or untick it;
double-click it to give it a name of your own. A name that clashes with another row, a parameter of
the design, a unit or a function is refused.

![The small form that gives the row plate_length its name](docs/images/04-rename-a-row.png)

## Apply

**Apply** makes each ticked row one parameter, and every feature of that row follows it. The part
does not change shape, and one **Undo** takes all of it back. The parameters are SolidCraft's own,
in its parameter table: change one there and the part changes with it.

![After Apply: five new parameters in the parameter table, plate_length set to 140 mm and the plate longer](docs/images/05-applied.png)

## One number for each size

On the sample plate the two rounded edges share one row, `fillet_radius`, and the four holes share
`m6_clearance`. Before the scan, each of those numbers sat in its own feature.

![The sample plate as drawn: 100 mm long, four holes, a pocket and two edges rounded at 3 mm](docs/images/01-plate-as-drawn.png)

## Change it once, and what stays yours

Set `fillet_radius` to 10 mm and both edges follow. The plugin does not guess relations between
numbers: when `plate_length` grows, the holes stay where you drew them, and a formula for that is
yours to write in the parameter table. An imported STEP part or a mesh has no typed numbers to find.

![The same plate after the change: 140 mm long with 10 mm rounded edges, the holes where they were drawn](docs/images/02-plate-after-the-change.png)

## Install

You need SolidCraft 0.67.0 or later on the desktop. Use **Open in SolidCraft** on this page, or in
SolidCraft open **Preferences > Plugins > Install from URL…** and paste
`mkinney/solidcraft-make-parametric`. It asks for no permission at all: no command group, no
folder, no files and no network, and it needs no account. It only reads the design, adds
parameters and sets feature and sketch values, as you could by hand.

## More

- The full manual, with every naming rule and limit: the
  [README](https://github.com/mkinney/solidcraft-make-parametric#readme).
- The other CamCraft Labs plugins:
  [Machinability](https://github.com/mkinney/solidcraft-machinability) rates a part for 3-axis
  milling, and [Moldability](https://github.com/mkinney/solidcraft-moldability) checks it for
  molding and casting.
- Questions, bugs and ideas:
  [open an issue](https://github.com/mkinney/solidcraft-make-parametric/issues/new/choose).
