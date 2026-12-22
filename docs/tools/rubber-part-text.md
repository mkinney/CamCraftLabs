# Rubber part geometry messages

The mold panel and CLI share English catalog messages for rubber holes, corners
and rounded parting edges. Their ids start with `rubber.part.`. Missing or unknown
languages fall back to English; no reviewed translation is added yet.

Run from the repository root:

```sh
cargo run --locked -p mold -- check data/mold/test-parts/rubber_grommet_2_5x.brep.json --process rubber --material rubber --pull +z
```

The hole finding reports diameter 2.00 mm and depth 5.0 mm, or 2.5 times the
diameter. Geometry, thresholds, severity and English numeric formatting are
unchanged. The source-text guard now also covers `rubber_part.rs`.
