## CamCraftLabs#170 - the owner's 770MX report through the /report path, and its duplicate of the CamCraftLabs#107 row

**Decided.** Keep both rows. The owner's 770MX numbers of CamCraftLabs#107 (1.251, 0.757, 0.371,
0.099 in) went through the `/report` path with `support/report_row.py`: `reportlib` grades them and
writes the form body the `/report` link fills, `intake.accept` makes the row with every rule. The new
row (`report: CamCraftLabs#170`) stands next to the row of CamCraftLabs#107 and does not replace it.
Its notes say it is the part of CamCraftLabs#107 sent again through the `/report` path, "Not a second cut", so no
one counts two cuts. This choice is the agent's, made under the owner's comment that an agent does
this issue's steps
([CamCraftLabs#170 comment](https://github.com/mkinney/CamCraftLabs/issues/170#issuecomment-7581758315));
the person who reviews and merges the pull request accepts it or asks for the other choice.

**Why.** Step 4 of CamCraftLabs#170 asks to keep both rows or record why one replaces the other.
`support.toml` is "the only record" of reports, and each row records one report: the CamCraftLabs#107 row is the
form report with both measurers' readings and the post observations; the CamCraftLabs#170 row is the same part's
first-measurer readings through the four-number path, with the band grade the path computes. Both are
current, both Silver, on the same post hash, so `tier_for` gives Silver with no disagreement (a test pins
it). Taking either out would lose a record the other does not hold. The supportlib rules already accept
two current rows for one post and feature and give the worse tier, so no rule changes.

**Dropped.** The CamCraftLabs#170 row replaces the CamCraftLabs#107 row: it loses the second measurer, the toolpath reasoning
and the post observations. No CamCraftLabs#170 row and the CamCraftLabs#107 row counted as the `/report` run: CamCraftLabs#107 came through
the full form before `/report` existed, so the path the issue names would not have been run. A rule that
refuses a second row for one machine, post and feature: a second real cut of the same part on the same
machine is a fair report, and that rule would refuse it.

**Not done here.** The report went through the path in this pull request, not through a report issue
and the `support-intake` workflow: the label `support-accepted` and the setting that lets Actions open
pull requests are still off (`support/intake_ready.py`), and this run may open no issue. The workflow
path stays as it is for the next report.

**Cost to change.** Low: removing one `[[report]]` block in a pull request; the test that makes the
row again from the file then needs its expected issue changed or removed.
