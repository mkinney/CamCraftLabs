# Product review worksheets require unique English terms

Export a worksheet with:

```sh
python3 scripts/glossary/product_review.py --lang de --out /tmp/product-review-de.tsv
```

If `terms-products.tsv` repeats a `term` key, export fails with
`duplicate product term` and the key, before creating an output file.
Correct the source list so each English term identifies one sense. Review the
English definitions before combining duplicate rows; different senses need
distinct term keys. Domain and risk filters do not bypass this validation.

Candidate translations remain selected by term key. This check prevents two
English definitions from receiving the same candidate in an ambiguous worksheet.
It does not establish the quality of a translation or count as native review.

For CamCraft fold-in, carry this validation and its regression with the glossary
worksheet exporter. No dependency is added.
