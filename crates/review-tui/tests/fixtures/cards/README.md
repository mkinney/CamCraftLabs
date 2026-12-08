# The recorded set (CamCraftLabs#31)

Evidence cards of four real NeoTech/Camcraft PRs that waited for the
maintainer's word on 2026-12-08, recorded with
`crates/review-card/scripts/record-set.sh` and committed so the TUI tests and
the demo cast run without a CamCraft build:

| PR | Why it waited | Risk class |
|---|---|---|
| NeoTech/Camcraft#6071 | `merge-ready`: review clean, the owner's final look | A: all 482 outputs byte-identical |
| NeoTech/Camcraft#5824 | `P1`: a posted-G-code fix, which merges only with the maintainer's word | B: goldens changed/removed |
| NeoTech/Camcraft#5896 | `needs-maintainer` | B: goldens changed/removed |
| NeoTech/Camcraft#6055 | `merge-ready` | B: a golden removed |

Each card is `pr-<N>/<full head sha>/card.json`, with `diffs/` and `plots/`
beside it. The base of every card is CamCraft `main` at the recording time,
`aed4e47c425cba8a99091c24565825b9e7ddee7c`; a head branched from an older
main shows those changes too, which is why the older PRs carry golden diffs
that the PR itself did not write.

The `formula-checks` entry fails on every card with the same two findings
(`FORMULA-SCALLOP-STEPOVER`, `FORMULA-SCALLOP-CUSP`): the camcraft-oracle
harness on CamCraft `main` reports the same two, with the same measured
values, so they are CamCraft's own known differences from the published
stepover formula, not anything these PRs changed.

To re-record (needs a CamCraft clone, cargo, gh):

```sh
bash crates/review-card/scripts/record-set.sh <camcraft-git-dir> <remote> \
  <main-ref> <out-dir> 6055 6071 5824 5896
cp -R <out-dir>/cards crates/review-tui/tests/fixtures/
```
