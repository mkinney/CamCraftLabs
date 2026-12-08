# The recorded set (CamCraftLabs#31)

Evidence cards of three real NeoTech/Camcraft PRs that waited for the
maintainer's word, recorded with `crates/review-card/scripts/record-set.sh`
and committed so the TUI tests and the demo cast run without a CamCraft build:

| PR | Why it waited | Risk class |
|---|---|---|
| NeoTech/Camcraft#6071 | `merge-ready`: review clean, the owner's final look | A: all 482 outputs byte-identical |
| NeoTech/Camcraft#5896 | `needs-maintainer` | A: all 477 outputs byte-identical |
| NeoTech/Camcraft#6055 | `merge-ready`: review clean, the owner's final look; merged 2026-12-08T16:14:56Z, see below | A: all 481 outputs byte-identical |

The set was recorded on 2026-12-08 as four PRs. #5824 (`P1`, a posted-G-code
fix) merged into CamCraft main the same day (2026-12-08T15:27Z, main
`f26170c3`), before the fix round re-recorded the set, so it left: a merged PR
is no longer a waiting PR, and its head is now an ancestor of main. #6055
merged the same day too (2026-12-08T16:14:56Z): the re-recording's formula
baseline (main `de7fdfae`, below) already contains #6055's head, so the
baseline ran after the merge, and the script of that run did not check the PR
state, so #6055 stayed in the set. The set is kept as the snapshot of that
recording run: a card shows what its head changed against its own branch
point, which a merge does not change. #6071 and #5896 were still open at this
fix round (2026-12-08). `record-set.sh` now refuses a PR whose state is not
`OPEN`, so a new recording takes the waiting PRs only.

Each card is `pr-<N>/<full head sha>/card.json`. The base of every card is the
merge-base of CamCraft `main` and the PR head, the point the PR branched from;
`record-set.sh` computes it with `git merge-base`. A card therefore shows the
PR's own change to the machine output, not the changes main took after the
branch point. The first recording used main itself as the base, and three of
its four cards showed machine-output changes the PRs did not make (the review
B1); the merge-base rule is the fix, pinned by a test in
`crates/review-card/tests/collect.rs` and by the cards themselves: #5896 is a
docs-only PR, and its card is class A. The merge-base of each card:

| PR | merge-base |
|---|---|
| #6071 | `133be8544727de6ca6efd7e42592f781fac7ad4c` |
| #5896 | `bd4890b60b1e797a082f8aaac455b40681c7a836` |
| #6055 | `037cee1282ff430f5c4a28163faa6464e2041b8a` |

The `formula-checks` entry passes on every card and lists the two findings
(`FORMULA-SCALLOP-STEPOVER`, `FORMULA-SCALLOP-CUSP`) marked `also on main`:
the re-recording ran the camcraft-oracle harness on CamCraft main once, at
`de7fdfaebcb71f9739243140fc9f197c8eeb1248` — the main of that run, and the
baseline sha of these committed cards — and passed its report with
`--formula-findings-main`; a finding whose rule main carried too did not fail
the card. CamCraft's own known differences from the published stepover formula
stay visible without charging every PR with them.

The script has since changed (review S1/B1 of the second fix round): it now
runs the harness at each card's own merge-base — the same commit the card's
outputs are taken against, not the remote tip of `main`, which can be a
different commit — and passes that report with `--formula-findings-base`. A
finding is marked `also at the base` only when the base carries the same rule
and the same CamCraft function with no larger a measured difference; `new at
this head` or `worse at this head` fails the card. The committed cards keep
the wording of the script that recorded them; a new recording's baseline sha
is the merge-base in the table, which the card's `base` field carries.

To re-record (needs a scratch CamCraft clone in a temp directory, cargo, gh):

```sh
bash crates/review-card/scripts/record-set.sh <scratch-clone> origin origin/main \
  <out-dir> 6071 5896
cp -R <out-dir>/cards crates/review-tui/tests/fixtures/
```

(#6055 is not in the command: it merged, and the script now refuses a PR
whose state is not `OPEN`.) The script builds and runs code from every
recorded head: run it in a sandbox.
