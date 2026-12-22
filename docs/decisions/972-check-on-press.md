---
issue: 972
summary: "mold check --machine judges one cavity without its feed system; a short shot is a note"
---

## CamCraftLabs#972 - A part check on a chosen press

**Decided.** `mold check --machine ID` and the page's "Injection press" run
`mold::fit::check` for one cavity of the part, with no feed system and no mold
block, after the part check. The press findings join the report and the score,
each with a mark at the middle of the part. Only injection molding takes a
press; another process, an unknown id or a row that is not a machine is
refused with the list of machines.

The sprue, runner and gate only add volume and projected area. So a shot
above the process's range, a clamp that the press cannot give and a part
larger than the press stay as `fit::check` grades them. A shot below the range
becomes a note here, with a note that `mold make` with the press decides,
because the feed system may bring it into the range. A limit that no source
gives stays a note that says so, as before.

**Why.** The issue asks that `mold check` and the page can pick the new
presses and warn when the part does not fit the shot. Judging a short shot as
"will fail" without the feed system would refuse parts that mold well.

**Dropped.** Estimating a sprue and runner for the check (that is
`mold make`'s layout), and a cavity count on the page.

**Cost to change.** The severity change lives in `crates/mold/src/press.rs`;
a feed estimate would replace the note there. At CamCraft fold-in, the module
goes with `fit.rs` to the tooling crate; no dependency is added.
