---
issue: 1107
summary: "A translation of Moldability is a file locales/<tag>.json in each crate that has texts, with the key of the English text beside each translation; a language changes words only, never a finding"
---

## CamCraftLabs#1107 - The catalog files of a language

**Decided.** A language is one file `locales/<tag>.json` in `mold` (the findings and the texts of the data files) and in `moldability-plugin` (its settings, buttons and messages). The texts that a mold report shares with `machinability` (cards, pictures, part readers) come from the catalogs of that crate, in their own form (CamCraftLabs#1106); a test refuses a language that `machinability` lacks. The tags are those of `crates/make-parametric-plugin/locales`. An entry is `"<id>": {"from": "<key>", "text": "<translation>"}`; `from` is a short hash of the English text that it was made from. `_language` is the language's own name and `_note` says that no native speaker has reviewed it. A text that a native speaker has read gets `"reviewed": "<date>"`, and `translate.py merge` refuses to replace it. The build script compiles the files in; an id without a text stays English.

The tests refuse a catalog that lacks an id, has an id that English lacks, was made from an older English text, or changes a placeholder, a number, a unit or a code. A further test checks every stored test part in each process: a language gives the same rules, severities, faces, wall, score and verdict as English.

The page shows English until a person picks a language, and says beside the list that the translations are not natively reviewed. Nothing in the plugin picks a language: SolidCraft does not tell plugins its language yet.

**Why.** A wrong word in a finding can cost a mold, so the numbers and codes must be compared by a machine, and an English text that changes must not keep an old translation in silence. One file per crate keeps each id beside the code that has it. One entry per line keeps a correction a change of one line.

**Dropped.** The flat `id: text` form of make-parametric: it cannot mark one reviewed text, or show that the English moved on. Rust tables (`text/de.rs`): a translator should not edit code. Reading the files at run time: the plugin and the page have no files. Following the browser's language on the page: the texts are not reviewed, so a person chooses them.

**Cost to change.** Another form needs a change of `build-support/keyed_locales.rs`, `scripts/plugin-text/translate.py` and one test file, and a script over the catalogs. A changed English text needs its translation made again (or its `from` updated by a person who has read both) in each language before the tests pass.
