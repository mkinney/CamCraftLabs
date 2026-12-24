# Texts of the data files

Finding titles, explanations, fixes and trade-offs come from the rule files
(`data/machinability/rules/`, `data/mold/rules/`). Material, process, machine and
finish names come from the table files. These files stay the English text. Each
text that a user reads has an id made from its place in the file:

    mold.rule.CAST-DRAFT.title
    mold.rule.CAST-DRAFT.suggestions.d4fdb124.fix
    mold.table.materials.rows.pp.name
    machinability.materials.materials.aluminum-6061.name

An item of a list (a suggestion) is named by a short hash of its
English texts, not by its place, so reordering a list keeps each
translation with its item. When an item's English changes, it gets a
new id, and the catalog test names the old translation.

A language's catalog (`crates/mold/locales/<tag>.json`, [how to translate](plugin-translations.md);
`crates/machinability/locales/<tag>/`, [how to translate](catalog-translation.md))
may give a text for such an id. When the file is read in that language, the
catalog's text is used, and every text the catalog lacks stays English. English,
and any language without a catalog, reads the file as it is written. The plugins
are English until SolidCraft tells them the user's language.

Which fields are shown, per kind of file, is listed in
`crates/mold/src/data_texts.rs` and `crates/machinability/src/data_texts.rs`. A new
text field in a data file fails the tests until it is added to one of the lists.

Contributor check:

```sh
cargo test -p mold -p machinability --test data_text
cargo test -p findings --lib data_text
```

Refs CamCraftLabs#711. The translation worksheet (`scripts/plugin-text/worksheet.py`)
still exports only the plugins' own catalogs, not these texts.
