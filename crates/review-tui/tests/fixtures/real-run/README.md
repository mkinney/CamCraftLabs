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
  the iTerm2 protocol, and shows the block plot when the terminal has none;
- the `cl-check` entry ran (pass or fail) and at least one case ran a check:
  not `not-run`, and not a report in which every case stopped with an error.

Until cards are committed here the test only says so. The look in the three
terminals is not something a test can see: the table at the end records it.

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

1. Pick a waiting PR - OPEN, and not sent back (a `needs-rework` PR waits
   for its writer, not the maintainer) - whose posted program of
   `3d/rough-finish` or `3d/rest` changes at the head. Both card items must
   work on one card, and `tests/real_run.rs` `accept` holds every committed
   card to both: the cl-check entry ran (a cl-check case whose posted
   program changed), and at least one render pair is a picture, not the
   blank stand-in. `multiaxis/wrapped` and `multiaxis/indexed` are cl-check
   cases, but their programs are rotary or posed: `render_stock` refuses
   them by name, so a PR that changes only those keeps every pair blank and
   the test refuses the card. See "What the 2026-12-10 worker run found"
   below. Check that a PR is still OPEN before you record it; the head must
   not move during the run (`record-real-run.sh` stops when it does).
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
   toolpath plots (`plots/*.png`) show as inline images; in a terminal
   without a protocol (for example `REVIEW_TUI_IMAGES=off`, or inside tmux)
   the block plot shows. CamCraft's render pairs (`images/*.png`) are not
   drawn in the view: it lists them by name under the plot ("CamCraft
   render, stock after each changed operation"), to open with an image
   viewer.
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
- **NeoTech/Camcraft#6510** - the one open PR whose committed catalog
  changes reach `3d/rest`, `3d/rough-finish` and `multiaxis/indexed` - is
  `needs-rework` with an evidence-backed blocker, and the merger's answer of
  2026-12-11 keeps it there: it waits for its writer, not the maintainer, so
  it is not part of this set.

A PR can also change a posted program through code alone, without touching
a catalog file; the collected outputs show that too, so a file list alone
rules neither a PR in nor out. The G-code compensation PRs cannot reach
these programs (the cases post no G41/G42), and the new-control and AGIE
posts do not write the VMC 3-AXIS programs the cases post.

## The look in the terminals

Filled in by the person who looked, in the PR that commits the cards.
As of the 2026-12-10 worker run no card is committed, so the table is open.
That run could not do the look for an agent either: kitty and WezTerm are
not installed on its machine, and screen capture is denied, so no rendered
window could be seen. What an agent run establishes before that is the
recording itself and the escape bytes the review-tui tests pin
(CamCraftLabs#182); what the look adds is that a terminal accepts them.

| Terminal | Version | Images show on `v` | Notes |
|---|---|---|---|
| kitty | | | |
| WezTerm | | | |
| iTerm2 | | | |
| no protocol (block plot) | | | |
