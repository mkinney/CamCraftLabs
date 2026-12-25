# machinability

[All tools](../../README.md#utilities)

Reads a part (STEP through an OpenCascade container, or a SolidCraft design through SolidCraft headless) and reports a score, the number of setups and findings in the shared form. Build the reader once with `docker build -t camcraftlabs-step-reader tools/step-reader`, then:

```sh
cargo build --release -p machinability
target/release/machinability analyze data/machinability/parts/deep_hole.step
target/release/machinability mcp      # MCP server on stdio, tool analyze_part
```

Example (the part with a D4 hole, 24 mm deep; the score table, then one card per problem; `--all` lists every place and `--sources` prints the sources):

```
deep_hole.step  -  score 90 of 100 (easy)
1 setup (from top) | 40.0 x 40.0 x 30.0 mm | 8 faces | aluminum-6061 | tool radius 3 mm

  Rule                                              Findings  Points off
  ● Deep hole                     HOLE-DEEP                1           8
  ● Blind hole with a flat bottom HOLE-FLAT-BOTTOM         1           2
                                                    ────────  ──────────
  Total                                                    2          10

COSTLY  Deep hole  D4.00 hole, 24.0 mm deep                           [1]
  Measured: depth 6.0 x diameter   Limit: 3 x
  Where:    hole D4.00 at (0.0, 0.0, 18.0)
  Why:      A twist drill gets harder to use as the depth grows: chips do not leave, coolant
            does not arrive and the drill wanders. Beyond about 3 diameters the drill must be
            pecked, and beyond about 8 a gun drill or another deep-hole method is used.
  Fix:      1. Make the hole shorter or larger in diameter.
               - The shape changes.
            2. Drill from both sides if the hole goes through.
               - Two setups and a small step where the holes meet.
            3. Use a gun drill or a deep-hole drill.
               - A special machine or a sub-contractor.
            4. With a plain twist drill, pull out often to clear the chips.
               - A longer cycle.
  Sources:  [1] [2] [3] [4]   (--sources to print them)

NOTE  Blind hole with a flat bottom  D4.00 hole, 24.0 mm deep         [2]
  Where:    hole D4.00 at (0.0, 0.0, 18.0)
  Why:      A drill leaves a cone at the bottom of a blind hole. A flat bottom needs a second
            operation with an end mill.
  Fix:      1. Allow a drill-point (cone) bottom on the drawing.
               - The hole must be a little deeper for the same usable depth.
            2. Keep the flat bottom: drill first and stop short, then make the bottom flat with
               an end mill that cuts to its centre.
               - An extra tool and an extra operation.
  Sources:  [5] [6] [7]   (--sources to print them)
```

In the browser: `sh crates/machinability-web/build.sh` builds a static page (WebAssembly, no container) where you drop a STEP file or a SolidCraft design and get the same findings with a 3D view; the file stays on your computer ([docs/machinability.md](../machinability.md#in-the-browser), CamCraftLabs#97).

Rules, settings, score and test parts: [`docs/machinability.md`](../machinability.md).

The SolidCraft plugin (CamCraftLabs#220) is released from its own repository, `mkinney/solidcraft-machinability`, so that SolidCraft offers its updates on the plugin card (CamCraftLabs#222). `crates/plugin-release` makes the release zip and checks the published release the way SolidCraft reads it; `release/solidcraft-machinability/` holds that repository's files and the dry run. Steps: [docs/machinability-plugin-release.md](../machinability-plugin-release.md).
