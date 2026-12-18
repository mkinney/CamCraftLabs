# Job results

The pinned [Job results issue](https://github.com/mkinney/CamCraftLabs/issues/686)
is the shared feed. Read its newest comments for the last day of work. Search
`needs-owner:` for jobs that need a person. GitHub supplies each comment's time.

Every loop run and one-off job posts once before it ends. From a checkout with
Python 3.10 or newer and an authenticated `gh` CLI:

```sh
python3 -I scripts/jobs/report.py --job loop --result done \
  --key 0123456789abcdef --output https://github.com/mkinney/CamCraftLabs/pull/123
```

This prints a preview. Replace the sample link with the actual output and the
key with a unique run ID (`python3 -c 'import secrets; print(secrets.token_hex(16))'`).
Add `--post` to publish. Keep the key if publication must be retried: the same
key and content returns the existing comment. A conflicting result is refused;
a later attempt needs a new key. Concurrent retries of the same local job must
be serialized by its caller. The Actions reporter serializes its own runs.

`--job` is `loop`, `review`, `one-off` or `workflow`. `--result` is `done`,
`failed` or `blocked`. Repeat `--output` for multiple links. If nothing was made,
link the issue being worked instead; the result still says failed or blocked.
Local-only output must first get a public PR or Actions artifact link if it is
to be shared. An idle loop need not report when it did no work.

For blocked work, add `--needs-owner` with `review`, `decision`, `source-access`,
`desktop` or `access`. Failed work may also name a category. A blocked report
without a category is refused. Details belong in the linked PR or issue; do not
paste logs into the feed.

Only Labs PR, issue, workflow-run and Actions artifact URLs are accepted. There
are no free-text fields for paths, machine names, credentials or personal data.
Do not encode private data in numeric IDs or run keys. Download permissions and
retention still apply to linked artifacts. No logs or artifacts are uploaded by
the reporter. API errors print a generic error rather than GitHub diagnostics.

After merge, `job-results.yml` posts one result for every completed GitHub
Actions workflow (including failed and cancelled runs), with a link to its jobs
and artifacts. It never subscribes to its own completion (including skipped runs). A CI test
keeps the explicit subscription list in sync with the other workflow names. It checks out `main` and
never executes code, names or logs from the completed run. Workflow names and
PR titles are not copied. The workflow uses only `contents: read` and
`issues: write`. Actions runs from before installation are not backfilled.

The feed already exists; its pin is repository metadata, not a deployment.
The script is usable directly from this branch before merge. GitHub Actions
reporting starts when the workflow reaches the default branch. Loop and one-off
reporting is required by [AGENTS.md](../AGENTS.md); external runners that do not
read that file must call the command in their final step. A missing report is
not evidence of success. If reporting fails, keep the run key and retry; the
command exits nonzero and does not claim delivery.
