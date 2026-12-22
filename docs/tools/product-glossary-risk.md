# Product review risk values

Export a worksheet for easily confused product terms:

```sh
python3 -I scripts/glossary/product_review.py --lang de --high-risk --out de-risk-review.tsv
```

The English source `data/glossary/terms-products.tsv` uses `high`, `medium`
or `low` in its risk column. Values are case sensitive and have no surrounding
spaces. An unknown value now stops the export with status 1, naming the source,
term and value, before a worksheet is created. Validation includes terms outside
`--domain` and `--high-risk` selections. Previously, a typo such as `hgh` silently
excluded that term from the high-risk worksheet.

Correct the English risk classification after checking the intended sense, then
repeat the command. Input files remain unchanged. Existing output files are
still refused; use a new output filename when a worksheet already exists.
This check validates risk spelling; it cannot establish whether a term's risk
classification or translation is correct. Reviewer verdicts remain blank.
