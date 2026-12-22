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
