# Translation memory: invalid Unicode

The docs translation commands refuse a JSONL memory record containing a lone
surrogate in any text field, including an `other_sense` entry. The error names
the memory file, line and field. No memory file is saved by this refusal.

For example, run the existing status command before using a memory:

```sh
python3 -I tools/docs-i18n/docs_i18n.py status --repo /path/to/CamCraft --ref main --path docs/user-guide --lang de --memory /path/to/memory
```

If it reports `page.jsonl line 1: field text has a lone surrogate`, correct
that record using the original translation or a verified backup, then rerun.
Do not replace missing characters by guessing their meaning. JSON escape pairs
representing complete Unicode characters remain valid.

This loader validation is ready to fold into CamCraft with the docs translation
tool under CamCraft's own review rules. It adds no translations or approvals.
