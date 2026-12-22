# Duplicate fields in translation answers

For #768, the docs translation CLI refuses duplicate fields inside JSON answer
objects. This includes escaped spellings of the same field, such as `text` and
`\u0074ext`. It reports the answer filename and duplicate field with exit code 2.

Use the existing `tools/docs-i18n/docs_i18n.py apply` command. If an answer
contains duplicate `id`, `text` or `other_sense` fields, keep one intended value
for each field and run apply again. The tool does not choose the last value.
The answer file stays untouched. Fields may appear in each separate answer row.

This check runs when each answer file is loaded, before any row in that file
is stored. It does not make applying multiple files transactional.

Answer rows also refuse unknown fields. Only `id`, `text` and optional
`other_sense` are supported; for example, correct `other_senses` to
`other_sense`. The error gives the filename, row number and unknown field names
and exits with code 2. Remove unsupported metadata before retrying; the tool
never records it. Field order and omission of `other_sense` remain valid.
