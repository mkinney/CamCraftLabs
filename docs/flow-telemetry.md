# flow-telemetry: the flow of pull requests, from public GitHub data

`flow-telemetry` reads the public pull request and workflow run data of one
GitHub repository and reports the flow of a date range as Markdown tables:
how long PRs spend in each state, how big the merge-ready queue is, how many
reviews a merged PR gets, and how many minutes `main` is red. `compare` puts
two ranges side by side with the change. It is the measuring tool that the
velocity council asked for
([CamCraftLabs#28](https://github.com/mkinney/CamCraftLabs/issues/28), idea 10
in [council-report.md](velocity/2026-12-06/council-report.md)); the tool is
[CamCraftLabs#118](https://github.com/mkinney/CamCraftLabs/issues/118).
Decisions: [`docs/decisions/118-flow-telemetry.md`](decisions/118-flow-telemetry.md).

**Sample:** [one real week of NeoTech/Camcraft](velocity/flow-telemetry/2026-11-30-week.md)
(2026-11-30 → 2026-12-07) and [that week compared with the week before](velocity/flow-telemetry/2026-11-23-vs-2026-11-30.md).

## Use

```sh
cargo build --release -p flow-telemetry

# one range, read live from GitHub through the gh CLI (read-only):
target/release/flow-telemetry report --repo NeoTech/Camcraft \
    --from 2026-11-30 --to 2026-12-07 --workflow post-merge.yml

# two ranges side by side:
target/release/flow-telemetry compare --repo NeoTech/Camcraft \
    --a 2026-11-23..2026-11-30 --b 2026-11-30..2026-12-07 --workflow post-merge.yml

# read once, then report as often as you like from the saved snapshot:
target/release/flow-telemetry fetch --repo NeoTech/Camcraft --since 2026-11-23 --out snap.json
target/release/flow-telemetry report --input snap.json --from 2026-11-30 --to 2026-12-07
```

The repository is an argument; nothing is built in. Dates are `YYYY-MM-DD`
(midnight UTC) or `YYYY-MM-DDTHH:MM:SSZ`, and the end of a range is exclusive.
`--out <file>` writes the Markdown to a file instead of stdout.
`--label <name>` names the label of the merge-ready queue (default
`merge-ready`). `--workflow <file>` (repeatable; a file name such as
`post-merge.yml` or its path) limits red main to those workflows; without it,
every workflow that runs on the default branch counts. Exit 0 on success, 2 on
a usage or read error. It needs the `gh` CLI, logged in (a token that can read
public repositories is enough).

## The numbers

| Section | Measure | Definition |
|---|---|---|
| Pull requests | opened, merged, closed without merge | PRs whose creation, merge or close (without merge) falls in the range |
| | open at the end of the range | PRs created before the end and not yet merged or closed then |
| Time in each state, per merged PR | draft, ready not merge-ready, merge-ready, opened → merged: median, p90, mean (hours) | Over the PRs merged in the range, each PR's whole life from creation to merge |
| PR-hours in each state | hours and share | Every PR's time in each state that falls inside the range, summed (where the waiting goes) |
| Merge-ready queue | median, p90, mean, min, max | The number of open PRs holding the merge-ready label, weighted by time over the range |
| Reviews per merged PR | total, median, p90, mean, max, PRs with none, by role, by state | Submitted GitHub reviews on the PRs merged in the range; pending reviews do not count |
| Red main | red minutes, share, spells started, failed runs | See below |

**States.** A PR is a *draft* while it is a draft; *merge-ready* while it is
not a draft and holds the merge-ready label; *ready, not merge-ready*
otherwise, until it is merged or closed. The draft history comes from the
ready-for-review and convert-to-draft events: if the first is
ready-for-review, the PR was opened as a draft. A draft that holds the label
counts as a draft. These are the stages of the velocity data report
([data-report.md](velocity/2026-12-06/data/data-report.md), section 1),
measured as time spent in each state.

**Red main.** For each workflow, the colour of the default branch at a time
is the conclusion of the newest run (by creation, so by commit order) that has
finished by then. `main` is red from a failed run's end (`failure`,
`timed_out` or `startup_failure`) until a run created after it finishes
`success`, and red while any counted workflow is red. A late result of an
older commit changes nothing. Cancelled, skipped and neutral runs change
nothing. Only runs of the repository itself count, not a fork's branch with
the same name.

**Percentiles** are nearest-rank: the value at rank ceil(p·n) of the sorted
list, so a median of two values is the lower one. A measure with nothing to
measure (a median of no merged PRs) shows `—`. In `compare`, a role or review
state seen in one range only is 0 in the other.

## No people in the output

The GraphQL and REST queries ask GitHub for no login, name, title or text:
only times, label names, review states and author associations
(`OWNER`, `MEMBER`, `COLLABORATOR`, `CONTRIBUTOR`, ...), which are roles. So
neither a snapshot nor a report can hold a name. A test checks the query text
for `login`, `author`, `actor`, `body`, `title` and `email`; another feeds an
answer that has a login and a review body in it and checks that neither
reaches the snapshot. The data are public PR data of a public repository.

## Checked against the council's numbers

The velocity data report (section 4) measured red `main` from the post-merge
gate of NeoTech/Camcraft, per UTC day. The same days, from the snapshot read
on 2026-12-10, with `--workflow post-merge.yml`:

| Day (UTC) | 11-30 | 12-01 | 12-02 | 12-03 | 12-04 | 12-05 |
|---|---|---|---|---|---|---|
| red h, data report | 18.1 | 7.0 | 7.7 | 2.1 | 1.7 | 1.5 |
| red h, flow-telemetry | 17.5 | 6.8 | 7.7 | 2.1 | 1.7 | 1.5 |
| failed runs, data report | 82 | 9 | 20 | 10 | 1 | 4 |
| failed runs, flow-telemetry | 90 | 9 | 20 | 10 | 1 | 4 |

Four days agree to 0.1 h and every failed-run count but one agrees. The
report's scripts are not published, so the remaining difference on 11-30 and
12-01 cannot be traced; runs re-run after the report was made would explain
it. A first version that ended a spell at any later success, in the order
the runs finished, gave 11.5 h for 12-01 and 11.0 h for 12-02: overlapping
post-merge runs finish out of order. That is why the colour follows the newest
commit.

## Limits

- **Reviews are GitHub reviews only.** A review written as an ordinary PR
  comment is not counted. Part of NeoTech/Camcraft's reviews are such
  comments: the data report counted 2.31 reviews per merged PR in its own
  "counted format" (2026-12-03 to 2026-12-06), this tool 1.4 GitHub reviews
  per merged PR in the sample week. Counting comment reviews would need a
  format rule for each repository, and would mean reading comment text; it is
  left out.
- **The merge-ready label** must exist in the repository; with no PR ever
  holding it, the report says so in its notes and the queue is 0.
- **Workflow runs:** GitHub returns at most 1,000 runs for one filtered query,
  so runs are read one day at a time; a day with more is an error, not a
  silent cut. Runs are read from three days before `--since`, so a red spell
  that started just before is seen.
- **The snapshot** holds every PR updated at or after `--since` plus every PR
  still open. A range that starts before `--since` is refused. A range that
  ends after the snapshot was read counts open states and red spells up to the
  time of reading, and the report says so.
- **The sample week's snapshot** (2.6 MB) is not committed; the command above
  makes it again. GitHub's data can still change (a re-run job, a label set
  later), so a later read can differ a little.
