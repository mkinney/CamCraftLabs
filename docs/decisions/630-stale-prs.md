---
issue: 630
summary: "a daily workflow comments on conflicting pull requests and labels stale ones; it never merges `main` into a branch, because that voids reviews and starts no CI"
---

## CamCraftLabs#630 - conflicting and stale pull requests are flagged, not updated

**Decided.** A daily workflow (`.github/workflows/stale-prs.yml`, code of `main` only) keeps one comment on each open pull request that conflicts with `main` or is stale, and the label `stale` on each stale one. Stale: open more than 3 days, or no commit, comment or review for 2 days. The comment names the conflicting files, the red checks, `needs-owner` or draft. It is edited in place, so it does not notify again. It pushes nothing and runs no code of a pull request. Conflicts are found with the attributes of an empty tree (`git --attr-source`), so the `merge=union` of `.gitattributes`, which GitHub's merge does not use, hides none.

**Why.** The issue's aim is that no conflicting pull request waits unseen. A workflow needs no running box and uses only the job's token.

**Dropped.** The daily merge of `main` into each branch, which the issue proposed. It moves the head, so a review of the old head no longer counts for the merge, and a push made with the job token starts no CI, so the new head has no checks. "Waiting on review" is not read from comment text: verdicts have no fixed form, so the comment says "a review or a merge".

**Cost to change.** Adding the merge needs a token whose pushes start CI and a rule for reviews of an older head. Ages are two constants in `scripts/prs/stale.py`.
