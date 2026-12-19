---
issue: 330
summary: "machinability web reads STEP files only: the chooser takes `.step,.stp`, a dropped `.sc` or `.solidcraft` gets one sentence pointing to the SolidCraft plugin (not an error), the page no longer builds or loads the design reader of CamCraftLabs#255 (`crates/machinability-sc` stays, unused by the page), and the top of the page is the issue's short text with the rest behind \"More\""
---

## CamCraftLabs#330 - machinability web: STEP files only on the page, designs to the SolidCraft plugin

**Decided.**

1. **The page reads STEP files only.** The file chooser has `accept=".step,.stp"`. A dropped or chosen SolidCraft design (`.sc`, `.solidcraft`) is not checked on the page: the status line gives one sentence that points to the SolidCraft plugin (`web/files.js`, `pluginPointer`), not an error, and the last result is cleared as for any file the page does not check. This is the issue's done-means list ([CamCraftLabs#330](https://github.com/mkinney/CamCraftLabs/issues/330), "Done means", items 1 and 2), written from the owner's user test of 2026-12-10.
2. **The page no longer loads the design reader of CamCraftLabs#255.** `app.js` has no design path, `design.js` and `smoke-designs.mjs` are gone, and `build.sh` no longer builds `crates/machinability-sc` or runs `wasm-bindgen`, so the 152 MB module is not in the build and CI and the site deploy no longer install `wasm-bindgen`. This replaces items 5 and 6 of [255-machinability-web-designs.md](255-machinability-web-designs.md) for the page.
3. **`crates/machinability-sc` stays in the repository** with its native tests (`tests/designs.rs`, the `design-reader` CI job). The page does not use it. Whether to delete it is not part of this issue.
4. **The top of the page is short.** The issue's suggested text for the lead, the examples line, the privacy box, the drop box title and its hint, with the rest of the old note (parameters, fixes as features, the dead shape, "Coming: thread and hole data") behind a "More" box in the drop box. "STEP" appears twice in the visible text above the settings (the lead and "STEP files only.").

**Why.** The issue asks for a file chooser that takes "only what the page can read (`accept=".step,.stp"`)" and for a dropped `.sc` to get "the one-sentence pointer to the plugin, not an error". Keeping the in-page reader would break both. The plugin rates the design itself: it keeps the parameters and makes fixes as SolidCraft features that one Undo takes back ([machinability-plugin.md](../machinability-plugin.md)). The page cannot do either of those on a design, because it only ever saw the exported STEP shape (255, "Partial").

**Dropped.**
- *Keep reading designs on the page and only shorten the text.* This would contradict both done-means items above.
- *Delete `crates/machinability-sc` and its CI job in this PR.* The issue does not ask for it. Keeping the crate means the page path can come back by reverting this PR's `app.js` and `build.sh`.

**Cost to change.** To read designs on the page again, revert this PR's changes to `app.js`, `build.sh`, `index.html` (`accept` and the hint), `test.mjs` and `smoke.mjs`, and add back `design.js`, `smoke-designs.mjs` and the `wasm-bindgen` install steps in `ci.yml`, `labs-site.yml` and `machinability-web.yml`.
