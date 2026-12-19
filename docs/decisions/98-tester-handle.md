---
issue: 98
summary: "a support row's `tester` is a handle only (one word of letters, digits, `.`, `_`, `-`, at most 39 characters): new row rule `handle`, so a name or street address gets no row through any intake path; a test ties #98 item 3 (handle and current `post_hash`) to the committed rows"
---

## CamCraftLabs#98 - a support row's tester is a handle only

**Decided.** A new row rule `handle` in `support/supportlib.py` (`check_rows`): `tester` must be one word of letters, digits, `.`, `_` or `-`, at most 39 characters. An e-mail address in `tester` still reports only `private-data`. Every path that writes a row (`intake.py`, `report_row.py`, the `support-intake` workflow through `intake_pr.py`) runs `check_rows` first, so a report whose tester is a full name or a street address gets no row. The report form's tester field says the same. The bot's `/report` fills the tester with the Discord `username` (a handle) before the display name `global_name`, which may hold a space. A test ties CamCraftLabs#98 item 3 to the committed rows: each row's tester is a handle and each current row has the current `post_hash` of its post.

**Why.** CamCraftLabs#98 says "each row has a handle only (no e-mail or address)". Until now the rules refused only an e-mail address (CamCraftLabs#39 decision, item 6), so a tester of "Jane Doe, 12 Main Street" passed. A handle has no space; a name or an address does. The 39-character limit is our own choice: long enough for the handles the form asks for (GitHub or Discord), short enough that a sentence does not fit.

**Dropped.** A pattern for street addresses in `notes` (too many forms to match without false alarms; `notes` keeps the e-mail check and the form's own warning). Checking the handle against GitHub or Discord (a network call in a data test, and a handle need not be an account).

**Cost to change.** Low. One pattern in `supportlib.py` and its tests; no row on main changes.
