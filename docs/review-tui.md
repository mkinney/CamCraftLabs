# review-card and review-tui (CamCraftLabs#31)

Evidence cards for the CamCraft maintainer's merge decisions, and a terminal UI over them. Question that a card answers: "does this PR change what the machine does, and is it right?"

## 1. Make the machine outputs of two revisions

CamCraft is read with `git archive` only. Build `camcraft-cli` once for each revision (for example from `git archive <ref>` unpacked in a scratch directory; `cargo run -p camcraft-app --bin camcraft-cli`), then:

```sh
bash crates/review-card/scripts/collect.sh <camcraft-git-dir> origin/main  <cli-of-main>  out/base
bash crates/review-card/scripts/collect.sh <camcraft-git-dir> <pr-head-sha> <cli-of-head> out/head
```

Each output tree has the paths of CamCraft: `examples/catalog/<family>/<case>/<case>.nc` (or `refusal.txt`) and `crates/app/tests/golden/**`.

## 2. Build the card

```sh
gh pr view <N> --repo NeoTech/Camcraft --json title,author,createdAt,labels,headRefOid,reviews,comments,statusCheckRollup > pr-N.json
cargo run --release -p review-card -- build --pr <N> --head <full head sha> --base <main sha> \
  --base-dir out/base --head-dir out/head --pr-json pr-N.json \
  --families lane/families.toml --rules rules [--formula-findings findings.json] --out cards
```

`build` refuses a `--pr-json` whose `headRefOid` is not `--head`: fetch it again if the PR moved. The TUI shows the newest card of each PR by file time; it does not ask GitHub whether that head is still the PR's head, so build a new card after a push.

The card is `cards/pr-<N>/<head>/card.json`, with `diffs/*.diff` beside it. A card that exists for the head is reused (`--force` builds it again). `review-card show <card dir>` prints a summary.

Card fields: `risk` (A: all output byte-identical, refusals may differ; B: a program or golden changed, appeared or disappeared), `outputs` (each file: identical, changed, added or removed, lines added and removed, diff file), `checks` (nc-lint runs; `formula-checks` reports the findings of the camcraft-oracle harness for this head when `--formula-findings` is given, and is `not-run` with the reason when it is not; `cl-check` is `not-run` with the reason), `meta` and `reviews` (from GitHub), `pictures` (`text`: block-character before/after plots of each changed program, `plots/*.txt`; `none`: no program changed; real images are not generated yet).

The formula findings report is written by the camcraft-oracle harness (`harness/run.sh`, with `FORMULA_FINDINGS_JSON=<file>`), which compares CamCraft's own formula functions with the independent `crates/formulas` at the head's code. The card does not build CamCraft itself; `record-set.sh` below runs the harness for each recorded head.

## 3. The TUI

```sh
cargo run --release -p review-tui -- cards
```

| Key | Does |
|---|---|
| `j` `k` | Move in the queue (class A first, then oldest) |
| `/` | Filter by number, title, author or output path |
| `Enter` | The card: risk, outputs, checks, reviews |
| `d` | The NC diff of the changed outputs (`j` `k` scroll) |
| `v` | Toolpath: before/after block-character plot of each changed program, side by side (101 columns); `j`/`k` scroll |
| `s` | Write your words, then confirm: shows the `Maintainer:` line for the exact head |
| `space`, `S` | Mark class A PRs; sign all marked PRs with one confirmation |
| `h` | `held-for-merge` |
| `a` | A question on the PR |
| `q`, `Esc` | Back, quit |

**Dry run only.** Sign, hold and ask record what they would post and print it when the TUI ends. Nothing is sent; there is no code to post. Live posting is enabled only when the maintainer adopts the tool.

## 4. The recorded set and the demo cast (CamCraftLabs#31)

`record-set.sh` records the cards of real PRs that wait for the maintainer's word, in one command:

```sh
bash crates/review-card/scripts/record-set.sh <camcraft-git-dir> <remote> <main-ref> <out-dir> <pr> [<pr>...]
# e.g. the set recorded on 2026-12-08:
bash crates/review-card/scripts/record-set.sh ~/code/Camcraft neotech neotech/main /tmp/rec 6055 6071 5824 5896
```

It builds `camcraft-cli` at `main` and at each head (from `git archive` of a scratch clone; CamCraft itself is only read), posts the catalog and goldens with `collect.sh`, runs the camcraft-oracle harness at each head for the formula findings, reads the PR data with `gh pr view`, and builds the cards into `<out-dir>/cards`. The recorded set is committed as fixtures under `crates/review-tui/tests/fixtures/cards/`; the TUI tests load it, and the demo runs over it.

The demo recording is an asciinema v2 cast of queue → card → `v` (toolpath) → `d` (diff) → `s` (the exact `Maintainer:` line, dry run). Re-record it with:

```sh
cargo build --release -p review-tui
python3 crates/review-tui/scripts/record-demo.py target/release/review-tui \
  crates/review-tui/tests/fixtures/cards crates/review-tui/demo/review-tui.cast
asciinema play crates/review-tui/demo/review-tui.cast
```

The recorder (`record-demo.py`) needs Python 3 only: it runs the TUI in a pseudo-terminal, sends the demo keys and writes the cast. The last lines of a recording are the dry-run log, including the `Maintainer:` line the sign would post.

## Not done yet

CamCraftLabs#135 picks up what is left after this: real before/after images (CamCraft's own render) and their inline display in kitty, WezTerm and iTerm2, cl-check inside the card, the queue from the digest data (NeoTech/agent-swarm#351), and the collaborator check. For the proposal, the block plot is the accepted image.
