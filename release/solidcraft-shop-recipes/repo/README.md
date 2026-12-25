# Shop Recipes for SolidCraft

A SolidCraft plugin for people who make things in a shop. Pick a thing and type a few sizes. You get
the parts as a design whose sizes you can still change, and one page to print that says how to make
it: what can hurt you, what to buy, the flat pattern, the tools and every step.

The first recipe is a **hinge**: two leaves and a pin, from strip or plate of 1 to 5 mm,
up to 300 mm long.

It runs inside SolidCraft's plugin sandbox, needs no account and sends nothing over the network.

This repository holds only the release: the workflow that builds the plugin from
[CamCraftLabs](https://github.com/mkinney/CamCraftLabs) at the commit named in `source.toml`, tests
it with SolidCraft headless and publishes it, plus this README, the changelog and the license. The
code (`crates/shop-recipes-plugin`), its issues and its guide are in CamCraftLabs.

## Make a hinge

1. Start a new design and click **Hinge** on the **Model** tab.
2. Choose how you want to make it, and type the length, the width of one leaf, the thickness and the
   pin. Write the unit: `2 mm`, `1/8 in`. The rest is chosen for you, and you can change it.
3. Press the button. SolidCraft draws the leaves, the pin and the flat pattern. The plugin turns the
   drawn hinge from closed to the angle that you asked for and measures the gaps. If something would
   touch, it says so and keeps nothing.
4. Open `hinge-recipe.html` in the folder that you approved, and print it.

There are four ways to make it, and the page shows the metal and the waste of each side by side:

| Way | What you need |
|---|---|
| Rolled from strip | a vise, a hammer and a round bar |
| Bent and welded | the same, a welding set and suction for its smoke |
| Bent and riveted | the same, and rivets |
| Milled from two blocks | a milling machine |

To change a size later, edit the design's parameters (`hinge_length`, `hinge_pin` and so on), and
turn the hinge with `hinge_angle`. The page does not follow: for a new page, start a new design.

## What it does not do

- **Nobody has made the hinge from this page yet.** The sizes are calculated and the drawing is
  checked. Make the trial piece that the page asks for.
- It does not calculate what the hinge can carry. Never use it where something can fall on a person.
- It refuses a bend that is tighter than the values it has a source for, and says which pin or strip
  would do. Those values are for simpler bends than an eye, and the page says so.
- The panel, the form and the page are in English.

Each page ends with its sources: the book with its page, the standard or the web page.

## Install

You need SolidCraft 0.67.0 or later (the release names its own minimum in `plugin.json`).

1. In SolidCraft open **Preferences > Plugins**.
2. Choose **Install from URL…** and paste `mkinney/solidcraft-shop-recipes`.
3. Choose **Review package**. The plugin asks for one folder. It writes the pages there and reads
   nothing from it.
4. Choose the folder, then **Install**. The **Hinge** button appears on the **Model** tab.

Or download `shop-recipes-<version>.zip` from the
[latest release](https://github.com/mkinney/solidcraft-shop-recipes/releases/latest) (do not unzip
it) and use **Install plugin…** on the same page.

## About

Shop Recipes is part of the CamCraft Labs work around
[CamCraft](https://github.com/NeoTech/Camcraft), the open-source CAM program. It runs in
[SolidCraft](https://solidcraft.io/), the CAD program. This plugin is independent: it is not made,
reviewed or endorsed by SolidCraft's makers.

## Releasing (maintainers)

Each change to this repository's files is made in CamCraftLabs (`release/solidcraft-shop-recipes/`)
and reviewed there; nothing is pushed to `main` here by hand.

## License

Apache-2.0, the same as CamCraftLabs. See `LICENSE`.
