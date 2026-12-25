# Shop Recipes (SolidCraft plugin)

Draws a thing for the shop from a few sizes, checks the drawing, and writes one page that says how to
make it (CamCraftLabs#1297). The first recipe is a hinge: rolled from strip, bent and welded or
riveted, or milled from two blocks.

- Use, tests and how to write the next recipe: [`docs/shop-recipes-plugin.md`](../../docs/shop-recipes-plugin.md)
- Why a recipe is written this way: [`docs/decisions/1297-shop-recipes.md`](../../docs/decisions/1297-shop-recipes.md)

`src/things/` has one folder per recipe. The other files of `src/` are the frame that all recipes use.
