<!-- provenance: instructions for Labs' product terminology worksheet exporter (#756); our own text. -->
# Review product terminology

Inspect one product term and its translation candidates before preparing a sheet:

```sh
python3 -I scripts/glossary/termbase.py lookup gate --lang de
```

Lookup shows the canonical English meaning and, for product terms, the domain,
products, translation risk and confused-with terms from `terms-products.tsv`.
For example, `gate` is marked high risk and distinguished from `runner`, a door
or barrier, and a logic gate. This context describes the English sense; it does
not approve any candidate. Source notes and candidate order remain visible below
it. TSV exports retain their existing columns and source-specific meanings.

Generate a TSV for a native speaker or technical translator:

```sh
python3 -I scripts/glossary/product_review.py --lang de --out de-product-review.tsv
```

Use any glossary language code, including `zh-CN`. Add `--high-risk` to start
with terms easily confused with another shop word. The output must be a new
file: the command refuses to overwrite a worksheet that may contain feedback.
No third-party package is needed. If the product terms file is missing a worksheet
context column (rank, term, meaning, domain, projects, risk or confused_with),
the command reports the missing columns and creates no worksheet. Restore the
column names before retrying.

For a domain specialist, add `--domain casting`. Repeat the option to combine
batches, for example `--domain casting --domain molding --high-risk`. Domain
names are `cam`, `casting`, `cutting`, `edm`, `gcode`, `machining`, `molding`,
`parameters`, `sheet-metal`, `tooling` and `workholding`. Unknown domains are
refused before creating a worksheet. Rows retain glossary order and the same
columns, candidate provenance and blank review cells.

Rows with blank or whitespace-only `rank`, `term`, `meaning`, `domain`,
`projects` or `risk` are refused before a worksheet is created, including rows
outside the selected batch. The error names `terms-products.tsv`, the product
row number (starting at 1 after the header) and the blank fields. Restore the
English context in that source table, then export again. `confused_with` may
remain empty for terms without a listed sense confusion.

Open the UTF-8 TSV as a tab-separated spreadsheet. Each row carries the English
meaning, product, domain, risk and confused-with terms. `candidate` is the
termbase's preferred translation, accompanied by its source, confidence, origin
and original note. An `agent` candidate has no sourced or native verification.
An empty candidate asks the reviewer to supply one. All reviewer cells start
blank; exporting a sheet does not approve a translation.

Read the English meaning before judging the candidate. Fill `verdict` with
`correct`, `replace` or `unsure`. For `replace`, supply `reviewer_term`.
Use `reviewer_source` for a public reference and page, if available, and
`reviewer_note` to explain the sense or doubt. Keep all other columns intact.
Do not include personal contact details, private paths or copied manual text.

Returned sheets are evidence for a later reviewed change; there is no importer
and they are not consumed by catalog generation or CamCraft export. Do not pass
them to `native_review_fill.py`, which accepts a different, older sheet format.
The exporter writes a local file only. Review the data before sharing it.
