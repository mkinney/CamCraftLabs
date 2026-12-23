---
issue: 711
summary: "The texts of the data files (rule titles, explanations, fixes, table names) get ids from where they are in the file; the files stay the English text"
---

<!-- provenance: decision record for the data-file texts of the Machinability and Moldability catalogs (CamCraftLabs#711); our own text. -->
## CamCraftLabs#711 - Texts of the data files by id

**Decided.** A finding's title, explanation, numbers, fixes and trade-offs come from the rule files
(`data/machinability/rules/*.json`, `data/mold/rules/*.json`), and the names and worded values of
the tables come from their files. Each text that a user reads has a stable id made from where it is
in its file: `<crate>.rule.<RULE-ID>.<field>`, and `<crate>.<table>.<path>` for a table
(`mold.table.materials.rows.pp.name`, `machinability.materials.materials.aluminum-6061.name`).
An item of a list is named by its own `id`, else by 8 hex digits of the FNV-1a hash of its
shown English texts (`mold.rule.CAST-DRAFT.suggestions.d4fdb124.fix`), never by its place: a list
put in another order keeps each translation with its own item, and an item whose English changes
gets a new id, so its old translation is refused by the catalog check instead of being shown next
to the new text of a sibling.
The file stays the English text, next to its sources. Another language's catalog
(`crates/machinability/src/text/`, `crates/mold/src/catalog/`) may hold a text for such an id;
reading the file in that language replaces the English text where the catalog has one, and
everything else stays English. English, and any language without a catalog, reads the file
exactly as before (the same `serde_json::from_str`).

Each kind of file names its shown fields and its not-shown fields (sources, pages, ids, notes for
maintainers) in `crates/machinability/src/data_texts.rs` and `crates/mold/src/data_texts.rs`.
`tests/data_text.rs` in each crate refuses a text field in no list, checks that a language with
every id leaves no English text behind, and checks a translated catalog's data ids and
placeholders against the English of the files; the crates' own catalog tests use the same
check, so a catalog that translates data texts passes them. Every value of a shown field with a
word in it gets an id, one word too (`honing`, `vise`), except the words that the code matches
there, listed by kind (`matched`: `under`, `about`; the material groups `plastic`, `composite`,
`wood`). A value with no word (the ISO group letter `P`, `400 W`) stays as it is.
Code that must know which fix a finding offers (the through-hole action of `MACH-HOLE-BORE`)
picks the fix by its `when` condition and compares its words in the finding's language, never
against the English of the file (review of PR #1087).

**Why.** The finding texts are most of what a user reads, and they were in no catalog. Copying
their 1,190 texts (804 of rules, 386 of tables) into the Rust catalogs would have doubled each text (the web pages and the
source checks read the files) and made about 3,000 changed lines; a copy can also drift from its
file. Ids from the path need no list that other PRs edit.

**Dropped.** Moving the texts out of the files into the catalogs: the files would lose their texts
next to their sources, and the web pages that read them would change. Ids written into each file
by hand: hundreds of new fields to keep unique, for what the path already says.

**Dropped too.** Ids from the place in a list (`suggestions.0`): reordering the suggestions would
silently put one fix's translation next to another fix's trade-off (review of PR #1087).

**Cost to change.** An id changes when a rule is renamed, a table key changes, or an English text
of a list item changes; a translation of that text then falls back to English until its id is
updated, and the catalog test names the stale id. A later format must keep the ids or move the
translations with it. No new dependency; the material list's check reads materials.json as
written, since its group order is checked in English.
