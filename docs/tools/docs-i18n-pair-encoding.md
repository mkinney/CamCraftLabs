# Repair a local translation comparison input

Run a local comparison with:

```sh
python3 -I tools/docs-i18n/docs_i18n.py check-pair english.md german.md
```

Both Markdown files must be UTF-8. If decoding fails, the command returns
status 2 and names the affected file. It prints no comparison findings and
leaves both inputs untouched. The source is read first; if both files are
invalid, repair it and retry to discover any problem in the translation.

Keep a backup of the named file. Open the original in an editor that knows
its encoding, confirm the text, and save a UTF-8 copy. Do not discard or
replace undecodable bytes blindly: that can change commands, values or links.
Compare the repaired text with the original before using it.

Repeat the command with the repaired files. Status 0 means the pair checks
found no differences they reject; status 1 reports rejected differences;
status 2 means an input or invocation problem. These checks do not establish
translation quality or native review. The tool does not guess encodings or
repair text automatically.

For CamCraft fold-in, carry the CLI reader, regression and this guide with
the documentation translation tooling. No runtime crate or dependency changes.
