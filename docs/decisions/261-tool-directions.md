---
issue: 261
summary: "machinability tool directions: top only (+Z) is the default on the page, CLI and MCP; four choices (top, flip to 6 sides, 4-axis indexing A or B with an optional re-clamp of the ends, 3+2); `setup_directions` in plain side names and a new `setups_text`; simultaneous 5-axis is not rated"
---

## CamCraftLabs#261 - machinability: tool directions default to the top only, clearer choices, 4-axis indexing

**Decided.** The default tool direction of machinability is the top only (+Z): a 3-axis mill and one setup, on the page, the CLI (`--directions`) and MCP (`directions`). The choices, in this order on the page:

1. 3-axis, one setup: from the top only (`top`, also `3axis`; the default).
2. 3-axis, flip the part: any of the 6 sides (`6`, also `flip`), the old default.
3. 4-axis indexing (`4axis`): the 8 directions square to the rotary axis at 45 degree steps. The axis is a setting: A around X (`4axis`, `4axis-a`) or B around Y (`4axis-b`). The two ends of the rotary axis are added only with a re-clamp (`-reclamp` suffix; a checkbox on the page).
4. 5-axis 3+2 (indexed): the 6 sides and 12 directions at 45 degrees (`3+2`).

The analysis output names the sides in plain words (`top`, `bottom`, `front` -Y, `back` +Y, `right` +X, `left` -X, and `top-front` for a 45 degree direction), as the views of the picture do. `setup_directions` changes from `+Z`-style labels to these names, and a new field `setups_text` gives the score line (`2 setups: top, bottom`). Simultaneous 5-axis is not rated, and the page, the MCP schema and the docs say so.

The test parts' expected findings (`data/machinability/expected.json`) are analyzed with the six sides (`--directions 6`), so that the side features are still checked.

**Smallest tool radius.** The default `tool_min_radius` is **3 mm** (a 6 mm end mill) on the page, the CLI (`--tool-min-radius`) and MCP (`tool_min_radius`). **The old default was 1 mm.** The page lists common end mills next to the field (diameters with their radii: 3 mm, 1/8 inch, 6 mm, 1/4 inch, 3/8 inch, 10 mm, 12 mm, 1/2 inch; the inch sizes converted at 25.4 mm) and says that molds and dies often use smaller tools. With 3 mm, the test part `deep_slot` (a 3 mm slot with R1.45 corners) also gets MACH-SMALL-FEATURE, MACH-SMALL-RADIUS (2) and MACH-UNDERCUT (4, the corner faces a 6 mm tool cannot get into); `expected.json` has these counts. The other test parts are unchanged. Record: https://github.com/mkinney/CamCraftLabs/issues/261#issuecomment-7600927259.

**No findings.** When a part has no findings, the page, the CLI text, the CLI markdown and the `render --page` page show a plain summary instead of "No findings": `No problems found: all faces reachable in 1 setup (top). Checked: <the titles of the rules that ran>. Not checked: see the notes below.` The checks are taken from the rules table (`rules.json`); the stock, travel and thread rules are named only when the stock, travel or a thread was given. The analysis JSON has the new fields `checks` and `summary`. Record: https://github.com/mkinney/CamCraftLabs/issues/261#issuecomment-7600416886.

**Why.** The owner asked for top only as the default and the six sides further down, and asked what 4-axis and 5-axis mean. The issue text is the record: CamCraftLabs#261 (its "What" quotes the owner's request). The radius and the summary are the two items the owner added to the issue (the comments linked above). The old label "The 6 axis directions" read as a 6-axis machine; it meant flipping the part for several setups.

**Dropped.** A separate 4-axis checkbox beside the list (the issue asks for one list); keeping the `+Z`-style labels in `setup_directions` and adding plain names in a second field (two names for one thing); rating simultaneous 5-axis (the check is reach along fixed directions, and a swept tool is out of its scope, see docs/machinability.md "Limits").

**Cost to change.** The default is one line in `settings.rs` (`Settings::default`) and the `selected` option of the page; tests in `crates/machinability/tests/directions.rs`, `crates/machinability-web/tests/input.rs` and `web/test.mjs` pin it. A reader of the MCP or JSON output that matched `+Z` in `setup_directions` must match `top` now.
