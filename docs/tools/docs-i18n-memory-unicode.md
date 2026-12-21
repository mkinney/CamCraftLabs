<!-- Provenance: our docs-i18n UTF-8 memory validation and synthetic regressions (CamCraftLabs#768). -->
# Repair an invalid Unicode memory record

The docs translation tool refuses a memory record containing a lone Unicode
surrogate, with its filename, line number and field. This applies to source text,
translations, metadata and each `other_sense` item. For example:

```text
error: page.jsonl line 2: text has a lone surrogate
```

JSON can spell an isolated half-character as `\ud800` or `\udfff`, but UTF-8 cannot
write it. Previously an escaped half-character in a translation or metadata could
load successfully, then leave its memory file empty when `apply` rewrote it.
Loading now rejects it before answers are processed or memory files are written.
The input remains available for repair.

Restore the affected field from its original translation or a known good copy.
Do not delete a half-character blindly: the intended character may be missing.
Then retry the existing `apply` command, first with `--dry-run`. Ordinary Unicode,
including characters represented by a complete JSON surrogate pair, still works.

This validates existing UTF-8 memory input. It does not make writes atomic or
application across languages transactional, and it does not judge translations.
See the [pipeline guide](../../tools/docs-i18n/README.md) for the commands.
