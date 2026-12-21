---
issue: 711
summary: "Export English plugin catalogs to blank translation worksheets"
---

## CamCraftLabs#711 - Plugin translation worksheet

**Decided.** A local standard-library command exports the Machinability or
Moldability English plugin catalog as UTF-8 TSV. The header is `id`, `english`,
`placeholders`, `translation`. Rows are sorted by ID. Placeholder names appear
once each, sorted, with their braces. Translation cells start blank. TSV quoting
preserves embedded tabs, quotes and newlines. No file is overwritten, including
a symlink. The output contains no language, reviewer or approval assertion.

**Why.** Translators can work on the actual compiled English wording without
editing Rust or inadvertently inventing text IDs. Catalog strings are one-line
Rust tuples today. The exporter accepts that shape and JSON-compatible string
escapes, refuses duplicate IDs, empty entries and unfamiliar tuple syntax,
and collects both en.rs and its en/*.rs shards. It reads catalog sources only,
not manuals or other products. Provenance is our own English catalogs.

**Dropped.** Automatic import and language selection: a worksheet is not a
validated runtime catalog. Finding text from the analysis crates is not mixed
with the plugin text. No dependency, release or publishing step is introduced.

**Cost to change.** Consumers of this worksheet must coordinate changes to the
header. A change in Rust catalog layout or string escape syntax needs an exporter
update and a regression test. Translation integration and host locale support
remain separate work on CamCraftLabs#711.
