---
issue: 1148
summary: "the Pages deploy reads the changed files from the two git trees when GitHub cuts the comparison at 300 files, so a site update that many docs commits follow is still deployed; a cut tree or a failed lookup still stops the job"
---

## CamCraftLabs#1148 - The Pages deploy when `main` moved on by 300 files or more

**Decided.** The step "Only the newest commit is deployed" of `labs-site.yml`
still asks GitHub for the comparison of its commit with the head of `main`
(CamCraftLabs#860). When that list is full (300 files) and names no site input,
`scripts/site/site_newer.py` answers `cut`. The step then reads the recursive
git tree of both commits, and the script takes the files that differ: a site
input among them means that a newer run deploys, none means that this run
deploys. A failed lookup, a tree that GitHub cut, or a head that is not ahead
stops the job red, as before: nothing is deployed on a guess.

**Why.** The run for f078d731 stopped with "the comparison lists 300 files".
The merges of the translated docs bring 80 files each and change no site path,
so they start no site run of their own. The run that stopped is then the only
one that could deploy the update. From 7e42fc2c to 268478c2 there are 465
changed files and no site input.

**Dropped.** A `git fetch` and `git diff` in the job: the checkout keeps no
credentials, so it works only while the repository is public. Always reading
the trees: two large answers (1.6 MB each now) for a question that the
comparison answers nearly every time. Treating a full list as "no site input":
that is a guess, and it could put an older build over a newer one.

**Limit.** GitHub cuts a recursive tree at 100,000 entries or 7 MB. At about
6,000 entries and 1.6 MB there is room for about four times the files. After
that the job stops red again and a run by hand deploys.

GitHub's own `paths:` filter of the workflow also reads at most 300 files of a
push. One push of more than 300 files with a site input behind them may start
no run. An older run then answers `newer` and ends green without a deploy,
although no newer run exists. A run by hand on `main` deploys it.

**Cost to change.** One function in `site_newer.py` and three lines of the step.
