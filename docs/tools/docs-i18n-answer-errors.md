# Finding a malformed translation answer

For CamCraftLabs#768, `apply` now names the answer file when its JSON cannot
be read. A JSON syntax error includes its line and column; invalid UTF-8
names the file and its required encoding. Both return status 2.

Run the existing pipeline command with your job directory:

```sh
python3 -I tools/docs-i18n/docs_i18n.py apply --repo /path/to/camcraft \
  --ref HEAD --path docs/user-guide --lang de --memory /tmp/docs-memory \
  --jobs /tmp/docs-jobs --model translator
```

For example, an unquoted field at the start of the second line reports
`01.answer.json: invalid answer JSON at line 2 column 2`, with the complete
path before the message. Open that file, correct the syntax, and run the
same command again. Save the file as UTF-8 if the encoding diagnostic appears.
The tool leaves the answer bytes alone.

The current language's memory is saved only after its answer files have been
read. Earlier languages in a multi-language invocation may already be saved;
this adds no transaction across languages. No translation, glossary approval,
or native review is supplied by this change.

Fold-in: carry the reader diagnostics and CLI regression into CamCraft's docs
translation tooling when its maintainer accepts the pipeline. No dependency
or answer format changes.
