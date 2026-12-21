---
issue: 756
summary: "Product review worksheets preserve candidate provenance and leave approval blank"
---

<!-- provenance: worksheet format decision for Labs' own glossary (#756); our own text. -->
# Product review worksheets

The standard-library exporter `scripts/glossary/product_review.py` writes a
UTF-8, tab-separated file with a header and CSV-style quoting. The columns are
`rank`, `term`, `meaning`, `domain`, `projects`, `risk`, `confused_with`,
`language`, `candidate`, `source`, `confidence`, `origin`, `candidate_note`,
`verdict`, `reviewer_term`, `reviewer_source`, `reviewer_note`.

English senses come from `terms-products.tsv`. Candidates use the existing
termbase preference order, including its source and confidence labels. Missing
candidates remain empty; AI drafts retain their `agent` origin. The optional
high-risk filter selects only `risk=high`. Reviewer fields start empty.

The output is an exchange worksheet, not a new accepted terminology source.
No importer or catalog integration is added. A returned sheet needs review
before any glossary update. Reusing the legacy native-review importer would
lose the product sense and provenance columns, so the formats stay separate.
The command refuses existing output files to protect returned feedback.

No dependencies, translations, source ranking or publishing behavior change.
The worksheet is local; the caller chooses whether and where to share it.
