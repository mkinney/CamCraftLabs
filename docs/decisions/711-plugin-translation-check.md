---
issue: 711
summary: "Validate returned plugin worksheets against a saved blank original"
---

## CamCraftLabs#711 - Returned plugin worksheet structure

**Decided.** A local standard-library checker consumes the four-column UTF-8 TSV
contract of the plugin worksheet exporter: id, english, placeholders, translation.
It requires the same unique IDs and frozen cells as a caller-selected blank
original. Filled translations preserve named placeholder occurrence counts.
All translations are required by default; an explicit partial mode accepts
blanks but requires at least one filled entry. Neither input is modified.

**Why.** Translators need to detect spreadsheet damage and missing substitutions
before a developer integrates a catalog. Row order is immaterial; quoted tabs
and newlines are valid. Malformed braces and malformed TSV are refused rather
than accepted as valid substitutions. This is our own worksheet contract, with
no external implementation or dependency.

**Dropped.** Automatic approval, catalog import and source authenticity claims.
The caller must use a fresh original export. Meaning, terminology, preserved
commands and units require separate review; structural success cannot approve
those. No language selection, publication or reviewer identity is introduced.

**Cost to change.** A column change must coordinate with the exporter. Catalogs
that introduce literal braces need an explicit escaping contract before this
checker can accept them.
