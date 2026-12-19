---
issue: 105
summary: "an accepted support report becomes its row pull request: the `support-intake` workflow (label `support-accepted` or a run by hand) runs `support/intake_pr.py`, which makes the row with `intake.py`, pushes `support-report/<N>` and opens the PR with the job's own token; issue text never reaches a shell; the repository setting that lets Actions open pull requests is the owner's; the owner's real 770MX report sent through that path as the row of CamCraftLabs#170, and the #107 row kept beside it"
---

## CamCraftLabs#105 - an accepted report becomes the row pull request in a workflow, not in the bot

**Chosen.** The `support-intake` workflow (`.github/workflows/support-intake.yml`) runs
`support/intake_pr.py` when a person accepts a support-report issue: the label
`support-accepted`, or a run by hand with the issue number (`older_post` input for a report
on an older post file). The script reads the issue through `gh`, makes the row with
`support/intake.py` (`intake.accept`: every rule checked over the whole file before anything
is written), commits it on the branch `support-report/<N>`, pushes it, opens the pull request
(`Closes #<N>`, the row shown in the body) and links it on the issue. A report that breaks a
rule gets the reasons on the issue and no branch; a branch that already exists is never made
again. The token is the workflow's own `GITHUB_TOKEN`, granted only to this job
(`contents`, `pull-requests`, `issues` write; `permissions: {}` at the top).

**Why.** The issue's second Done-means item is "`/report` with four numbers makes a correct
support row PR". The bot holds no GitHub token by the design of CamCraftLabs#44, so the step
from the filled report to the pull request has to live where a token already is and where a
person's act starts it: a label or a manual run needs triage or write access, so a stranger's
issue alone never makes a branch. The person still accepts each report twice over: the label
(or run), and a second person's review and merge of the row PR. The issue body is untrusted
text: it reaches git and gh only as a file or as one element of an argument list, never
through `${{ }}` or a shell line, and a test pins both (`test_intake_pr.py`: a hostile note
lands in the row verbatim and runs nothing; the workflow text carries no issue field).

**Dropped.** A pull request for every new report issue (`issues: opened`): anyone could make
the workflow push branches, and the acceptance the issue asks for would move to after the
branch exists. A token in the Discord bot: against CamCraftLabs#44. A personal access token or
a GitHub App for the workflow: a secret the repository does not have and that only the owner
can create; `GITHUB_TOKEN` is enough once the repository setting below is on.

**Open (the owner's).** The repository setting "Allow GitHub Actions to create and approve
pull requests" is off (`can_approve_pull_request_reviews: false` on 2026-12-09). While it is
off, the workflow pushes the branch and says on the issue that a person opens the pull request
from it; with it on, the workflow opens it. The label `support-accepted` does not exist yet;
until it does, the run by hand works. A pull request opened with `GITHUB_TOKEN` does not start
the other workflows, so the row PR's body asks the reviewer to close and reopen it once to run
CI. `support/intake_ready.py` reads the workflow state, the label and this setting (GET only)
and prints what is still missing; the label and the setting stay the owner's to change.

**Cost to change.** Low: the trigger is two lines of the workflow, and the script's git and gh
calls go through one runner function that the tests replace.

## CamCraftLabs#105 - the real 770MX report through the /report path

**Chosen (by the agent, on the owner's instruction).** The owner had this step done by an agent
run with no owner action
([#170 comment](https://github.com/mkinney/CamCraftLabs/issues/170#issuecomment-7581758315)).
The owner's 770MX numbers of 2026-12-07 (1.251, 0.757, 0.371, 0.099 in, CamCraftLabs#107) went
through the code of the path: `reportlib` (the same grade and form body as the bot's `/report`,
kept equal by the drift test), then `intake_pr.plan` (which calls `intake.accept`, every rule
checked), for report number 170. The row it made is committed as it came out, in the pull
request that fixes #105. That pull request is the row pull request: a second person reviews
and merges it, as for any report. The row's own notes say that it is the CamCraftLabs#107 part
sent again, not a second part. `support/test_real_report.py` runs the path again and fails if
the committed row differs from its output in any field.

**Both rows stay** (#170 step 4, the duplicate). The #107 row keeps the full readings of two
measurers and the post observations, and the new row is the record that the four-number
path takes a real report. Both are Silver with the same post file, so the page's tier does
not change (no disagreement). The cost is that "accepted reports in all" counts the one cut
twice. The new row's notes say "the same cut, not a second part", so a reader can see this.

**Dropped.** Replacing the #107 row: this would drop the owner's own readings and notes.
Leaving out the row: then the real report would not go through the path, which is the
done-means item. Opening a report issue and starting the workflow with the label: the agent
run was not allowed to open issues or post on them, and the label and the Actions setting are
still missing (`support/intake_ready.py`). So the first workflow run on GitHub will be on a
later report. The workflow's steps around `plan` (branch, push, `gh pr create`, comment) are
covered by `support/test_intake_pr.py` with real git and a fake `gh`.

**Cost to change.** Low: delete the row whose notes end in `report: CamCraftLabs#170`, and
delete `support/test_real_report.py`.
