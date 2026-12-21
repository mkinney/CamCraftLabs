# Glossary TSV input validation

The glossary reader used by `scripts/glossary/termbase.py` checks source rows
before ranking terminology. Run a lookup to read the German source files:

```sh
python3 -I scripts/glossary/termbase.py lookup gate --lang de
```

Every non-comment data row must have exactly as many tab-separated cells as
its header. Empty cells are allowed, including a final empty note. Header
names must be nonblank and unique. Blank lines and lines starting with `#`
are ignored. Diagnostics identify the source filename and physical line for
an invalid header or row. Fix that source and rerun; no source file is written.
An empty or comments-only existing file is invalid. A header-only file has no
rows. Missing optional source files continue to contribute no rows.

This checks table structure only. It does not establish translation accuracy,
source authority, required product fields, or native review. It adds no
translation or approval for #756.
