# Export the terminology glossary

The termbase CLI joins the shop and product terminology in `data/glossary`,
keeping source and confidence beside each candidate. Product candidates from
agent files remain labelled as agent translations; an export adds no human
approval.

```sh
python3 -I scripts/glossary/termbase.py lookup gate --lang de
python3 -I scripts/glossary/termbase.py export --best --lang de --out de-termbase.tsv
```

Omit `--best` to retain all candidate sources. Repeat `--lang` to select more
languages, or omit it to export all available languages. The output is UTF-8 TSV.
The header includes attribution information; read `data/glossary/README.md`
before publishing it elsewhere.

An export requires a new output path. Existing files, symlinks to files and
dangling symlinks are refused with exit 1, preserving saved terminology and
source files. Choose a different filename for each snapshot. Missing input or
output folders and unreadable files produce a short error and exit 1. An
unknown requested language exits 2.

This command exports the current candidates. Native review and further sourced
reference passes for the product glossary remain work under #756.
