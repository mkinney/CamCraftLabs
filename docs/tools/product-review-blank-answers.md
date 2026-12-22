# Fresh product terminology worksheets

Export a fresh worksheet with:

```sh
python3 scripts/glossary/product_review.py --lang de --out review-de.tsv
```

The verdict, reviewer term, reviewer source and reviewer note start blank,
including when the input product TSV contains extra columns with these names.
Candidate translations and their provenance remain visible. Fill the reviewer
columns after checking the English meaning and candidate. The exporter refuses
to overwrite an existing worksheet; keep returned reviews separately.
