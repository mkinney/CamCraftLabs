## CamCraftLabs#261 - machinability: tool directions default to the top only, clearer choices, 4-axis indexing

**Decided.** The default tool direction of machinability is the top only (+Z): a 3-axis mill and one setup, on the page, the CLI (`--directions`) and MCP (`directions`). The choices, in this order on the page:

1. 3-axis, one setup: from the top only (`top`, also `3axis`; the default).
2. 3-axis, flip the part: any of the 6 sides (`6`, also `flip`), the old default.
3. 4-axis indexing (`4axis`): the 8 directions square to the rotary axis at 45 degree steps. The axis is a setting: A around X (`4axis`, `4axis-a`) or B around Y (`4axis-b`). The two ends of the rotary axis are added only with a re-clamp (`-reclamp` suffix; a checkbox on the page).
4. 5-axis 3+2 (indexed): the 6 sides and 12 directions at 45 degrees (`3+2`).

The analysis output names the sides in plain words (`top`, `bottom`, `front` -Y, `back` +Y, `right` +X, `left` -X, and `top-front` for a 45 degree direction), as the views of the picture do. `setup_directions` changes from `+Z`-style labels to these names, and a new field `setups_text` gives the score line (`2 setups: top, bottom`). Simultaneous 5-axis is not rated, and the page, the MCP schema and the docs say so.

The test parts' expected findings (`data/machinability/expected.json`) stay as they were, analyzed with the six sides (`--directions 6`), so that the side features are still checked.

**Why.** The owner asked for top only as the default and the six sides further down, and asked what 4-axis and 5-axis mean. The issue text is the record: CamCraftLabs#261 (its "What" quotes the owner's request). The old label "The 6 axis directions" read as a 6-axis machine; it meant flipping the part for several setups.

**Dropped.** A separate 4-axis checkbox beside the list (the issue asks for one list); keeping the `+Z`-style labels in `setup_directions` and adding plain names in a second field (two names for one thing); rating simultaneous 5-axis (the check is reach along fixed directions, and a swept tool is out of its scope, see docs/machinability.md "Limits").

**Cost to change.** The default is one line in `settings.rs` (`Settings::default`) and the `selected` option of the page; tests in `crates/machinability/tests/directions.rs`, `crates/machinability-web/tests/input.rs` and `web/test.mjs` pin it. A reader of the MCP or JSON output that matched `+Z` in `setup_directions` must match `top` now.
