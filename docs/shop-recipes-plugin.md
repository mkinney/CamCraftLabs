# Shop Recipes: the SolidCraft plugin (CamCraftLabs#1297)

Pick a thing, type a few sizes, and get the parts as a design whose sizes stay parameters, plus one
page that says how to make it. What a user needs is the README of the future release repository,
[`release/solidcraft-shop-recipes/repo/README.md`](../release/solidcraft-shop-recipes/repo/README.md).
How a recipe is written, and why, is [the decision](decisions/1297-shop-recipes.md). The first
recipe is a hinge. Nothing is published yet:
[`NOT-PUBLISHED.md`](../release/solidcraft-shop-recipes/NOT-PUBLISHED.md) lists what a first release
still needs.

## Try it

CI keeps the package as the artifact `shop-recipes-plugin` of each run of `ci.yml` that touches it:
`zip/` has the zip for **Install plugin…**, and `designs/` the page and the design's script
(`solidcraft-cli run design.json --save hinge.sc`) for each tested size.
To build it yourself, with `solidcraft-cli` 0.67.0 or later on `PATH`:

```sh
sh crates/shop-recipes-plugin/package.sh target/shop-recipes-plugin/shop-recipes
```

To make only the page, the pictures and the script of the design, without SolidCraft:

```sh
cargo run -p shop-recipes-plugin --bin shop-recipe -- hinge '{"thickness": "1/8 in", "pin": "1/4 in"}' target/hinge
```

## What happens on a click

1. The recipe reads the form. A size that cannot work is refused at its field, with what to type.
2. The plugin draws the design from the recipe's list of commands, in one undo step.
3. It compares the volume of each body with the calculated one, turns the thing through its movement
   and measures the gaps at each place. Where SolidCraft cannot measure a place, it takes one half a
   degree or a degree beside it, and the page names that one.
4. If all is right it writes the page into the approved folder. If not, it says what is wrong, and
   SolidCraft takes the drawing back.

## Write the next recipe

A recipe is a folder, `crates/shop-recipes-plugin/src/things/<name>/`. `build.rs` finds it, so no
list has to be edited. It has at least three files:

| File | What is in it |
|---|---|
| `mod.rs` | `pub const THING: Thing`: the name, the form and the function `plan` |
| `en.json` | every text of the form and the page; the keys start with the recipe's name |
| `sources.json` | each source: what was taken from it, the page, the address |

`plan` gets the form's values and returns a `Plan` (`src/thing.rs`): the commands that draw the
design, the volume of each body, the movement to check, and the page. The frame does the rest: the
button, the drawing, the check and the page's layout. `src/length.rs` reads sizes such as
`1 1/2 in`, and `src/svg.rs` draws pictures with size lines. If the design needs a SolidCraft
command that is not in `COMMANDS` (`src/manifest.rs`), add it there.

In this order it goes fast:

1. **Sources.** Find a book with its page, a standard, or a web page for each number and each way of
   working. Open the page. A number without a page is not on the recipe.
2. **Sizes.** Calculate them in a file of their own, and refuse what cannot work.
3. **Drawing.** Write the script and run `shop-recipe`, then `solidcraft-cli run` on its
   `design.json`. Use parameters in the expressions, so that a later change of a size works.
4. **Page.** What the thing does, what can hurt somebody, whether it was made for real, what to buy
   instead, tools, steps, the other ways with their waste, what the page does not know.
5. **Look.** Open the page and read it as somebody who has never made a part. Can each step be done
   with only what stands above it?
6. **Tests.** Add the sizes to `ci/design-cases.json`, with each limit of the form, and a
   `package-tests/` case for the entry and one for its largest size: a run may take 30 s.
   Test that the page warns of each kind of work that its steps ask for.

The tests hold each recipe to the rules: `tests/page.rs` runs over all of them.

## Tests

| What | Where |
|---|---|
| Sizes, flat pattern, gaps and refusals, calculated | `cargo test -p shop-recipes-plugin` |
| 24 hinges from 1 to 5 mm and 1/16 to 1/8 in, with the smallest and the largest that the form accepts, drawn and measured by SolidCraft | `ci/design_check.py` |
| The package and its entries | `solidcraft-cli plugin check` and `plugin test --require-cases` |
| Installed as a user does, then changed by hand and undone | `ci/sequence_check.py` with `sequence-tests/` |

CI runs all of them in the lane `shop_recipes_plugin` of `.github/workflows/ci.yml`.
