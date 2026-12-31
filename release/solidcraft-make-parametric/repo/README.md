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
code (`crates/make-parametric-plugin`) and its guide are in CamCraftLabs. Report a problem
[here](https://github.com/mkinney/solidcraft-make-parametric/issues/new/choose), in this repository.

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

![After Apply: five new parameters in SolidCraft's parameter table, plate_length set to 140 mm and the plate longer](docs/cover.png)

After **Apply**, with `plate_length` set to 140 mm in SolidCraft's parameter table: the panel says
"Made 5 parameters; 12 inputs now follow them", and the plate is longer.

These three are taken in SolidCraft 0.68.0's window, on the sample plate.

## Tidy history

**Tidy history** is for a long row of steps with default names. It shows a preview first: a step with
a default name is named after its body ("Table, cut 3"), and each run of two or more steps of one body
goes into a folder (a design with only one body gets no folder). **Apply tidy** makes the change.
Names and folders that you made stay, nothing is reordered, and one **Undo** takes it all back. Every
body is measured before and after; if one changed, the whole change is taken back. The preview also
lists the steps that have a warning; the plugin does not repair them. One run reads at most 230 steps
(sketches, steps after the timeline marker and linked or imported parts are not counted) and makes at
most 230 changes (new names, also those of sketches, and folders). A larger design is refused.

## Install

You need SolidCraft 0.78.0 or later (the release names its own minimum in `plugin.json`).

1. In SolidCraft open **Preferences > Plugins**.
2. Choose **Install from URL…** and paste `mkinney/solidcraft-make-parametric`.
   To pin a version, add its tag: `mkinney/solidcraft-make-parametric@v0.1.0`.
3. Choose **Review package**. SolidCraft downloads the release's one `.zip`, checks it against the
   SHA-256 that GitHub lists for it, and shows what the plugin asks for. This one asks for no
   command group and no folder: it reads the design, adds parameters, sets feature and sketch
   values, and with **Tidy history** renames steps and puts them into folders, the same as you can
   by hand.
4. Choose **Install**. The **Make Parametric** button appears on the **Model** tab of the ribbon.

Or download `make-parametric-<version>.zip` from the
[latest release](https://github.com/mkinney/solidcraft-make-parametric/releases/latest) (do not
unzip it) and use **Install plugin…** on the same page. The Mac App Store build of SolidCraft
installs only this way, from the `.zip`.

## What you see in the panel

- **Scan** reads every feature, and the dimensions of up to 105 sketches (see Limits). Values that
  are already a formula or a parameter are left alone, and so are driven (reference) dimensions
  and zeros.
- Each row gets a name from what it is:
  - a hole that fits an ISO metric screw clearance or tap drill: `m6_clearance`, `m5_tap`;
    other holes `hole_dia`, and their depth `hole_depth`;
  - a fillet `fillet_radius`, a chamfer `chamfer`, a shell `wall`;
  - a cut extrude `pocket_depth`, a joined one `boss_height`, any other one (such as one that
    makes a new body) `plate_thickness` (or its own name, `base_thickness` for an extrude named
    Base). This needs the extrude to be read: in a design with many sketches it may not be (see
    Limits), and then its distance is called `extrude_distance`;
  - a box `box_length`, `box_width`, `box_height` (or its own name: `block_length` for a box
    named Block), and the radius and height of a cylinder or cone and the radius of a sphere the
    same way (`cylinder_radius`). A cone's top radius is always `cone_top_radius`, and a torus has
    `torus_major_radius` and `torus_minor_radius`, also when you gave the feature its own name;
  - a diameter in a sketch that fits a screw clearance or tap drill gets the screw's name, as a hole
    does: 6.6 mm is `m6_clearance`, also in a sketch named Plate. Any other sketch dimension gets
    the sketch's name plus `_length`, `_width`, `_dia`, `_radius`, `_angle` or `_dim`
    (`plate_length` in a sketch named Plate or PlateSketch). When equal dimensions of more than one
    sketch make one row, the first of them gives the name;
  - a name that is already used gets a number: `hole_dia_2`.
- Rows used more than once, and the main sizes, are ticked. The main sizes are the length, width
  and height of a box, the radius and height of a cylinder or cone, the radius of a sphere, and an
  extrude distance named `plate_thickness` or after its extrude. A number used once that is not a
  main size is shown but not ticked; tick it yourself if you want it. A cone's top radius, the two
  radii of a torus and the distance of an extrude that was not read (`extrude_distance`) are not
  main sizes.
- **Rename** does the same as a double-click on a row. A name has the letters `a` to `z`
  and `A` to `Z` (no accents), digits and `_`, does not start with a digit, has at most 64
  characters, is not a unit, function or constant (`mm`, `sin`, `pi`), and is not the name of
  another row or of a parameter that the design has. `e`, `E` and names such as `e1` are refused
  too, because SolidCraft reads `2e1` as 20.
- If the list is out of date when you press **Apply** (a number is new, gone, or has another value
  or proposed name), **Apply** refuses and asks you to scan again. A change that leaves the list the
  same, such as a new mirror, does not stop it.
- Your ticks and names are kept for the open design only. After you close the design and open it
  again, press **Scan** again.
- One **Apply** makes at most 120 parameters, and fewer when their rows have more than 6,000
  numbers together. A row is never split, so a first row with more than 6,000 is made alone. If
  ticked rows are left, it says how many; they keep their ticks and names, and you press **Apply**
  again for them.

A name is only a name. `m6_clearance` says what the number looked like when you scanned. If you
set it to the size of another screw, rename it, and check the hole size yourself.

## Limits

- It does not find relations between numbers. It does not know that the holes sit a fixed distance
  from the edge, so when you make the plate longer, the holes stay where you drew them (the second
  picture shows this). You can write such a formula yourself in the parameter table.
- It needs a design with features. An imported STEP part or a mesh has no typed-in numbers to find.
- Two numbers that are equal by chance and of the same kind land in one row. Look at **Used by**
  before you press **Apply**.
- After **Apply**, a sketch dimension follows its parameter, and SolidCraft may then move both
  ends of the dimension when you change it; a number typed into the dimension keeps its first
  point. So a change can place a sketch a little differently than typing the number would. In two
  of SolidCraft's own example designs, a feature that broke at a larger size kept failing when the
  parameter was set back, where typing the first number back repaired it. This is SolidCraft's
  behaviour, not the plugin's: a parameter made by hand does the same. It is
  [reported to SolidCraft](https://github.com/tangency-labs/solidcraft/issues/38040), and is the same in 0.70.0.
- Very large designs are refused with a message, before anything is changed: more than 10,000
  plain numbers or more than 20,000 features. A design whose numbers SolidCraft cannot hand to a
  plugin at once (over 1 MiB; one of SolidCraft's examples with about 5,200 feature numbers is
  over) cannot be scanned.
- **Scan** reads the details of at most 105 sketches and extrudes together, the sketches first.
  The dimensions of a sketch past that budget are left out, and the panel does not warn you: its
  status line counts only what is listed. The reply that an agent or a script gets from the scan
  does report them: at most 500 left-out items one by one, and a count for each reason. An extrude
  past the budget is still listed, but its distance gets the plain name `extrude_distance` and is
  ticked only when the same number is used more than once.
- Your ticks and names are kept in SolidCraft's storage for a plugin, which holds 64 KiB. A tick
  or a new name that would take that record over 64 KiB is refused with a message, and nothing
  changes. Only the rows whose tick or name you changed count, so this needs many changed rows
  with long names. The rows that an **Apply** makes into parameters no longer count.
- Two runs of the plugin at the same moment (two windows, or a script beside you) can meet while
  SolidCraft saves that record. SolidCraft keeps the first and refuses the other one with "its user
  settings changed or are being written by another run" or "permission denied: user-storage: ... the
  settings were not saved". No permission is missing. Look whether the design has the change
  already, and if not, run it again.
- The panel is in English only in this release. Its texts are translated into 23 languages
  (Arabic, Bulgarian, Czech, Danish, Dutch, Finnish, French, German, Hindi, Hungarian, Italian,
  Japanese, Korean, Norwegian (Bokmål), Polish, Portuguese, Romanian, Russian, Simplified Chinese,
  Spanish, Swedish, Turkish and Ukrainian), but SolidCraft does not yet tell a plugin which
  language you use. They show only in a later release of the plugin, made once SolidCraft's
  plugin API names your language. No native speaker has reviewed any of the translations;
  corrections are welcome as an issue in this repository.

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
