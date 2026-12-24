---
issue: 1107
summary: "A translation of Moldability is a file locales/<tag>.json in each crate that has texts, with the key of the English text beside each translation, turned into a static table at compile time; a language changes words only, never a finding"
---

## CamCraftLabs#1107 - The catalog files of a language

**Decided.** A language is one file `locales/<tag>.json` in `mold` (the findings and the texts of the data files) and in `moldability-plugin` (its settings, buttons and messages). The texts that a mold report shares with `machinability` (cards, pictures, part readers) come from the catalogs of that crate, in their own form (CamCraftLabs#1106); a test refuses a language that `machinability` lacks. The tags are those of `crates/make-parametric-plugin/locales`. An entry is `"<id>": {"from": "<key>", "text": "<translation>"}`; `from` is a short hash of the English text that it was made from. `_language` is the language's own name and `_note` says that no native speaker has reviewed it. A text that a native speaker has read gets `"reviewed": "<date>"`, and `translate.py merge` refuses to replace it. The English of the plugin is `locales/en.json`, a flat object of id to text; the English of `mold` stays in its Rust catalog and its data files. An id without a translation stays English.

A build script turns each file into a static table at compile time (`build-support/keyed_locales.rs`), so the plugin parses no JSON while it runs: SolidCraft calls `ui-provider.describe` before every entry on a fixed fuel (CamCraftLabs#384), and CI checks the `design.changed` listener on half of a fixed fuel (CamCraftLabs#566). Parsing the English file at run time spent the listener's whole half.

The tests refuse a catalog that lacks an id, has an id that English lacks, was made from an older English text, or changes a placeholder, a number, a unit or a code. For the plugin's own texts they also hold the product names, the buttons named by their labels, the rows of a status, the 240 characters of the card, and the shop terms of `data/glossary/`. A further test checks every stored test part in each process: a language gives the same rules, severities, faces, wall, score and verdict as English.

The page shows English until a person picks a language, and says beside the list that the translations are not natively reviewed. Nothing in the plugin picks a language: SolidCraft does not tell plugins its language yet.

**Why.** A wrong word in a finding can cost a mold, so the numbers and codes must be compared by a machine, and an English text that changes must not keep an old translation in silence. One file per crate keeps each id beside the code that has it. One entry per line keeps a correction a change of one line.

**Two forms became one.** CamCraftLabs#1145 and CamCraftLabs#1134 were made at the same time, and #1145 was merged first with a flat `id: text` file for each language and a mark for a whole file (`_reviewed`). That form cannot mark one reviewed text, which the issue asks for, or show that the English moved on. #1134 keeps the English file, the compile-time tables and the tests of #1145, and its own form and texts for German and Dutch, which had been read for meaning beside the English.

**Dropped.** Rust tables (`text/de.rs`): a translator should not edit code. Reading the files at run time: the fuel above, and the page has no files. Raising the plugin's fuel request: the listener's budget is a half on purpose (CamCraftLabs#566). Following the browser's language on the page: the texts are not reviewed, so a person chooses them. The glossary test does not enforce "edge", "mold" or "wall": "edge gate" names a gate, not an edge; "mold" names the command-line tool as often as the tool itself; and the German plural "Wände" does not contain the stem of "Wand", so the check would demand wrong German. For "draft" the test also takes the glossary's word for "draft angle": the Dutch word of the CAD command (aanzet) means feed, as the note of its row says.

The `glossary_terms` CI lane (CamCraftLabs#1125) runs the Rust tests that read `data/glossary/` when a pull request changes the glossary alone. `tests/translations.rs` reads it, so the lane runs that file too, and `scripts/workflows/test_scope.py` holds the list.

**Cost to change.** Another form needs a change of `build-support/keyed_locales.rs`, `scripts/plugin-text/translate.py` and the translation tests, and a script over the catalogs. A changed English text needs its translation made again (or its `from` updated by a person who has read both) in each language before the tests pass.
