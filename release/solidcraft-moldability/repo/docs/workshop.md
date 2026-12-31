# Moldability

Moldability checks whether the open design can be molded or cast, and where not. For injection
molding it looks at draft, undercuts, walls, corners, ribs, gussets, bosses, holes, lettering,
threads, snap-fit arms and living hinges; it also has the part checks of rotational molding, molded
rubber and gravity casting. Each finding is a row in the **Moldability** panel, and a click on it
selects its faces. Once installed, it is the **Moldability** button on the ribbon's **Inspect** tab.
The pictures here show the panel of version 0.3.0; it looks different now.

![The Moldability panel beside an open box with a rib, a boss and a window in one wall: 10 findings, the most serious first](docs/cover.png)

## Undercuts

An undercut is a part of the part that the mold would have to pass through on its way out. The
check finds them along the pull you set (an axis, typed numbers, or a picked face or edge), tells a
small one that can be stripped off the core from one that needs a slide, and, for a side action you
name, gives the slide's travel.

![The sides of the window in the box wall marked in blue: the mold cannot pull away from them](docs/images/07-undercut-marked-on-model.png)

## Draft, and a button that adds it

Faces along the pull need draft to leave the steel: the check marks those with less than the limit,
and asks for more on textured faces. **Fix draft** adds the missing draft about the parting plane
as one step that **Undo** takes back, then checks the part again; if a finding would remain, it
deletes the change and says why.

![The inside faces of the box, the rib and the boss marked in blue: none of them has draft along the pull](docs/images/06-draft-marked-on-model.png)

## Walls, corners, ribs and bosses

A wall outside the material's range, an abrupt change of thickness, a thick section that will sink,
a sharp inside corner, a rib, gusset or boss out of proportion, a long thin core pin, a hole too
near an edge. Each finding says why it matters and what to change. **Round corners** rounds the
sharp inside corners and the outside corners behind them in one step.

![An open box with 0.5 mm walls, all its faces marked in blue: thinner than polypropylene fills](docs/images/08-thin-wall-marked-on-model.png)

## A ready part, then its mold

A part with nothing to fix gets a score of 100 and tips on where to put the gate and the vents.
**Make mold** then cuts a simple two-plate mold for the injection machine chosen in Settings, with
sprue, runner, gate, vents, ejector and dowel holes, a three-plate mold for a pin gate, or a
gravity mold. It refuses a mold that does not fit the machine, and it makes no slides or shaped
parting surfaces.

![A flat plate checked for injection molding in polypropylene: score 100 of 100, ready, no problems found](docs/images/09-clean-part-no-problems.png)

## Install

You need SolidCraft 0.77.0 or later on the desktop. Use **Open in SolidCraft** on this page, or in
SolidCraft open **Preferences > Plugins > Install from URL…** and paste
`mkinney/solidcraft-moldability`. The install screen asks for one folder that you choose, where the
plugin writes the STEP file it checks. It needs no account and sends nothing over the network.

## More

- The full manual, with every rule and its limits: the
  [README](https://github.com/mkinney/solidcraft-moldability#readme).
- Try the same checks in your browser on a STEP or STL file (nothing is uploaded):
  [labs.craftydevs.org/moldability](https://labs.craftydevs.org/moldability/).
- The other CamCraft Labs plugins:
  [Machinability](https://github.com/mkinney/solidcraft-machinability) rates a part for 3-axis
  milling, [Make Parametric](https://github.com/mkinney/solidcraft-make-parametric) turns the
  numbers typed into a design into named parameters, and
  [nc2sc](https://github.com/mkinney/solidcraft-nc2sc) opens a G-code program as the part it cuts.
- Questions, bugs and ideas:
  [open an issue](https://github.com/mkinney/solidcraft-moldability/issues).
