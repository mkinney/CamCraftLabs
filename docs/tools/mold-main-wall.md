# Main walls and solid lengths

A solid 40 × 10 × 13 mm block has a 10 mm section. Its 13 mm height
must not become another main wall in `MOLD-WALL-VAR`. A region now counts
only when more than 2 % of its samples have an inside ball diameter at least
90 % of the inward ray length. This allows gently tapered skins to qualify. Other samples in that
region still contribute to its range, including samples near edges.

Try the stored bottle example:

```sh
cargo run --locked -p mold -- check data/mold/examples/bottle-shape.brep.json --material pp --format json
```

The 72 mm distance from base to top is not a main wall. The test samples this
fixture with a 24000-point area budget, including pulls along X, Y and Z.
Its SolidCraft command script is `tools/mold-examples/bottle-shape.json`;
the stored reader output and script come unchanged from CamCraftLabs#970,
PR #1009 at `cf224a008ee425eab03b81a8bd31decf42c91622` (0.1 mm deflection).

This is a sampled geometric heuristic, not proof of moldability. It can miss
regions without enough sampled points where the ball nearly fills the ray. It changes only
main-region qualification for wall variation; nominal thickness, local wall
checks and thick-section checks keep their existing measurements. Thick and
thin floors remain covered by the wall-variation tests.
