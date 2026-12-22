# Translation JSON is nested too deeply

The documentation translation tool exits with status 2 when Python's JSON
decoder cannot read the nesting in a translation memory or answer file:

```text
error: a.jsonl line 2: memory JSON is nested too deeply
error: jobs/de/02.answer.json: answer JSON is nested too deeply
```

A memory file contains one flat record per line. An answer file contains a
list of records. In either format, `other_sense` is a list of strings; nested
lists or objects are not translation text. See the [pipeline guide](../../tools/docs-i18n/README.md)
for the record formats.

Restore the named memory line from a known good copy, or correct the named
answer file, then repeat the command. The tool does not repair the input.
For a failed answer import, already stored translations remain intact and
earlier answers in that language's batch are not saved. Languages completed
before the failing language may already have been saved.

This diagnostic reports the decoder's limit, which varies by Python version
and platform. It does not impose a file-size or nesting-depth limit. Shallower
JSON with an incorrect record shape still gets the existing shape diagnostic.
