---
issue: 600
summary: "merge trains: two or more reviewed PRs merge as one train PR (`git merge --no-ff` per reviewed head from `origin/main`, no conflict resolved, a conflicting PR merges alone, one CI run, merge commit, at most 20 riders, each rider keeps its review); `docs/decisions/README.md` and every `CHANGELOG.md` merge with the `union` driver"
---

## CamCraftLabs#600 - Merge trains for Labs

**Decided.** Labs merges reviewed PRs in merge trains when two or more are ready, as CamCraft's `docs/process/merge.md` ("Merge trains") describes it. The builder starts a branch `train/<name>` from `origin/main` and merges each rider's reviewed head with `git merge --no-ff`, in order. It resolves no conflict: a rider that conflicts is left out and merges on its own, after a refresh, as before. The train goes to `main` as one PR, ready, that lists each rider and its reviewed head; it gets one CI run and is merged with a merge commit, after which GitHub marks each rider merged. Each rider keeps its own independent review; the train PR adds no code of its own and needs no new review. At most 20 riders. The decisions index (`docs/decisions/README.md`) and every `CHANGELOG.md` merge with git's built-in `union` driver (`.gitattributes`), so two PRs that each add a row or an entry both ride.

**Why.** Labs merges about 38 PRs a day, each with its own refresh round and CI run. A dry run on 2026-12-17 with the 6 open PRs let only 2 ride: every PR adds a decisions-index row, so any two conflict there. CamCraft runs its merges this way, and its maintainer suggested it for Labs and coor (2026-12-17).

**Dropped.** A changelog-fragment directory (one file per PR, gathered at release): more moving parts than a union merge for files that only grow. Resolving index conflicts by hand in the builder: the CamCraft rule is that a builder resolves no conflict.

**Cost to change.** Remove the `.gitattributes` lines; the train builder is a script outside the repository and can be dropped without a repository change. `union` keeps both added lines but cannot order them; a reader of the index sorts by issue number, so an out-of-order row is harmless. Known risk, open for the owner: in a `CHANGELOG.md`, a release cut puts `## [x.y.z] - date` right under `## [Unreleased]`; a branch that added an entry under `## [Unreleased]` and then merges a `main` with that cut merges cleanly with `union`, and the entry ends up under the released version instead of `[Unreleased]`, with no conflict to flag it.
