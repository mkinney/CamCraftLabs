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

1. Pick waiting PRs that change catalog programs of the cl-check cases
   (`pilot/clcheck/cases.toml`: `3d/rough-finish`, `3d/rest`,
   `multiaxis/indexed`, `multiaxis/wrapped`). On 2026-12-10,
   NeoTech/Camcraft#6381 was open and changed the projects of `3d/rest`,
   `3d/rough-finish` and `multiaxis/wrapped`; check that a PR is still OPEN
   before you record it.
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

## The look in the terminals

Filled in by the person who looked, in the PR that commits the cards.

| Terminal | Version | Images show on `v` | Notes |
|---|---|---|---|
| kitty | | | |
| WezTerm | | | |
| iTerm2 | | | |
| no protocol (block plot) | | | |
