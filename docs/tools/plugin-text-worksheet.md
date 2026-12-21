# Translate plugin text

Export the current English panel and command text to a UTF-8 TSV spreadsheet:

```sh
python3 -I scripts/plugin-text/worksheet.py --plugin moldability --out moldability-fr.tsv
python3 -I scripts/plugin-text/worksheet.py --plugin machinability --out machinability-fr.tsv
```

Open it as tab-separated text in a spreadsheet editor. Set the cells to text
when importing. Fill only `translation`; keep `id`, `english` and
`placeholders` unchanged. Existing files (including symlinks) are refused.
Omit `--out` to print the worksheet instead.

Each row contains one current catalog entry. `placeholders` lists the brace
names that must appear in the translation, for example `{field} {reason}`.
Keep command names, parameter names, backtick contents, units and plugin names
as written. Consult `data/glossary` for shop terminology. Save a separate file
for each language; the filename is for the translator and is not a language
selector. Blank translation cells indicate unfinished work, not approval.

The export contains only the plugin's own English catalog, including command
descriptions and errors. Finding text produced by the analysis crates is outside
this worksheet. It records no reviewer identity or approval and imports nothing.
Keep completed worksheets private until their contents have been reviewed for
publication. A developer must integrate translations into the compiled catalogs
and check their IDs and placeholders. The plugins currently select English
until SolidCraft supplies a plugin language; exporting a sheet does not change
the installed plugin's language.

Checks:

```sh
python3 -I -m unittest discover -s scripts/plugin-text -v
```
