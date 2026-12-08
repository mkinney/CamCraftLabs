# The recorded set (CamCraftLabs#31)

Evidence cards of three real NeoTech/Camcraft PRs that waited for the
maintainer's word, recorded with `crates/review-card/scripts/record-set.sh`
and committed so the TUI tests and the demo cast run without a CamCraft build:

| PR | Why it waited | Risk class |
|---|---|---|
| NeoTech/Camcraft#6071 | `merge-ready`: review clean, the owner's final look | A: all 482 outputs byte-identical |
| NeoTech/Camcraft#5896 | `needs-maintainer` | A: all 477 outputs byte-identical |
| NeoTech/Camcraft#6055 | `merge-ready`: review clean, the owner's final look | A: all 481 outputs byte-identical |

The set was recorded on 2026-12-08 as four PRs. #5824 (`P1`, a posted-G-code
fix) merged into CamCraft main the same day (2026-12-08T15:27Z, main
`f26170c3`), before the fix round re-recorded the set, so it left: a merged PR
is no longer a waiting PR, and its head is now an ancestor of main.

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
`record-set.sh` runs the camcraft-oracle harness on CamCraft main too (at
`de7fdfaebcb71f9739243140fc9f197c8eeb1248`, the main of the re-recording) and
passes its report with `--formula-findings-main`. A finding whose rule main
carries too does not fail the card; only a finding new at a head does.
CamCraft's own known differences from the published stepover formula stay
visible without charging every PR with them.

To re-record (needs a scratch CamCraft clone in a temp directory, cargo, gh):

```sh
bash crates/review-card/scripts/record-set.sh <scratch-clone> origin origin/main \
  <out-dir> 6071 5896 6055
cp -R <out-dir>/cards crates/review-tui/tests/fixtures/
```

The script builds and runs code from every recorded head: run it in a sandbox.
