<!-- provenance: importing human product terminology reviews for CamCraftLabs#756; our own text. -->
# Import a product terminology review

`import_product_review.py` validates a completed product worksheet against the
blank original saved before sharing it. It needs Python 3's standard library.
The worksheet exporter is supplied by PR #868 (`product_review.py`); its
[worksheet guide](https://github.com/mkinney/CamCraftLabs/pull/868) explains how
to obtain one. This importer can be used with those sheets independently.

Have a native speaker or technical translator read the English meaning and
judge the candidate. This command records that person's verdict; it neither
verifies their expertise nor supplies a review. Do not use model-generated
verdicts as native reviews.

The reviewer keeps every column through `candidate_note` intact and fills:

| Column | What to enter |
|---|---|
| `verdict` | `correct`, `replace` or `unsure`; blank leaves the row unreviewed |
| `reviewer_term` | required for `replace`, empty for `correct`; optional for `unsure` |
| `reviewer_source` | a public reference and page, when available |
| `reviewer_note` | the sense, reason or doubt, in the reviewer's own words |

Leave all four cells blank for a row the reviewer has not judged. A partially
completed sheet can omit unreviewed rows. Cells must contain no tabs, line
breaks or NUL characters: the glossary's TSV reader accepts one line per term.
UTF-8 with or without a byte order mark and spreadsheet CSV quoting work.
Keep personal details, private paths and copied manual text out of the sheet.

Validate first, without creating a file:

```sh
python3 -I scripts/glossary/import_product_review.py \
  --original de-product-review.tsv --returned de-returned.tsv \
  --lang de --date 2026-12-20
```

Read the returned terms and notes before accepting them. Then add `--out` to
write a new review file:

```sh
python3 -I scripts/glossary/import_product_review.py \
  --original de-product-review.tsv --returned de-returned.tsv \
  --lang de --date 2026-12-20 --out data/glossary/de-products-review.tsv
python3 -I scripts/glossary/termbase.py lookup gate --lang de
```

The importer checks the original's English metadata against
`terms-products.tsv`, and every fixed returned cell against the original.
Changed meaning, rank, language, candidate or provenance, repeated terms,
unknown verdicts, and incomplete rows are errors. Every source row needs a
nonblank rank, term, meaning, domain, projects and risk, even if the worksheet
omits that term. Whitespace-only values are refused; `confused_with` is optional.
A diagnostic names `terms-products.tsv`, the product row and the blank fields.
Repair the English source and regenerate the worksheet before seeking review.
An all-blank sheet is no review. All rows must validate before any output is
opened. Existing outputs,
including symlinks, are refused. Inputs and agent translations are read only.
An output inside the glossary must be named `<lang>-products-review.tsv`, so
it cannot accidentally become a legacy review consumed by CamCraft proposals.

The new file retains the candidate and its provenance, the verdict, the
reviewer's replacement, reference and full note, and the supplied review date.
`correct` becomes `confirmed`; `replace` becomes `reviewer-term`; `unsure`
stays `unsure`, even when the reviewer suggests a word. Glossary lookup and
export show these rows before the agent draft. An unsure verdict remains
visible as doubt; no lower source hides it.

Review the generated file through a normal PR before committing it. To revise
an existing review, generate a separate output and review its diff before
replacing the older file in that PR. There is no automatic merge or publication,
and no translation catalog is changed. CamCraft's catalog proposal tool does
not read product review files. Actual native reviews and sourced product terms
remain work for CamCraftLabs#756.
