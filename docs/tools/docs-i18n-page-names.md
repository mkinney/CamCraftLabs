# Translate pages with Unicode filenames

The documentation translation CLI discovers Markdown pages from the selected
Git commit using literal filenames. Accented names, Japanese names, quotation
marks, tabs and newlines no longer disappear when Git quotes its normal listing.

Use the existing `tools/docs-i18n/docs_i18n.py` plan, apply, build and check
commands documented in [the pipeline guide](../../tools/docs-i18n/README.md).
No new option is needed. Only committed files at `--ref` are read.

If an earlier run omitted a page, run `plan` again with a fresh `--jobs` folder,
answer the newly pending segments, then apply, build and check. Existing memory
can be reused. Shared segments may already be translated. Review the generated
page list as well as the check result; this fix does not validate source coverage
against a separately maintained inventory.

This change covers Markdown discovery only. It does not change link encoding,
output naming, supported Markdown syntax or handling of non-UTF-8 filenames.
No dependencies or stored formats change, so no critical decision file is needed.
