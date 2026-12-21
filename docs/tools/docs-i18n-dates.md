# Translation provenance dates

For CamCraftLabs#768, `tools/docs-i18n/docs_i18n.py apply` and `feedback`
accept `--date YYYY-MM-DD`. The value must name a real calendar date, for
example `2024-02-29`. If omitted, it defaults to today's local date.

An impossible date, timestamp, week date, compact date or surrounding whitespace
is refused with exit code 2 before reading the source repository, answer files
or translation memory. Correct the command's date and run it again. Rejected
dates do not change the answer files or memory, including for `feedback --accept`.

Dates record when the translation or review happened; the tool does not verify
that claim or prohibit future dates. Existing memory records are unchanged and
are not checked by this command-line validation. No translations or approvals
are created by this change.
