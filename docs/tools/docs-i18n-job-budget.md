# Choose a translation job budget

The docs translation planner requires a positive integer for `--words`.
For example, add `--words 1500` to your existing `plan` command to request
jobs of about 1,500 English words. The default is 1,500.

Zero and negative budgets return status 2 with
`--words must be a positive integer` before reading the source or creating
job files. Correct the value and retry with the same jobs directory; the
rejected invocation creates neither jobs nor translation memory.

The budget is approximate: individual segments stay intact, so a segment
larger than the budget still occupies one job. A budget of 1 is valid but
usually creates many small jobs. This check does not estimate model tokens
or translation cost.
