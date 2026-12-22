# Recover from deeply nested feedback JSON

The docs translation tool's `feedback` command expects the flat issue export
written by GitHub CLI. If a local export contains arrays or objects nested beyond
the Python JSON parser's limit, the command names the file and returns status 2.
It stops before previewing a suggestion or opening translation memory, including
when `--accept` is present.

Keep the original file for inspection. Export the intended issue to a fresh file:

```sh
gh issue view 900 --repo mkinney/CamCraftLabs --json number,body > 900-fresh.json
```

Replace `900` with the intended issue number. Retry the feedback command from the
[translation tool guide](../../tools/docs-i18n/README.md#feedback-from-a-reader)
with `--issue 900-fresh.json`, first without `--accept`. Check the preview before
accepting it. If GitHub CLI fails, resolve that failure before using the export.

The nesting limit depends on Python's parser and recursion settings. This check
handles a parser nesting failure; it does not impose a file-size limit or repair
arbitrary JSON. An ordinary feedback body can contain brackets as text without
being nested JSON.
