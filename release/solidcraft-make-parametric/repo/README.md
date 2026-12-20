# Make Parametric for SolidCraft

A SolidCraft plugin that turns the typed-in numbers of a finished design into named parameters.
You drew a plate, drilled four equal holes in it and rounded two edges at 3 mm. Now the customer
wants the edges at 10 mm. Without parameters you open each fillet and type the number again. With
this plugin you press **Scan**, see that the row `fillet_radius` is ticked, and press **Apply**.
From then on both edges follow one parameter: change it once and both change.

It runs inside SolidCraft's plugin sandbox, needs no account, asks for no permission and sends
nothing over the network.

| | |
|---|---|
| ![The sample plate as drawn, 100 mm long with 3 mm rounded edges](docs/images/01-plate-as-drawn.png) | ![The same plate after two parameters were changed: 140 mm long with 10 mm rounded edges](docs/images/02-plate-after-the-change.png) |
| The plate as drawn. | The same plate after Apply, with `plate_length` and `fillet_radius` changed. |

These two are drawn by SolidCraft 0.67.0 without its window, from the plugin's own sample plate.
They show the part; the pictures of the panel are under [Three steps](#three-steps).

This repository holds only the release: the workflow that builds the plugin from
[CamCraftLabs](https://github.com/mkinney/CamCraftLabs) at the commit named in `source.toml`, tests
it with SolidCraft headless and publishes it, plus this README, the changelog and the license. The
code (`crates/make-parametric-plugin`), its issues and its guide are in CamCraftLabs.

## Three steps

1. **Scan.** Open your design, click **Make Parametric** on the **Model** tab and press **Scan**.
   The panel lists the numbers that are typed into the design. Equal numbers of the same kind are
   one row: four 6.6 mm holes are one row.
2. **Tick and name.** Rows that are used more than once are ticked already. Click a row to tick or
   untick it. Double-click it to give it your own name.
3. **Apply.** Each ticked row becomes one parameter, and every feature of that row follows it.
   Change the parameter in SolidCraft's parameter table and the part changes with it.

The part does not change shape when you press **Apply**, and one **Undo** takes all of it back.

![The panel after Scan on the sample plate: eight rows, the four repeated ones ticked](docs/images/03-scanned-rows.png)

After **Scan**: eight rows, and the four that are used more than once are ticked.

![The small form that gives the row plate_length its name](docs/images/04-rename-a-row.png)

A double-click on a row opens the small form for its name.

![After Apply: five new parameters in SolidCraft's parameter table, plate_length set to 140 mm and the plate longer](docs/images/05-applied.png)

After **Apply**, with `plate_length` set to 140 mm in SolidCraft's parameter table: the panel says
"Made 5 parameters; 12 inputs now follow them", and the plate is longer.

These three are taken in SolidCraft 0.68.0's window, on the sample plate.

## Install

You need SolidCraft 0.67.0 or later (the release names its own minimum in `plugin.json`).

1. In SolidCraft open **Preferences > Plugins**.
2. Choose **Install from URL…** and paste `mkinney/solidcraft-make-parametric`.
   To pin a version, add its tag: `mkinney/solidcraft-make-parametric@v0.1.0`.
3. Choose **Review package**. SolidCraft downloads the release's one `.zip`, checks it against the
   SHA-256 that GitHub lists for it, and shows what the plugin asks for. This one asks for no
   command group and no folder: it only reads the design, adds parameters and sets feature and
   sketch values, the same as you can by hand.
4. Choose **Install**. The **Make Parametric** button appears on the **Model** tab of the ribbon.

Or download `make-parametric-<version>.zip` from the
[latest release](https://github.com/mkinney/solidcraft-make-parametric/releases/latest) (do not
unzip it) and use **Install plugin…** on the same page. The Mac App Store build of SolidCraft
installs only this way, from the `.zip`.

## What you see in the panel

- **Scan** reads every feature and every sketch dimension. Values that are already a formula or a
  parameter are left alone, and so are driven (reference) dimensions and zeros.
- Each row gets a name from what it is:
  - a hole that fits an ISO metric screw clearance or tap drill: `m6_clearance`, `m5_tap`;
    other holes `hole_dia`, and their depth `hole_depth`;
  - a fillet `fillet_radius`, a chamfer `chamfer`, a shell `wall`;
  - a cut extrude `pocket_depth`, a joined one `boss_height`, one that makes a new body
    `plate_thickness` (or its own name, `base_thickness` for an extrude named Base);
  - a box `block_length`, `block_width`, `block_height` (from the box's name);
  - a sketch dimension the sketch's name plus `_length`, `_width`, `_dia`, `_radius` or `_angle`.
- Rows used more than once, and the main sizes (a box's length, width and height, the thickness of
  the extrude that makes the body), are ticked. A number used once that is not a main size is
  shown but not ticked; tick it yourself if you want it.
- **Rename** does the same as a double-click on a row.
- If you change the design after **Scan**, **Apply** refuses and asks you to scan again, so it
  never writes a parameter into a feature that has changed.

A name is only a name. `m6_clearance` says what the number looked like when you scanned. If you
set it to the size of another screw, rename it, and check the hole size yourself.

## Limits

- It does not find relations between numbers. It does not know that the holes sit a fixed distance
  from the edge, so when you make the plate longer, the holes stay where you drew them (the second
  picture shows this). You can write such a formula yourself in the parameter table.
- It needs a design with features. An imported STEP part or a mesh has no typed-in numbers to find.
- Two numbers that are equal by chance and of the same kind land in one row. Look at **Used by**
  before you press **Apply**.
- A design with a very large number of features is refused with a message.
- The panel is in English only for now.

## Updates

The plugin names this repository in `updates.github`. SolidCraft shows **Update to x.y.z** on the
plugin's card in **Preferences > Plugins** when a newer stable release is out (unless you turned
update checks off). **Remove** on the same card removes the plugin. The parameters it made are
normal SolidCraft parameters, so they stay in your designs.

## About

Make Parametric is part of the CamCraft Labs work around
[CamCraft](https://github.com/NeoTech/Camcraft), the open-source CAM program. It runs in
[SolidCraft](https://solidcraft.io/)
([GitHub: tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft)), the CAD program.
This plugin is independent: it is not made, reviewed or endorsed by SolidCraft's makers, Tangency
Labs.

## Releasing (maintainers)

Each change to this repository's files is made in CamCraftLabs
(`release/solidcraft-make-parametric/`) and reviewed there; nothing is pushed to `main` here by
hand. The steps are in CamCraftLabs' `docs/make-parametric-plugin.md`.

## License

Apache-2.0, the same as CamCraftLabs. See `LICENSE`.
