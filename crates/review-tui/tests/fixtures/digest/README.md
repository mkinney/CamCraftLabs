# The digest conformance cases (CamCraftLabs#180)

`tests/digest_conformance.rs` runs the review queue's port of the maintainer
digest over these files and compares it with `coor-digest.txt`, the output of
the real `coor digest` over the same files.

| File | What it is |
|---|---|
| `pr-<N>.json` | One pull request as `gh pr view --json <review_card::stored::GH_FIELDS>` prints it |
| `pr-<N>.diff` | Its `gh pr diff`; left out for the cases whose diff is unread (216, 224) |
| `collaborators.json` | `gh api repos/<repo>/collaborators` (one page) |
| `issues.json` | The labels of the linked issues (#901 is left out: it cannot be read) |
| `coor-digest.txt` | `coor digest` of NeoTech/agent-swarm at `3081f9d095b51a8b7b1326ab119bec3fe6c8d40a`, run on 2026-12-10 over these files |

The pull requests, accounts and heads are made up (no real account or PR).
PRs 201 to 229 each pin one rule of the digest: every wait reason, every
condition that holds the `REVIEWED` mark, the maintainer's word (merge, other
decision, old head, template line, another account, a posted digest), drafts,
linked and closing issues, an unread diff and a PR with 100 files. PRs 300 to
333 carry, one each, the 34 real review texts of NeoTech/agent-swarm
`schema/digest-review-cases.json` (copied to `data/digest-review-cases.json`,
Apache-2.0): reviews of real NeoTech/Camcraft PRs, which coor reads as clean,
open, unreadable or not built.

## Recording

`crates/review-tui/scripts/digest-cases/` holds the three tools:
`make_cases.py` writes the case files, `fake_gh.py` answers the GitHub CLI
calls of `coor digest` from them (it fails each call it does not know), and
`record.sh` runs both with a `coor` binary:

```sh
git clone https://github.com/NeoTech/agent-swarm && cd agent-swarm
git checkout 3081f9d095b51a8b7b1326ab119bec3fe6c8d40a
cargo build --release -p coor
bash <labs>/crates/review-tui/scripts/digest-cases/record.sh target/release/coor \
  <labs>/crates/review-tui/tests/fixtures/digest
```

`record.sh` points coor's `COOR_GH` setting at `fake_gh.py`, so nothing goes to
GitHub. The test reads the date of the prefilled `Maintainer:` lines from the
header of `coor-digest.txt`.
