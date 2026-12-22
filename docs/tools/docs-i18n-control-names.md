# Check control and machine names in translated pages

Compare an English Markdown page with its translation:

```sh
python3 tools/docs-i18n/docs_i18n.py check-pair english.md translated.md
```

The command returns 1 if a prose identifier such as `G92`, `AGIE_QN2`
or `PUNCH40` changes letters or occurrence count. For example, changing
G92 to M92 reports `names: lost G92; new M92` even though the digits match.
It returns 0 when all structural checks pass and 2 for an input error.
The regular pipeline's `check` command uses the same page comparison.

Correct the translation memory through `apply` or reviewed `feedback`,
then build and check again. Do not repair only the generated page.

This uses the existing segment check's uppercase-letter plus digit or
underscore identifier rule. It does not check technical meaning or every
possible machine name. Ordinary translated words remain unrestricted;
code spans and link destinations have their own preservation checks.
At CamCraft fold-in, carry the page comparison and CLI regression together.
