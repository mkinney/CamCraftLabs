# Language selectors for docs translation

The `status`, `plan`, `apply`, `build` and `check` commands require each
`--lang` value to contain ASCII letters, optionally separated by single
hyphens: for example `de`, `zh-CN`, `pt-BR` or `sr-Latn`.
An empty value, spaces, underscores or empty hyphen-separated parts return
status 2 before source access or output writes. Every repeated option is
validated before processing any language.

If a command fails this check, correct its `--lang` arguments and rerun it:

```sh
python3 -I tools/docs-i18n/docs_i18n.py status \
  --repo CAMCRAFT_CHECKOUT --ref COMMIT --path docs/user-guide \
  --memory translation-memory --lang de --lang zh-CN
```

Spelling and case are preserved. This is the same syntax already used by
the feedback command, not a complete BCP 47 validator or a check that the
selected language has a glossary, app catalogue or reviewed translation.
Existing files made by older invocations are not moved or repaired.
