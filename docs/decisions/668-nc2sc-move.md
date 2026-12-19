## CamCraftLabs#668 - gcode-sim moves to mkinney/nc2sc

**Decided.** `crates/gcode-sim` leaves this workspace. It lives on, with its history (`git subtree split --prefix=crates/gcode-sim` at `290a96c359582db597227cd9b3f6ef08a7147450`), in the public repository [mkinney/nc2sc](https://github.com/mkinney/nc2sc) under Apache-2.0, the licence of this repository and of CamCraft, so the later fold-in into CamCraft needs no licence change. [docs/tools/gcode-sim.md](../tools/gcode-sim.md) is now a pointer, and the README row links the new repository. The decision file of the converter, [668-gcode-sim.md](668-gcode-sim.md), stays here as the record of what this repository merged; nc2sc has a copy.

PR #703 (`a8ad1934`) merged after that split; a second split at `d026dabd` carries it to nc2sc with the same history (nc2sc PR [#29](https://github.com/mkinney/nc2sc/pull/29)), so nothing merged here is lost. The decision file of #703, [668-step-mesh.md](668-step-mesh.md), also stays here.

nc2sc uses `nc-lint`, `ncfacts` and `machinability-web` (its `step` feature) of this repository as git dependencies pinned to one commit (`d026dabd` once nc2sc PR #29 is merged), and copies five `data/ncfacts` files three test-part programs from `support/testpart/reference`, and `data/machinability/parts/thin_tube.step`, each with its origin. Its own decision file, [nc2sc docs/decisions/668-nc2sc-move.md](https://github.com/mkinney/nc2sc/blob/main/docs/decisions/668-nc2sc-move.md), gives the reasons for each.

**Why.** The converter gets its own issues, problem reports and releases.

**Dropped.** Keeping a copy here as well: two copies of the same crate would drift.

**Limits.** An open pull request of this repository that changes `crates/gcode-sim` (PR #706) no longer applies here once this PR is merged; their work goes to nc2sc as pull requests there. A change to `nc-lint`, `ncfacts` or the five facts files reaches nc2sc only when nc2sc moves its pin or copies the files again.

**Cost to change.** To bring the crate back, `git subtree add --prefix=crates/gcode-sim` from nc2sc, change its three git dependencies back to path dependencies and its test paths back, and add it to `members`.
