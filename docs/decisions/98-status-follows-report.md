---
issue: 98
summary: "an accepted report brings its post's row in `status.toml` along (stage, the item `no accepted report from a real control`, date), in the same pull request and by every intake route; what a person wrote in that row stays"
---

## CamCraftLabs#98 - an accepted report brings its status row along

**Decided.** When an intake route writes a report row to `data/support/support.toml`, it also brings the row of that post in `data/support/status.toml` in line, in the same pull request. Only three things change: `stage` (what `statuslib.computed_stage` gives), the item `no accepted report from a real control` in `missing` (taken out when a current report exists), and `last_update`. Items that a person wrote, `open_issues` and `release` stay. When the row already agrees, the file is not touched. The three routes are the `support-intake` workflow, `intake.py --write` and `report_row.py --write`.

**Why.** The status rules refuse a post whose stage does not follow its reports. The intake wrote only the report row, so the first report of any post except Tormach PathPilot gave a pull request with failing tests and no page. The print-only dry run in the [CamCraftLabs#171 decision](171-second-post-choice.md) did not show this, because it wrote nothing and ran no status rule. Writing a made-up LinuxCNC row in a scratch copy did: 12 tests failed.

**Dropped.** Leaving it to the person who accepts the report: the rule gives exactly one right answer, so the hand edit adds work and no judgment; the reviewer still sees the change in the pull request. Computing the stage when the page is built and not storing it: the stored row is the record of CamCraftLabs#40, and its check also catches a change of the software checks.

**Cost to change.** Remove the `status_text` calls in the three routes; the rules stay as they are.
