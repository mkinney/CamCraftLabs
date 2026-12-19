---
issue: 575
summary: "the panel layout of both SolidCraft plugins (rows, summary and status rows, findings list, buttons and tables, declarations, WIT glue as two macros) is one new crate `crates/plugin-panel` (serde and serde_json only); each plugin keeps only its own content; both plugins' plugin.json byte-identical"
---

## CamCraftLabs#575 - one panel layout for both plugins

**Decided.** The panel layout code of the machinability and moldability SolidCraft plugins lives in one new workspace crate, `crates/plugin-panel`, which both plugins depend on:

- the rows: wrapping to the panel's 44-character width, rows with "..." when cut, a sentence with its end mark;
- the summary table: the score rows, the status rows (a fixed number of rows, one row per sentence, or a later status that fills its rows) and the rating rows under them, at the same row numbers as before;
- the findings list: one row per (row id, text), and the plain text tables (fix area, log);
- the buttons and tables: the layout's `Widget` constants (toolbar, table, tabs, group) and the panel's declarations as plugin.json's `runtime.ui` holds them;
- the WIT glue: two macros, `wit_ui!` (the layout copied into the `ui-provider.describe` records, no JSON) and `wit_data!` (the cells as `ui.set-data` records), which each plugin expands where its own wit-bindgen types are in scope;
- the shared text helpers: the severity words and ids and the `mm` length.

What only one panel has stays in its plugin: the machinability rating lines, the 0.2.0 score join and the indented findings list (`list.rs`); the moldability summary lines, finding rows and failed panel. `machinability_plugin::panel` and `machinability_plugin::report` re-export the moved names, so every caller and test keeps its path.

**Why.** Both panels had their own copy of the declarations writer, the WIT converter, the cell-to-WIT copy, the status rows and the row cells, so a layout fix (wrapping, the title, CamCraftLabs#564) had to be made twice. The output is unchanged: the `plugin.json` that each plugin's manifest binary prints is byte-identical before and after (37,569 and 12,338 bytes), and every existing panel test of both plugins passes unchanged.

**Dropped.**
- Keeping the shared code in `machinability-plugin`, which the moldability plugin already uses: the moldability panel would keep depending on the other plugin for its layout, and a layout change would still read as a machinability change.
- One function for the WIT copy: each plugin generates its own WIT types with `wit_bindgen::generate!`, so a function in a third crate cannot name them; a third crate with its own bindings would need wit-bindgen natively too. A macro keeps the crate plain Rust (serde and serde_json only, no new dependency) and builds for wasm32 as it does natively. Its tests expand both macros against stand-ins with the generated types' shapes.
- Merging the two findings lists: machinability's has an indent column and grouped rows, moldability's has one row per sentence of a finding; they share the row cells only.

**Cost to change.** A new panel layout feature goes into `crates/plugin-panel` and both plugins' tests run on it; both plugin workflows now also run on a change of that crate. Moving the crate at fold-in means moving it with the first plugin that is folded in.
