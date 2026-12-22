# Correcting a feedback issue number

The docs translation `feedback` command reads the JSON exported by
`gh issue view N --json number,body`. Its `number` must be a positive JSON
integer. Zero, negative values, booleans, strings and fractional values are
refused with exit 2, both in preview and with `--accept`, before feedback
changes translation memory.

Export the intended Labs issue again and pass that file with `--issue`.
After checking the preview, use `--accept` only if you have read the proposed
translation and know the language. Accepted feedback keeps the issue number
in the record's model attribution as `feedback CamCraftLabs#N`.

This validates the local file's number; it does not contact GitHub or verify
that the issue exists, belongs to Labs, or was written by a trusted reviewer.
Existing records are unchanged. The tool and tests are in `tools/docs-i18n`.
For CamCraft fold-in, carry the parser guard and regression tests with the
pipeline under CamCraft's rules; repository attribution needs its own review.
