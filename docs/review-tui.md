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
gh pr view <N> --repo NeoTech/Camcraft --json number,title,author,createdAt,labels,headRefOid,isDraft,mergeable,body,files,statusCheckRollup,closingIssuesReferences,reviews,comments > pr-N.json
gh pr diff <N> --repo NeoTech/Camcraft > pr-N.diff
gh api --paginate repos/NeoTech/Camcraft/collaborators > collaborators.json
gh issue view <linked issue> --repo NeoTech/Camcraft --json number,labels --jq '[.]' >> issues-N.json   # once per linked issue
cargo run --release -p review-card -- build --pr <N> --head <full head sha> --base <merge-base sha> \
  --base-dir out/base --head-dir out/head --pr-json pr-N.json \
  [--collaborators collaborators.json] [--pr-diff pr-N.diff --issues issues-N.json] \
  --families lane/families.toml --rules rules/generated \
  [--formula-findings findings.json] [--formula-findings-base base-findings.json] \
  [--clcheck-report clcheck.json] --out cards
```

`--pr-json`, `--pr-diff`, `--collaborators` and `--issues` are also kept beside the card as given (`pr.json`, `pr.diff`, `collaborators.json`, `issues.json`): they are the inputs of the review queue (section 3, CamCraftLabs#180). The `gh pr view` fields are `review_card::stored::GH_FIELDS`; `record-set.sh` asks for the same list. `closingIssuesReferences` needs a recent gh (the same as `coor digest`). The collaborators list needs push access to the repository. The queue reads that file as `coor digest` does: only a user object with `permissions.push` true (or a plain login) is a collaborator there, while the card's own review summary below counts every login in it.

A review counts for the head when its first line is the `<!-- pr-reviewer: <head> -->` marker of that exact head. With `--collaborators`, a JSON list of logins (plain strings, or the user objects that `gh api .../collaborators --paginate` prints), it counts only when its author is in the list too: the card sets `reviews.collaborators_checked` to true, marks each review's `collaborator`, and the TUI shows `(by collaborators)` and `[not a collaborator: not counted]`. Without the flag, every marker review of the head counts and the card says `collaborators not checked`. The card does not call GitHub itself. An empty list, or `--collaborators` without `--pr-json`, is an error (CamCraftLabs#179).

`build` refuses a `--pr-json` whose `headRefOid` is not `--head`: fetch it again if the PR moved. The TUI shows the newest card of each PR by file time; it does not ask GitHub whether that head is still the PR's head, so build a new card after a push.

The card is `cards/pr-<N>/<head>/card.json`, with `diffs/*.diff` beside it. A card that exists for the head is reused (`--force` builds it again). `review-card show <card dir>` prints a summary.

Card fields: `risk` (A: all output byte-identical, refusals may differ; B: a program or golden changed, appeared or disappeared), `outputs` (each file: identical, changed, added or removed, lines added and removed, diff file), `checks` (nc-lint runs; `formula-checks` reports the findings of the camcraft-oracle harness for this head when `--formula-findings` is given, and is `not-run` with the reason when it is not; with `--formula-findings-base`, the report of the card's base commit (the merge-base the card's outputs are taken against), each finding is marked `also at the base` when the base carries the same rule and the same CamCraft function with no larger a measured difference, `new at this head` or `worse at this head` otherwise, and only a finding also at the base passes the check; `cl-check` reads the report of `cl-check run --json` when `--clcheck-report` is given, see below, and is `not-run` with the reason when it is not), `meta` and `reviews` (from GitHub), `pictures` (`image`: block-character before/after plots of each changed program, `plots/*.txt`, then PNG images of the same plots, `plots/*.png`, in the same order (CamCraftLabs#182), then, when the sides were collected with the render, CamCraft's own render of each changed operation, `images/*.png` in before/after pairs, with `notes` on any blank side (CamCraftLabs#183); `text`: the block plots only, as cards before CamCraftLabs#182 have; `none`: no program changed). The `plots/*.png` images are drawn from the posted program like the block plot (XY feed moves, one scale for both sides, 384 x 256 pixels); the `images/*.png` pairs are CamCraft's own render. See "CamCraft's own render" below.

The formula findings report is written by the camcraft-oracle harness (`harness/run.sh`, with `FORMULA_FINDINGS_JSON=<file>`), which compares CamCraft's own formula functions with the independent `crates/formulas` at the head's code. The card does not build CamCraft itself; `record-set.sh` below runs the harness for each recorded head and at each card's merge-base, whose report is the baseline the cards mark findings against.

The cl-check report is the JSON file that `cl-check run --json <file>` writes: one entry per case, with the findings of the NC and CL drop-cutter checks and of the CAMotics stock check, and the errors that stopped a check (`crates/cl-check/src/report.rs`, [clcheck-report.md](clcheck-report.md)). The card's `cl-check` is `pass` when every case has no finding and no error, and `fail` otherwise, with one cited line for each finding (`<case>: nc gouge line 2294 [3D Finish Parallel] at X9.710 Y3.338 Z9.318, depth 0.302 mm (3 points)`; the CL check cites the CL move) and one for each error: a check that stopped did not pass. The detail says how many cases ran which check. A file that is not that report, a report with no case, a case with no check and no error, or a finding kind the card does not know is an error, and no card is written (CamCraftLabs#181). Cards recorded before this read back unchanged, with `cl-check` `not-run`.

## 3. The TUI

```sh
cargo run --release -p review-tui -- cards
cargo run --release -p review-tui -- --rules my-digest.toml cards   # other wait rules
```

**The queue holds the PRs that wait for the maintainer's word** (CamCraftLabs#180), by the rules of `coor digest` (NeoTech/agent-swarm#351, [docs/digest.md](https://github.com/NeoTech/agent-swarm/blob/main/docs/digest.md)), ported in `crates/review-tui/src/digest/`. The rules are the upstream file `schema/digest-camcraft.toml`, copied to `crates/review-tui/data/digest-camcraft.toml`; `--rules` reads another file of the same format. The input is the PR data kept beside each card (section 2); the TUI makes no network call.

- **Waits.** The queue line shows the mark (`REVIEWED` or `wait`), the priority, the counted reviews at the head (`rev 1/2`) and the wait reasons (`P1`, `safety-path`, `safety-word`, `safety (diff not read)`, `maintainer-path`, `outside`, `process`, `needs-maintainer`, `held-for-merge`). The card (`Enter`) starts with the three lines `coor digest` prints for the PR: the mark line, the head line with what holds the mark (`not reviewed: ...`), and the prefilled `Maintainer:` line for the exact head with today's date. `REVIEWED` is not a merge check: it does not read the author's quick gate, the label events or the review level rows (docs/digest.md, "Limits").
- **Leaves.** A PR with no wait reason, a draft, or a PR with the maintainer's merge decision for its head is not in the queue. The queue title counts them.
- **Unread.** A card without `pr.json` or `collaborators.json`, with a `pr.json` of another PR or head, or with a `pr.json` that lacks a field the digest needs, stays in the queue with the mark `unread`; the card says why. The cards of the #31 recorded set are of this kind.
- **In doubt.** As in `coor digest`: a missing `pr.diff` makes the PR `safety (diff not read)`, and a linked issue without labels in `issues.json` counts as `P1`. For a PR with 100 files or more the file names come from the `diff --git` lines of `pr.diff` (coor reads `gh pr diff --name-only`).

The order: class A first (as in CamCraftLabs#31), then the digest order: `REVIEWED` first, then the priority (none last), then the oldest. An unread card sorts as a waiting PR without a priority. `crates/review-tui/tests/digest_conformance.rs` checks the port against the output of the real `coor digest` over the same recorded PR data (see `crates/review-tui/tests/fixtures/digest/README.md`).

| Key | Does |
|---|---|
| `j` `k` | Move in the queue (class A first, then the digest order) |
| `/` | Filter by number, title, author or output path |
| `Enter` | The card: the digest lines, risk, outputs, checks, reviews |
| `d` | The NC diff of the changed outputs (`j` `k` scroll) |
| `v` | Toolpath: before/after picture of each changed program, side by side (101 columns); `j`/`k` scroll. In kitty and WezTerm (kitty graphics protocol) and iTerm2 (inline images), a card with status `image` shows its PNG pair inline, and CamCraft's own render pairs (section 5) inline under the plots; any other terminal, tmux, or a card with status `text` shows the block-character plot and lists the render pairs by name. `REVIEW_TUI_IMAGES=kitty`, `iterm2` or `off` overrides the detection |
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

`<scratch-clone>` must be a scratch clone of CamCraft in a temp directory: the script fetches `<remote>` into it (it writes objects and `FETCH_HEAD` there) and archives refs out of it; never point it at a checkout with uncommitted work. It checks every PR is still `OPEN`, builds `camcraft-cli` at each head and at its merge-base with `<main-ref>` (from `git archive` of the scratch clone; CamCraft itself is only read), posts the catalog and goldens with `collect.sh`, runs the camcraft-oracle harness at each head and at each head's merge-base for the formula findings (the merge-base report is the baseline the card marks findings against; every run logs to `<out-dir>/work/harness-*.log`), reads the PR data with `gh pr view` and the digest inputs (the diff, the collaborators once for the set, the labels of each linked issue), and builds the cards into `<out-dir>/cards`. With `RECORD_CLCHECK_HOST` set (`local`, or the ssh host of the docker host with the cl-check containers of `pilot/clcheck/containers.sh`), it also runs `scripts/clcheck.sh` for each head: the cases of `RECORD_CLCHECK_CASES` (default `pilot/clcheck/cases.toml`) whose posted program differs from the base, or is new, go to `cl-check run --json` with the head's programs (the drop-cutter checks; `CLCHECK_SIM=1` adds the CAMotics stock check, 6 to 16 minutes a case), and the card gets the report. A changed 3D program that no case covers is named in the log, not checked. The containers read the part meshes from their own CamCraft clone, so bring them up at the head's commit, or at one with the same meshes. With no changed program of a case, or when cl-check writes no report, the card keeps `cl-check` `not-run`; the log is `<out-dir>/work/clcheck-*.log`. The script builds and runs code from every recorded head, so run it only in a sandbox. The recorded set is committed as fixtures under `crates/review-tui/tests/fixtures/cards/`; the TUI tests load it, and the demo runs over it.

The demo recording is an asciinema v2 cast of queue → card → `v` (toolpath) → `d` (diff) → `s` (the exact `Maintainer:` line, dry run). Re-record it with:

```sh
cargo build --release -p review-tui
python3 crates/review-tui/scripts/record-demo.py target/release/review-tui \
  crates/review-tui/tests/fixtures/cards crates/review-tui/demo/review-tui.cast
asciinema play crates/review-tui/demo/review-tui.cast
```

The recorder (`record-demo.py`) needs Python 3 only: it runs the TUI in a pseudo-terminal, sends the demo keys and writes the cast. The last lines of a recording are the dry-run log, including the `Maintainer:` line the sign would post.

## 5. CamCraft's own render (CamCraftLabs#183)

`camcraft-cli` has a headless render to PNG: the MCP tool `render_stock` (CamCraft #182), which a job script reaches with `cam.call` (record: [docs/decisions/135-render-images.md](decisions/135-render-images.md)). With `COLLECT_RENDER=1`, `collect.sh` runs `scripts/render.camscript` with the same `camcraft-cli` on every case that posted clean: it loads the `<case>.camproj` the build saved, generates it and renders the simulated stock after each operation (the operations after it deleted, last first), 640 x 480, isometric. The files go to `<out-dir>/renders/<case path>/`: `<i>.op`, `<i>.params` and `<i>.png`, or `<i>.refused` with `render_stock`'s own refusal (turning, posed and rotary programs are refused by name), and `error.txt` when the run stopped. `record-set.sh` sets `COLLECT_RENDER=1` unless `RECORD_RENDER=0`.

`review-card build` reads `renders/` beside each side's outputs on its own. For each changed, added or removed catalog program it pairs the operations by key; an operation whose picture, refusal or `get_job` entry differs, or that is on one side only, gets a pair `images/<case>__<n>-<operation>.before.png` and `.after.png`. A side without a picture is a one-pixel PNG in the render's background colour, and `pictures.notes` says why. The stock after an operation includes every operation before it, so a change in an early operation also pairs the later ones. In kitty, WezTerm and iTerm2 the `v` view shows each pair inline under the plots (CamCraftLabs#135): a title `=== <case>: <n>-<operation>`, then before and after side by side, 48 x 18 cells each (the render's 4:3 shape), with the notes under the last pair; a blank side shows as an empty box in the background colour, and its note says why. As with the plots, a pair is placed only when it fits whole at the current scroll and the view has room for both sides. Without a protocol the view lists the pairs by name under the block plots; open them with an image viewer.

The opt-in test `crates/review-card/tests/render_real.rs` runs the step against a real build (`REVIEW_CARD_RENDER_CLI`, `REVIEW_CARD_RENDER_REPO`, optional `REVIEW_CARD_RENDER_BASE` for a card over two refs); CI has no CamCraft build and skips it.

## Not done yet

The code items of CamCraftLabs#135 are done: the collaborator check (CamCraftLabs#179), the queue from the digest rules (CamCraftLabs#180), cl-check inside the card (CamCraftLabs#181), inline display of the plot PNGs in kitty, WezTerm and iTerm2 (CamCraftLabs#182), CamCraft's own render pairs in the card (CamCraftLabs#183) and their inline display in the view (CamCraftLabs#135). What is left is CamCraftLabs#184: the real-run card set, and a check by eye of the images in the three terminals. The worker run of 2026-12-10 recorded the open CamCraft PRs that could carry the set and found none that can: a card must pass the `accept` of `tests/real_run.rs` - a changed program of a cl-check case, and a real render pair - and `render_stock` refuses the rotary and turning programs, so only a waiting PR whose posted program of `3d/rough-finish` or `3d/rest` changes qualifies. The pick rule and the record are in the README of `crates/review-tui/tests/fixtures/real-run`. The escape bytes are pinned by tests, not yet seen in a real terminal. For the proposal, the block plot is the accepted image.
