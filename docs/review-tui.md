# review-card and review-tui (CamCraftLabs#31)

Evidence cards for the CamCraft maintainer's merge decisions, and a terminal UI over them. Question that a card answers: "does this PR change what the machine does, and is it right?"

## 1. Make the machine outputs of two revisions

CamCraft is read with `git archive` only. Build `camcraft-cli` once for each revision (for example from `git archive <ref>` unpacked in a scratch directory; `cargo run -p camcraft-app --bin camcraft-cli`), then post both sides of the card. The base of the card is the merge-base of main and the head, the point the PR branched from, so the card shows the PR's own change to the machine output and not the changes main took after the branch point:

```sh
bash crates/review-card/scripts/collect.sh <scratch-camcraft-clone> <merge-base-sha> <cli-of-merge-base> out/base
bash crates/review-card/scripts/collect.sh <scratch-camcraft-clone> <pr-head-sha>               <cli-of-head>        out/head
```

Each output tree has the paths of CamCraft: `examples/catalog/<family>/<case>/<case>.nc` (or `refusal.txt`) and `crates/app/tests/golden/**`.

## 2. Build the card

```sh
gh pr view <N> --repo NeoTech/Camcraft --json title,author,createdAt,labels,headRefOid,reviews,comments,statusCheckRollup > pr-N.json
gh api repos/NeoTech/Camcraft/collaborators --paginate > collaborators.json   # optional
cargo run --release -p review-card -- build --pr <N> --head <full head sha> --base <merge-base sha> \
  --base-dir out/base --head-dir out/head --pr-json pr-N.json \
  --families lane/families.toml --rules rules/generated \
  [--formula-findings findings.json] [--formula-findings-base base-findings.json] \
  [--collaborators collaborators.json] [--clcheck-report clcheck.json] --out cards
```

A review counts for the head when its first line is the `<!-- pr-reviewer: <head> -->` marker of that exact head. With `--collaborators`, a JSON list of logins (plain strings, or the user objects that `gh api .../collaborators --paginate` prints), it counts only when its author is in the list too: the card sets `reviews.collaborators_checked` to true, marks each review's `collaborator`, and the TUI shows `(by collaborators)` and `[not a collaborator: not counted]`. Without the flag, every marker review of the head counts and the card says `collaborators not checked`. The card does not call GitHub itself. An empty list, or `--collaborators` without `--pr-json`, is an error (CamCraftLabs#179).

`build` refuses a `--pr-json` whose `headRefOid` is not `--head`: fetch it again if the PR moved. The TUI shows the newest card of each PR by file time; it does not ask GitHub whether that head is still the PR's head, so build a new card after a push.

The card is `cards/pr-<N>/<head>/card.json`, with `diffs/*.diff` beside it. A card that exists for the head is reused (`--force` builds it again). `review-card show <card dir>` prints a summary.

Card fields: `risk` (A: all output byte-identical, refusals may differ; B: a program or golden changed, appeared or disappeared), `outputs` (each file: identical, changed, added or removed, lines added and removed, diff file), `checks` (nc-lint runs; `formula-checks` reports the findings of the camcraft-oracle harness for this head when `--formula-findings` is given, and is `not-run` with the reason when it is not; with `--formula-findings-base`, the report of the card's base commit (the merge-base the card's outputs are taken against), each finding is marked `also at the base` when the base carries the same rule and the same CamCraft function with no larger a measured difference, `new at this head` or `worse at this head` otherwise, and only a finding also at the base passes the check; `cl-check` reads the report of `cl-check run --json` when `--clcheck-report` is given, see below, and is `not-run` with the reason when it is not), `meta` and `reviews` (from GitHub), `pictures` (`text`: block-character before/after plots of each changed program, `plots/*.txt`; `none`: no program changed; real images are not generated yet).

The formula findings report is written by the camcraft-oracle harness (`harness/run.sh`, with `FORMULA_FINDINGS_JSON=<file>`), which compares CamCraft's own formula functions with the independent `crates/formulas` at the head's code. The card does not build CamCraft itself; `record-set.sh` below runs the harness for each recorded head and at each card's merge-base, whose report is the baseline the cards mark findings against.

The cl-check report is the JSON file that `cl-check run --json <file>` writes: one entry per case, with the findings of the NC and CL drop-cutter checks and of the CAMotics stock check, and the errors that stopped a check (`crates/cl-check/src/report.rs`, [clcheck-report.md](clcheck-report.md)). The card's `cl-check` is `pass` when every case has no finding and no error, and `fail` otherwise, with one cited line for each finding (`<case>: nc gouge line 2294 [3D Finish Parallel] at X9.710 Y3.338 Z9.318, depth 0.302 mm (3 points)`; the CL check cites the CL move) and one for each error: a check that stopped did not pass. The detail says how many cases ran which check. A file that is not that report, a report with no case, a case with no check and no error, or a finding kind the card does not know is an error, and no card is written (CamCraftLabs#181). Cards recorded before this read back unchanged, with `cl-check` `not-run`.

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
bash crates/review-card/scripts/record-set.sh <scratch-clone> <remote> <main-ref> <out-dir> <pr> [<pr>...]
# e.g. the waiting PRs of the set recorded on 2026-12-08 (#6055 merged that
# day and left the set; the script refuses a PR that is not OPEN):
bash crates/review-card/scripts/record-set.sh <scratch-clone> origin origin/main /tmp/rec 6071 5896
```

`<scratch-clone>` must be a scratch clone of CamCraft in a temp directory: the script fetches `<remote>` into it (it writes objects and `FETCH_HEAD` there) and archives refs out of it; never point it at a checkout with uncommitted work. It checks every PR is still `OPEN`, builds `camcraft-cli` at each head and at its merge-base with `<main-ref>` (from `git archive` of the scratch clone; CamCraft itself is only read), posts the catalog and goldens with `collect.sh`, runs the camcraft-oracle harness at each head and at each head's merge-base for the formula findings (the merge-base report is the baseline the card marks findings against; every run logs to `<out-dir>/work/harness-*.log`), reads the PR data with `gh pr view`, and builds the cards into `<out-dir>/cards`. With `RECORD_CLCHECK_HOST` set (`local`, or the ssh host of the docker host with the cl-check containers of `pilot/clcheck/containers.sh`), it also runs `scripts/clcheck.sh` for each head: the cases of `RECORD_CLCHECK_CASES` (default `pilot/clcheck/cases.toml`) whose posted program differs from the base, or is new, go to `cl-check run --json` with the head's programs (the drop-cutter checks; `CLCHECK_SIM=1` adds the CAMotics stock check, 6 to 16 minutes a case), and the card gets the report. A changed 3D program that no case covers is named in the log, not checked. The containers read the part meshes from their own CamCraft clone, so bring them up at the head's commit, or at one with the same meshes. With no changed program of a case, or when cl-check writes no report, the card keeps `cl-check` `not-run`; the log is `<out-dir>/work/clcheck-*.log`. The script builds and runs code from every recorded head, so run it only in a sandbox. The recorded set is committed as fixtures under `crates/review-tui/tests/fixtures/cards/`; the TUI tests load it, and the demo runs over it.

The demo recording is an asciinema v2 cast of queue → card → `v` (toolpath) → `d` (diff) → `s` (the exact `Maintainer:` line, dry run). Re-record it with:

```sh
cargo build --release -p review-tui
python3 crates/review-tui/scripts/record-demo.py target/release/review-tui \
  crates/review-tui/tests/fixtures/cards crates/review-tui/demo/review-tui.cast
asciinema play crates/review-tui/demo/review-tui.cast
```

The recorder (`record-demo.py`) needs Python 3 only: it runs the TUI in a pseudo-terminal, sends the demo keys and writes the cast. The last lines of a recording are the dry-run log, including the `Maintainer:` line the sign would post.

## Not done yet

CamCraftLabs#135 picks up what is left after this: real before/after images (CamCraft's own render) and their inline display in kitty, WezTerm and iTerm2, and the queue from the digest data (NeoTech/agent-swarm#351). The collaborator check is done (CamCraftLabs#179), and so is cl-check inside the card (CamCraftLabs#181). For the proposal, the block plot is the accepted image.
