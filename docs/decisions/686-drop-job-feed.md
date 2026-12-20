# 686: drop the job results feed

**Chosen:** remove the job results feed: the `job-results.yml` workflow, `scripts/jobs/report.py` and its tests, `docs/job-results.md`, and the lines in AGENTS.md and README.md that pointed jobs at issue #686. The issue is closed.

**Why:** the feed reached 1,142 comments and was not read. Job results reach the owner directly, and a job that needs a person says so there. A comment per job run is the audit-only output the "produce, then report" rule asks us to avoid.

**Dropped:** keeping the workflow for failed runs only. Failed workflow runs already show on the Actions page and in GitHub's own notifications.

**Kept:** `docs/decisions/631-job-results.md` stays as the record of why the feed was built.
