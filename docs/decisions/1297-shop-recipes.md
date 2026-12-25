---
issue: 1297
summary: "Shop Recipes plugin: a recipe is a folder with its form, sizes, drawing, page and sources; dangers stand first, a number needs a page that was opened, and a drawing that fails its check is not kept"
---

## CamCraftLabs#1297 - How a shop recipe is written

**Decided.**

- **One folder per recipe**, `crates/shop-recipes-plugin/src/things/<name>/`, found by `build.rs`.
  It returns a `Plan`: the commands that draw the design, the volume of each body, the movement to
  check and the page. The frame draws, checks and lays out the page, the same for each recipe.
- **What can hurt somebody stands first** on the page, before any size or step. There is no recipe
  for a thing that holds a load over people, and the page says so. Each kind of work that a step asks
  for has its warning, and a test compares the two for every way, material and with no holes.
- **A number that decides whether the part works or is safe has a source that was opened**, named on
  the page with what was taken from it. Our own choices (the gap, the width of a knuckle) are listed
  as our own. Where no readable source was found, the page gives no number: it gives no rivet size.
- **A recipe says whether it was made for real.** The hinge says that it was not, and asks for a
  trial piece first.
- **The drawn bodies are measured, not only the formula.** Each volume must be the calculated one,
  and no two parts may come nearer than their gap at any tested place of the movement. If one check
  fails or gives no answer, nothing is kept and no page is written.
- **The form accepts only what is tested.** Each limit is the size of a hinge that CI draws and
  measures.
- **A size that cannot work is refused** at its field, with a size that does work as it is printed.
  The smallest bend radii are for one bend on a press or for half a turn, and an eye goes further
  round. The page says this.
- **The flat pattern counts the length on the middle of the thickness**, so it has exactly the
  leaf's volume. The Navy manual's bend rule gives a shorter one. The page prints both and says to
  cut the longer one and file.
- **The plugin asks for one folder to write to**, reads nothing and has no network. The page is one
  HTML file that loads nothing.
- **No public repository yet.** `release/solidcraft-shop-recipes/` has its files, and
  `NOT-PUBLISHED.md` keeps the plugin off the home page until the owner publishes it.

**Why.** The page is for somebody who has never made the part, so a wrong or unsourced number costs
them metal or a finger. A drawing can be wrong where the formula is right: the first cut-outs left
slivers of the eye, and only the measured volume showed it. A fixed shape for a recipe makes the
next one a matter of its sources, its geometry and its words.

**Dropped.** One general "bent part" recipe with many fields: a beginner cannot fill it in. A page
that is made again when a parameter changes: the plugin does not run then, so the page says to start
a new design. Drawing without a page when the folder is refused: SolidCraft ends the run itself.
Registering the plugin in the release tool now: its tests want every plugin's Workshop page to link
every other, and this repository does not exist.

**Cost to change.** The page's order and the check are in the frame (`page.rs`, `check.rs`,
`component.rs`), so a change reaches every recipe at once. A new field of `Plan` or `Recipe` touches
each recipe. The parameter names (`hinge_…`) are in the designs that users keep; renaming them does
not break those designs, but the plugin no longer sees that such a design already has a hinge.
