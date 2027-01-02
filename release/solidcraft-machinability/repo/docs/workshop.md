# Machinability

Machinability rates how easy the open design is to mill on a 3-axis machine. It gives a score out
of 100, a verdict, the setups the part needs and a list of findings, each marked on the part's own
faces, and it fixes the common ones in one click. Once installed, it is the **Machinability** group
on the ribbon's **Inspect** tab: click **Check part**.

![The Machinability panel beside a block part, the faces of its sharp inside corners marked in blue](docs/cover.png)

## Score, verdict and setups

**Check part** asks for the material, the tool directions, the smallest tool and the stock (the
defaults are fine for a first try), then opens the panel with one answer on top, for example "Can't be
made yet". The tab **Fix** goes through the problems one step at a time. The tab **All** has every finding,
then the score and each setup with how it holds the part.
**Edit intent** keeps the material, machine and stock in the design, so every later rating uses them.

**Click Check part again after each change of the design.** The panel does not see each change: when you
move two equal holes apart by the same amount, the old answer stays, "Ready to make" too. Version 0.8.0
and older do not see any hole, slot or pocket that you move inside the part.

![A block part rated 0 of 100, impossible on 3-axis as designed, with its one setup and the findings that cost the most points first](docs/images/05-rated-score-and-findings.png)

## One-click fixes

Click a finding to select its faces. **Fix chosen** rounds sharp inside corners with SolidCraft's
own fillet. It can also make a hole a through hole, shorten it, move it to a common drill size,
grow a small radius to the tool, swap an outside round for a chamfer or widen a slot to a common
cutter. Each fix is one step that **Undo** takes back, and a fix that cannot be done says why.

![The same part after Fix all sharp corners: 8 of its 11 pocket corners rounded, and the panel saying why 3 stay](docs/images/07-apply-fix-result.png)

## What it checks

Reach and setups, thin walls and deep pockets, corners and edges, holes, counterbores and threads,
bent sheet metal, hard materials and fine finishes, and a part too large for the stock or the
machine. Each finding says how serious it is and what to change. A part with nothing to fix gets
100 and says how many checks it passed.

![A small block with a rounded pocket and one hole, rated 100 of 100, easy, with no problems found](docs/images/08-clean-part-no-problems.png)

## Install

You need SolidCraft 0.78.0 or later on the desktop. Use **Open in SolidCraft** on this page, or in
SolidCraft open **Preferences > Plugins > Install from URL…** and paste
`mkinney/solidcraft-machinability`. The install screen asks for one folder that you choose, where
the plugin writes the STEP file it rates. It needs no account and sends nothing over the network.

## More

- The full manual: the [README](https://github.com/mkinney/solidcraft-machinability#readme), and
  the [complete guide](https://github.com/mkinney/CamCraftLabs/blob/main/docs/machinability-plugin.md)
  with every button and setting.
- Try the same rating in your browser on a STEP file:
  [labs.craftydevs.org/machinability](https://labs.craftydevs.org/machinability/).
- The other CamCraft Labs plugins:
  [Moldability](https://github.com/mkinney/solidcraft-moldability) checks a part for molding and
  casting, [Make Parametric](https://github.com/mkinney/solidcraft-make-parametric) turns the
  numbers typed into a design into named parameters, and
  [nc2sc](https://github.com/mkinney/solidcraft-nc2sc) opens a G-code program as the part it cuts.
- Questions, bugs and ideas:
  [open an issue](https://github.com/mkinney/solidcraft-machinability/issues/new/choose).
