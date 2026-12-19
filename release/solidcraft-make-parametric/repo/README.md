# Make Parametric for SolidCraft

A SolidCraft plugin that turns the typed-in numbers of a finished design into named parameters.
You drew a plate, put four 6.6 mm holes in it, rounded two edges at 3 mm and cut a 4 mm pocket.
Now the customer wants a looser fit for the M6 screws. Without parameters you edit four holes one
by one. With this plugin you press **Scan**, see that the row `m6_clearance` is ticked, and press
**Apply**. From then on the four holes follow one parameter: change it to 6.8 mm and all four change.

It runs inside SolidCraft's plugin sandbox, needs no account, asks for no folder and sends nothing
over the network.

This repository holds only the release: the workflow that builds the plugin from
[CamCraftLabs](https://github.com/mkinney/CamCraftLabs) at the commit named in `source.toml`, tests
it with SolidCraft headless and publishes it, plus this README, the changelog and the license. The
code (`crates/make-parametric-plugin`), its issues and its guide are in CamCraftLabs.

## Install

You need SolidCraft 0.67.0 or later.

1. In SolidCraft open **Preferences > Plugins**.
2. Choose **Install from URL…** and paste `mkinney/solidcraft-make-parametric`.
3. Choose **Review package**. The plugin asks for no command group and no folder: it only reads
   the design, adds parameters and changes feature and sketch values, the same as you can by hand.
4. Choose **Install**. The **Make Parametric** button appears on the **Model** tab of the ribbon.

Or download `make-parametric-<version>.zip` from the latest release (do not unzip it) and use
**Install plugin…** on the same page.

## Use it

1. Open a design and click **Make Parametric**. The panel opens.
2. Press **Scan**. The plugin reads every feature and every sketch dimension and lists the values
   that are still typed-in numbers. Values that are already a formula or a parameter are left
   alone, and so are driven (reference) dimensions.
3. Equal values of the same kind become one row: four holes of 6.6 mm are one row, used by 4
   features. Each row gets a name from what it is:
   - a hole that fits an ISO metric screw clearance or tap drill: `m6_clearance`, `m5_tap`;
     other holes `hole_dia`, and their depth `hole_depth`;
   - a fillet `fillet_radius`, a chamfer `chamfer`, a shell `wall`;
   - a cut extrude `pocket_depth`, a joined one `boss_height`, one that makes a new body
     `plate_thickness` (or its own name, `base_thickness` for an extrude named Base);
   - a box `block_length`, `block_width`, `block_height` (from the box's name);
   - a sketch dimension the sketch's name plus `_length`, `_width`, `_dia`, `_radius` or `_angle`.
4. Rows used more than once, and the main sizes (a box's length, width and height, the thickness
   of the extrude that makes the body), are ticked. A number used once that is not a main size is
   shown but not ticked; tick it yourself if you want it.
5. Click a row to tick or untick it. Double-click it (or press **Rename**) to give it your own name.
6. Press **Apply**. The plugin adds one parameter per ticked row and points every feature and
   dimension of that row at it. It is one step: **Undo** takes all of it back.
7. Change a parameter in SolidCraft's parameter table; every feature that uses it follows.

If you change the design after **Scan**, **Apply** refuses and asks you to scan again, so it never
writes a parameter into a feature that has changed.

## What it does not do yet

It makes each row a plain parameter. It does not find relations between them, for example that the
hole spacing is the plate length less two margins, or that a pocket is centred. That is planned
for a later version.

## License

Apache-2.0, see `LICENSE`.
