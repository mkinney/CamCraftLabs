# Translation answers with line breaks

The docs translation pipeline refuses carriage returns and line feeds inside a
translated segment. A JSON answer containing `\r`, `\n` or `\r\n` receives the
`line break or space at an end` diagnostic from `apply`. Keep each translated
segment on one line; paragraph and list structure comes from the English page.

Use the existing commands in [the pipeline guide](../../tools/docs-i18n/README.md).
A refused answer is not stored. Other valid answers in the same batch can still
be accepted. Correct the refused answer and run `apply` again before building.
