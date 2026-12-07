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
  --families lane/families.toml --rules rules --out cards
```

`build` refuses a `--pr-json` whose `headRefOid` is not `--head`: fetch it again if the PR moved. The TUI shows the newest card of each PR by file time; it does not ask GitHub whether that head is still the PR's head, so build a new card after a push.

The card is `cards/pr-<N>/<head>/card.json`, with `diffs/*.diff` beside it. A card that exists for the head is reused (`--force` builds it again). `review-card show <card dir>` prints a summary.

Card fields: `risk` (A: all output byte-identical, refusals may differ; B: a program or golden changed, appeared or disappeared), `outputs` (each file: identical, changed, added or removed, lines added and removed, diff file), `checks` (nc-lint; `cl-check` and `formula-checks` are `not-run` with the reason), `meta` and `reviews` (from GitHub), `pictures` (`text`: block-character before/after plots of each changed program, `plots/*.txt`; `none`: no program changed; real images are not generated yet).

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

## Not done yet

See the PR body of CamCraftLabs#31's pull request: real before/after images (CamCraft's own render) and their inline display in kitty, WezTerm and iTerm2, the queue from the digest data, a recording of a real waiting set, and the terminal cast.
