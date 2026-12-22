<!-- Provenance: recovery instructions for our docs feedback reader and replacement-file validation (CamCraftLabs#768). -->
# Recover a feedback input error

The translation feedback command reads the JSON export of a Labs issue:

```sh
gh issue view 900 --repo mkinney/CamCraftLabs --json number,body > 900.json
python3 tools/docs-i18n/docs_i18n.py feedback --repo ../Camcraft --ref COMMIT \
  --path docs/user-guide --memory memory --issue 900.json
```

Replace the issue number, source checkout and pinned commit with your own values.
A malformed export returns status 2 and names the input file. For JSON syntax errors,
it also gives the line and column; for an encoding error, it says the file must be
UTF-8. Export the issue again rather than guessing missing text in a truncated file.
These input errors print no translation preview and change no memory, including
when `--accept` was supplied. Run the command without `--accept` after recovering
the export, read the proposed correction, and accept only after reviewing it.

A readable export still needs the docs feedback form's fields. Successful parsing
does not establish that the suggestion is correct or that a native speaker approved it.

When using `--text FILE` to replace the whole paragraph, save that file as UTF-8.
An invalid encoding returns status 2, names the replacement file and links this
guide. The English and current translation may already have been printed, but no
new text is previewed or stored, even with `--accept`. The replacement file is
left unchanged. Reopen it in the editor using its original encoding and save a
UTF-8 copy; do not remove unknown bytes from the paragraph. Retry with `--text`
pointing to the corrected file and without `--accept`, read the preview, then
accept it only after reviewing the correction.
