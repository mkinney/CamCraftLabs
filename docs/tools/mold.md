# mold

[All tools](../../README.md#utilities)

Checks a part (STEP, SolidCraft design or reader `.json`, read as machinability reads it) for injection molding along a pull direction with a flat parting plane, and reports findings in the shared form (CamCraftLabs#232). The rules and materials come from the mold data tables of CamCraftLabs#231 (`data/mold/`):

```sh
cargo build --release -p mold
target/release/mold check data/mold/parts/strip.step --material pp
target/release/mold check data/mold/parts/draft.step --draft-script draft.json   # the offered draft as SolidCraft steps
target/release/mold air data/mold/examples/blind-pocket.brep.json   # the air that a silicone mold traps (CamCraftLabs#961)
target/release/mold mcp      # MCP server on stdio, tool check_part
target/release/mold render data/mold/parts/boss.brep.json --page --machine pim-150a --material ps > boss.html
                             # one static page: findings marked on the part, the mold pieces (CamCraftLabs#237)
```

Example (a square tube with a bead round it, 1.5 % undercut; first finding):

```
data/mold/parts/strip.step: pull +Z, parting plane at 0.00 mm, material pp, nominal wall 1.50 mm, 6 finding(s)
data/mold/parts/strip.step, faces F1, F2, F3, F4, F5 near (0.0, -0.0, 7.8): costly [MOLD-STRIP] Undercut that must be stripped off: faces F1, F2, F3, F4, F5 hold the part by 1.49 % undercut
    measured: 1.49 % undercut; limit: under 2 % for pp to strip off
```

In the browser: [labs.craftydevs.org/moldability/](https://labs.craftydevs.org/moldability/). `sh crates/moldability-web/build.sh` builds that page (WebAssembly), where you drop a STEP or STL file or a SolidCraft design and get the same findings with a 3D view; the file stays on your computer ([docs/mold.md](../mold.md#in-the-browser), CamCraftLabs#428).

Rules, options, the thickness measure, test parts and lanes: [`docs/mold.md`](../mold.md). The SolidCraft features the tool needs, and where each is filed: [`docs/mold-solidcraft-features.md`](../mold-solidcraft-features.md).

The same checks run inside SolidCraft as the **Moldability** plugin (`crates/moldability-plugin`, CamCraftLabs#371): it checks the open design and lists the findings in a docked panel, where a click selects a finding's faces. It is released from its own repository, `mkinney/solidcraft-moldability`, whose files are kept and reviewed in `release/solidcraft-moldability/`; the first release is [v0.1.0](https://github.com/mkinney/solidcraft-moldability/releases/tag/v0.1.0) (install: **Preferences > Plugins > Install from GitHub**, `mkinney/solidcraft-moldability`). Guide and release steps: [`docs/moldability-plugin.md`](../moldability-plugin.md).
Message catalog and contributor checks: [Mold check messages](mold-check-catalog.md).

[mold finished](mold-finished.md): a last look at the bodies of a silicone mold: the thinnest silicone, the inserts and the scale of the master.

[mold shell](mold-shell.md): whether the rigid shell round a silicone mold comes off, half by half.

[Silicone grade reference](silicone-grade-data.md): grade-specific Mold Star
properties for material comparison and downloadable source records.
- `mold stretch PART` gives the least stretch that lets a one-piece silicone mold come straight off the part, beside the silicone's elongation at break: [mold stretch](mold-stretch.md).
- `mold bubbles` estimates which small bubbles stay in a silicone or a casting resin, and how narrow a gap it still fills: [mold bubbles](mold-bubbles.md).
