---
issue: 711
summary: "The texts of the data files (rule titles, explanations, fixes, table names) get ids from where they are in the file; the files stay the English text"
---

<!-- provenance: decision record for the data-file texts of the Machinability and Moldability catalogs (CamCraftLabs#711); our own text. -->
## CamCraftLabs#711 - Texts of the data files by id

**Decided.** A finding's title, explanation, numbers, fixes and trade-offs come from the rule files
(`data/machinability/rules/*.json`, `data/mold/rules/*.json`), and the names and worded values of
the tables come from their files. Each text that a user reads has a stable id made from where it is
in its file: `<crate>.rule.<RULE-ID>.<field>`, with array positions for suggestions
(`mold.rule.CAST-DRAFT.suggestions.0.fix`), and `<crate>.<table>.<path>` for a table
(`mold.table.materials.rows.pp.name`, `machinability.materials.materials.aluminum-6061.name`).
The file stays the English text, next to its sources. Another language's catalog
(`crates/machinability/src/text/`, `crates/mold/src/catalog/`) may hold a text for such an id;
reading the file in that language replaces the English text where the catalog has one, and
everything else stays English. English, and any language without a catalog, reads the file
exactly as before (the same `serde_json::from_str`).

Each kind of file names its shown fields and its not-shown fields (sources, pages, ids, notes for
maintainers) in `crates/machinability/src/data_texts.rs` and `crates/mold/src/data_texts.rs`.
`tests/data_text.rs` in each crate refuses a text field in no list, checks that a language with
every id leaves no English text behind, and checks a translated catalog's data ids and
placeholders against the English of the files. Only a value that reads as words gets an id: the
words that the code matches (`under`, `about`, the ISO group letter `P`) stay as they are.

**Why.** The finding texts are most of what a user reads, and they were in no catalog. Copying
their 1,166 texts (800 of rules, 366 of tables) into the Rust catalogs would have doubled each text (the web pages and the
source checks read the files) and made about 3,000 changed lines; a copy can also drift from its
file. Ids from the path need no list that other PRs edit.

**Dropped.** Moving the texts out of the files into the catalogs: the files would lose their texts
next to their sources, and the web pages that read them would change. Ids written into each file
by hand: hundreds of new fields to keep unique, for what the path already says.

**Cost to change.** An id changes when a rule is renamed, a table key changes, or the suggestions
of a rule are reordered; a translation of that text then falls back to English until its id is
updated, and the catalog test names the stale id. A later format must keep the ids or move the
translations with it. No new dependency; the material list's check reads materials.json as
written, since its group order is checked in English.
