# The real-run set (CamCraftLabs#184)

Evidence cards of real waiting NeoTech/Camcraft PRs, recorded with the
render step (CamCraftLabs#183) and the cl-check step (CamCraftLabs#181) on.
They show the two items of CamCraftLabs#135 working on real pull requests:
"real images" and "cl-check runs in the card".

This folder is kept apart from the recorded set of CamCraftLabs#31
(`../cards`): those tests pin exactly its three cards, so the #31 set stays
as it is and the new cards go here.

`tests/real_run.rs` holds every card here to what the two items need:

- CamCraft's own render pairs (`images/*.png`) are beside the card, they are
  PNG files, and at least one is a picture, not the blank stand-in;
- `v` places inline images for the kitty protocol (kitty, WezTerm) and for
  the iTerm2 protocol - the plot PNGs and CamCraft's own render pairs - and
  shows the block plot when the terminal has none;
- the `cl-check` entry ran (pass or fail) and at least one case ran a check:
  not `not-run`, and not a report in which every case stopped with an error.

The set holds its first card (NeoTech/Camcraft#6490, recorded in the 2026-12-11
third pass), and `tests/real_run.rs` holds every card here to what the two
items need. The look in the three terminals is not something a test can see:
the table at the end records it.

## Recording

The run builds and runs code from each PR head, and the cl-check containers
need a docker host: run it in a sandbox.

### In one command

```sh
bash crates/review-tui/scripts/record-real-run.sh <ssh-host or -> <scratch-clone> <out-dir> <pr>...
```

It does steps 2 to 4 and 6 below for each PR: it checks that the PR is OPEN,
brings the containers up at its head, records its card with
`RECORD_CLCHECK_HOST` set, and takes the containers down again. Then it copies
the cards here and runs the test. It stops before it starts anything when
containers named `labs-clcheck-ocl` or `labs-clcheck-cam` are already on the
docker host (another run), and it always takes down the containers it
started, also when a step fails. A PR whose log has no
`cl-check report written` stops the run, and so does a PR whose card is not
at the head the containers came up at (pushed during the run). It copies only
this run's cards (`pr-N/<head>`), never an earlier run's card left in
`<out-dir>`, and runs the test with `REAL_RUN_REQUIRE_CARDS=1`, so an empty
set fails. A card already here at the same head is replaced, not merged into,
and `<out-dir>/cards/pr-N` is removed before PR N is recorded.

When another run's `labs-clcheck-*` set is on the docker host, give this run
a set of its own instead of waiting:

```sh
REAL_RUN_SUFFIX=-r184 bash crates/review-tui/scripts/record-real-run.sh - <scratch-clone> <out-dir> 6381
```

The containers and the volume then end in `-r184`, the run writes a copy of
the cases file that names them (`<out-dir>/work/cases-r184.toml`) and points
`RECORD_CLCHECK_CASES` at it, and `down` removes only that set. The suffix
may have only a to z, 0 to 9 and `-`.

Steps 1 and 5 and the commit stay with you; for step 5, look at the
copied cards: `review-tui crates/review-tui/tests/fixtures/real-run`. A session
that runs it needs permission for that one command (it calls docker, gh, cargo
and record-set.sh).

### Step by step

1. Pick a waiting PR - OPEN, not a draft, and not sent back (a draft or a
   `needs-rework` PR waits for its writer, not the maintainer) - whose posted program of
   `3d/rough-finish` or `3d/rest` changes at the head. Both card items must
   work on one card, and `tests/real_run.rs` `accept` holds every committed
   card to both: the cl-check entry ran (a cl-check case whose posted
   program changed), and at least one render pair is a picture, not the
   blank stand-in. `multiaxis/wrapped` and `multiaxis/indexed` are cl-check
   cases, but their programs are rotary or posed: `render_stock` refuses
   them by name, so a PR that changes only those keeps every pair blank and
   the test refuses the card. The change must move the simulated stock, not
   only the posted text: the renders are simulated from the case's CL
   stream, so a post-only change (a `.cps` word the CL stream does not
   carry) leaves every render byte-identical at head and base, the card
   carries no `images/` pair, and `accept` refuses it - NeoTech/Camcraft#6510
   showed this shape in the third pass below. See "What the 2026-12-10
   worker run found" and "What the 2026-12-11 third pass found" below.
   Check that a PR is still OPEN before you record it; the head must not
   move during the run (`record-real-run.sh` stops when it does).
2. Start the containers at the head commit of the PR (the cases read their
   part meshes from the containers' own CamCraft clone):

   ```sh
   pilot/clcheck/containers.sh up <ssh-host or -> <head-commit>
   ```

3. Record into a scratch folder, with the cl-check step on (the render step
   is on by default):

   ```sh
   RECORD_CLCHECK_HOST=<ssh-host or local> \
     bash crates/review-card/scripts/record-set.sh <scratch-clone> origin origin/main <out-dir> <pr>...
   ```

   Each PR must log `cl-check report written`; `cl-check did not run` means
   the card keeps cl-check `not-run`, and the test above refuses it.
4. Stop the containers: `pilot/clcheck/containers.sh down <ssh-host or ->`.
5. Look at the cards in each terminal: `review-tui <out-dir>/cards`, press
   `v` on each card. In kitty, WezTerm and iTerm2 the before and after
   toolpath plots (`plots/*.png`) and CamCraft's render pairs
   (`images/*.png`) show as inline images under them; in a terminal without
   a protocol (for example `REVIEW_TUI_IMAGES=off`, or inside tmux) the
   block plot shows, with the render pairs listed by name under it
   ("CamCraft render, stock after each changed operation"), to open with an
   image viewer.
6. Copy the cards here and run the test:

   ```sh
   mkdir -p crates/review-tui/tests/fixtures/real-run/pr-<N>
   cp -R <out-dir>/cards/pr-<N>/<head> crates/review-tui/tests/fixtures/real-run/pr-<N>/
   REAL_RUN_REQUIRE_CARDS=1 cargo test -p review-tui --test real_run -- --nocapture
   ```

   The `mkdir` matters: without `pr-<N>` there, `cp` makes `pr-<N>` the
   copy itself, the card lands at `pr-<N>/card.json`, and `review-tui` skips
   it (it reads `pr-*/<head>/card.json`). Copy only the cards of this run (a
   fresh `<out-dir>` is simplest).
   Commit only `card.json`, its diffs and its `plots/` and `images/` PNGs;
   nothing of `<out-dir>/work`. With `REAL_RUN_REQUIRE_CARDS=1` the test fails
   when the folder has no card; `--nocapture` shows how many it accepted.

Several runs on one docker host: the container names are fixed in
`containers.sh` and in the `[harness]` table of `cases.toml`. To see whether
another run is up: `docker ps -a --filter name=labs-clcheck`. If it is, wait
for it, or give this run its own set: `REAL_RUN_SUFFIX` above, or by hand
`CLCHECK_SUFFIX=<s> pilot/clcheck/containers.sh up|down ...` (containers and
volume end in `<s>`) with a copy of `cases.toml` whose `[harness]` names
`labs-clcheck-ocl<s>` and `labs-clcheck-cam<s>` in `RECORD_CLCHECK_CASES`.

### What the 2026-12-10 worker run found

The worker run of CamCraftLabs#184 (labs-q184-qwen4, on a docker sandbox)
recorded the open CamCraft PRs that could carry the set, with this
repository's own scripts; the full record is the issue comment of that run.
The pick rule above came out of it:

- **NeoTech/Camcraft#6381**, the PR this README then named, recorded end to
  end: its head changed only `multiaxis/wrapped` among the cl-check cases
  (the `3d/rest` and `3d/rough-finish` camproj stamps changed, their posted
  programs did not). Every render of `wrapped` is `render_stock`'s own
  refusal (a rotary program turns the part under a posed tool), so every
  pair is the blank stand-in and the acceptance test refuses the card; the
  cl-check selection would have run the case.
- **NeoTech/Camcraft#6490** recorded end to end: it commits a new
  `3d/rest/rest.nc`, but its own head re-posts the program main posts. The
  collected outputs are identical and the card keeps cl-check not-run: a
  committed catalog file is not proof of a changed program; only the
  collected outputs decide.
- **NeoTech/Camcraft#6156** recorded end to end (the sibling of #6381, the
  same 3D changes on a sibling base): no posted program changes.
- **NeoTech/Camcraft#6451** and **#6444** probed with the collect step only
  (the cli at head and base, the catalog posted without renders): no posted
  program changes at either head.
- **NeoTech/Camcraft#6510** - of that scan, the open PR whose committed
  catalog changes reach `3d/rest`, `3d/rough-finish` and
  `multiaxis/indexed` and that was neither recorded nor probed - is
  `needs-rework` with an evidence-backed blocker, and the merger's answer
  of 2026-12-11
  (<https://github.com/NeoTech/Camcraft/pull/6510#issuecomment-7607160102>)
  kept it there: at the time of this record it waited for its writer, not
  the maintainer, so it was not part of this set. **Since then:** later on
  2026-12-11 its writer's fix `d0d55be` got a clean review, and the label
  went from `needs-rework` to `clean-head`
  (<https://github.com/NeoTech/Camcraft/pull/6510#issuecomment-7612569925>).
  So #6510 is now a waiting PR under the pick rule. It has been neither
  recorded nor probed, and it is the first candidate for the next run.
  (The second pass below found two older PRs that also commit regenerated
  programs for those families; both were probed.)

A PR can also change a posted program through code alone, without touching
a catalog file; the collected outputs show that too, so a file list alone
rules neither a PR in nor out. The G-code compensation PRs cannot reach
these programs (the cases post no G41/G42), and the new-control and AGIE
posts do not write the VMC 3-AXIS programs the cases post.

### What the 2026-12-11 second pass found

The first pass scanned the 100 most recently created open CamCraft PRs and
missed 57 older open ones; the correction is in the issue comment. The
second pass (2026-12-11, CamCraft main `b684513`) scanned all 156 open PRs
by changed files and probed every candidate that commits a regenerated
catalog program or changes the cases' finishing or posting path:

- **NeoTech/Camcraft#5947** probed (head `b26d5aaaf05c`, base
  `d1ba0ecb7b99`): it commits a `3d/rest/rest.nc` that differs from its
  base (1143 lines), but its own head re-posts the program main posts - the
  head-collected rest.nc is byte-identical to main's committed one - and
  the rest.nc it commits is not the one its own head posts through the
  catalog's build.camscript. No output difference head vs base; a card
  would keep cl-check not-run. **NeoTech/Camcraft#6046** has the same
  profile for `3d/rough-finish` (head `54615eb59429`, base `103e8ecb`, 377
  committed .nc lines). A committed catalog program is not proof of a
  changed posted program - only the collected outputs decide, in either
  direction.
- **NeoTech/Camcraft#5460** (Waterline for flat end mills and bull-noses)
  and **#5728** (a waterline rides the wall and the chamfered mouth)
  probed: no output differences. The case's Waterline tool is BN-0600, a
  ball nose, which #5460 leaves untouched ("its arm is untouched");
  #5728's new opening law gives the case's model no ring to ride in this
  case.
- **NeoTech/Camcraft#6431** (setup-free work offset, post-mismatch
  warnings) probed: no output difference.
- **NeoTech/Camcraft#6184** - marked ready since the first pass - changes
  only `2d/adaptive-pocket`'s program (no cl-check case); its `3d/rest` and
  `3d/rough-finish` changes are camproj stamps. **NeoTech/Camcraft#5913**
  changes only the camproj stamps of `multiaxis/five-axis` and
  `multiaxis/wrapped`; a changed `wrapped` program could not carry a card
  anyway (render_stock refuses rotary programs by name).
- **NeoTech/Camcraft#5629** and **#5646**: their `haas.cps` changes sit
  behind options that default off (`probeArmedMoves`, `probeLinkSections`,
  `coldStart`, `toolChangeXY`); no file under `examples/catalog` enables
  any of them. **NeoTech/Camcraft#6409**: its `haas.cps` change adds
  tool-tip comment parameters that fire only for tools carrying them; the
  catalog's solid end mills carry none.
- **NeoTech/Camcraft#6425**, **#6430**, **#6429**, **#6435**: new lathe or
  mill posts; the shared changes are registration wiring - the cases post
  through `haas.cps`, untouched. **NeoTech/Camcraft#6283**: trunnion
  joint-mode code; the VMC 3-AXIS cases have no trunnion.
- **NeoTech/Camcraft#6415**, **#6313**, **#6072**: additive tool families;
  the catalog's tools are untouched. **NeoTech/Camcraft#6328**: the same
  fold computed lazily, plus comments. **NeoTech/Camcraft#6355**: tests
  only. **NeoTech/Camcraft#5514**: an opt-in per-operation override whose
  fallback is the old `posted_rpm`; no committed camproj states one.
  **NeoTech/Camcraft#6011**: the save/reopen path; the collection path
  regenerates the operations live. **NeoTech/Camcraft#5118**: a floor
  allowance for the 2D Pocket, Contour and Face kinds; the cases' 3D Pocket
  is another kind. **NeoTech/Camcraft#6434** and **#6309**: G41/G42
  compensation - no committed case posts G41 or G42 (checked).
- The reporting tier (#6165, #6258, #6426, #6358, #6295, #5812, #5830)
  changes what is shown about a post - status words, warning grouping, the
  post store, MCP - not the program; the cases post clean, so none of those
  paths changes their bytes. The rest of the open PRs are 2D, turning, EDM,
  waterjet, plasma, sheet, UI, i18n, docs or process work, or multiaxis
  rotary/Deburr changes that can only move the rotary or posed programs
  whose renders render_stock refuses - no card such a PR could carry passes
  `accept`.
- The full inventory - all 156 open PRs, every one accounted for - is in
  the issue comment of that pass.

### What the 2026-12-11 third pass found

The third pass (2026-12-11, labs-q184-qwen4) recorded the candidate the
second pass left and committed the set's first card:

- **NeoTech/Camcraft#6510** recorded end to end (head `d0d55be4b36`, base
  `103e8ecb568`; the run's own container set, `REAL_RUN_SUFFIX=-q184`,
  local docker): 42 programs change at the head - the fanuc G43-Z word its
  `fanuc.cps` fix writes - among them `3d/rest` (+2 -4) and
  `3d/rough-finish` (+2521 -2524). The cl-check entry ran (3 cases:
  `3d/rough-finish` and `3d/rest` clean, `multiaxis/indexed` carries the 70
  known final-pass wall-contact findings; 0 errors); nc-lint and the
  formula checks pass. But the change is post text only: the renders are
  simulated from the case's CL stream, which the post word does not move,
  so every render is byte-identical at head and base, the card carries no
  `images/` pair, and `accept` refuses it ("no CamCraft render pair
  (images/)"). The card is not committed. The lesson, now in the pick rule
  above: a post-only change can never carry a card - the change must move
  the simulated stock.
- **NeoTech/Camcraft#6490** recorded end to end (head `d58c37aac0e`, base
  `4c18aaf3865`): its head moved since the first pass - the writer added
  the 3D Pocket descent fix and regenerated `3d/rest`, a real geometry
  change - so the first pass's stale-artifact finding no longer holds at
  this head. 485 outputs, 484 identical, 1 changed:
  `examples/catalog/3d/rest/rest.nc` (+34 -28). One render pair is a real
  picture (`01-3D_Pocket_D12`, before and after), the cl-check entry ran
  and passed (1 case, NC and CL drop-cutter, 0 findings, 0 errors), and
  nc-lint and the formula checks pass. `accept` accepts the card; it is
  committed here as the set's first card, under `pr-6490/`, and
  `REAL_RUN_REQUIRE_CARDS=1 cargo test -p review-tui --test real_run`
  reports "1 real-run card(s) accepted". The `rest.nc` the head commits is
  the one its head posts (re-checked after the run).
- The re-scan of all 166 open CamCraft PRs of 2026-12-11 found the heads
  of #6381, #5947 and #6046 moved since the last probes - those probes are
  stale. #6046 merged during the pass (`8e4e7b6f06b`); #6381 is still
  rotary-only (out: `render_stock` refuses by name). **#5947** (now head
  `d9b09462b4d`, `clean-head`) commits a changed `3d/rest` program and is
  the next candidate: its second-pass finding was made at an older head, so
  re-probe or record before trusting it. The scan's other candidates are
  out or low: #6602 and #6581 are post-only stacks on #6510 (the shape
  above cannot carry a card), #6522 is rotary, #6624 and #6586 change the
  simulation-verify path, #6173 syncs the 2D pocket kernel (no cl-check
  case).

## The look in the terminals

Filled in by the person who looked, in the PR that commits the cards.
The set has its first card (NeoTech/Camcraft#6490, the 2026-12-11 third
pass), so the look is due - but the table stays open: the third pass could
not do the look for an agent either. Its machine has iTerm2 but no
screen-recording permission (`screencapture` refuses: "could not create
image from display"), and no kitty and no WezTerm. What an agent run
establishes before that is the recording itself and the escape bytes the
review-tui tests pin (CamCraftLabs#182); what the look adds is that a
terminal accepts them.

| Terminal | Version | Images show on `v` | Notes |
|---|---|---|---|
| kitty | | | |
| WezTerm | | | |
| iTerm2 | | | |
| no protocol (block plot) | | | |
