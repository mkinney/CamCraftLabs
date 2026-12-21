# Check a completed plugin translation worksheet

Save a blank worksheet from the plugin English catalog exporter (CamCraftLabs
PR #890), then give a copy to the translator. Keep the blank original. Once the
translated copy returns, run:

```sh
python3 -I scripts/plugin-text/check_translation.py \
  --original moldability-fr-blank.tsv --returned moldability-fr.tsv
```

The command reports how many translations have valid structure and exits zero
only when every entry is filled. Use `--allow-partial` to check unfinished work;
at least one translation must be filled. Neither file is modified.

IDs must match the original exactly, although row order can change. English and
the placeholder inventory must stay unchanged. Every filled translation must
preserve placeholder names and occurrence counts: if English uses `{field}`
twice, the translation must also use it twice. Empty, nested or unfinished braces
are refused. TSV quoting supports embedded tabs, quotes and newlines; UTF-8 with
or without a BOM is accepted. Duplicate IDs, malformed rows and empty sheets
are refused.

Choose an original freshly exported from the plugin version being translated.
This checker compares against that file; it does not establish its authenticity
or compare it to Rust source. A successful check establishes worksheet structure
only. Review meaning, glossary terminology, units, commands and other text that
must stay literal separately. It records no native review or approval, imports
no catalog and changes no installed plugin. Keep private translator data out of
public submissions.

Run the tests with:

```sh
python3 -I -m unittest discover -s scripts/plugin-text -v
```
