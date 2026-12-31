---
issue: 1605
summary: "the plugins are tested with SolidCraft 0.78.0 and need it: the pin and the texts that name it move, and one pending fragment of each plugin says so (the 1581 fragments go); the corpus run adds swap for SELENE-showcase"
---

## CamCraftLabs#1605 - Test the plugins with SolidCraft 0.78.0

**Decided.**

- `tools/solidcraft-cli/pin.env` moves from 0.77.0 to 0.78.0 (published 2026-12-30). Each SHA-256 is
  the digest that the GitHub API lists for the `solidcraft-cli` file of that system.
- The texts that name the tested version move with it: the web page, the machinability guide, and the
  READMEs, Workshop pages and bug forms of the four plugins. Tests hold most of them to the pin.
- Moldability 0.4.0 was merged with 0.77.0, and its notes stay: its next release gets the sentence from
  `1605-newest-solidcraft.md`. In the other three, the pending `1338-newest-solidcraft.md` names 0.78.0 and
  cites this issue. The `1581-newest-solidcraft.md` go: they would say 0.77.0 in a release that needs 0.78.0, and
  [1557](1557-release-notes-once.md) wants the sentence once in the notes.
- Texts that say where a fact was read (0.77.0 in `text/names.rs`, in 1106-arabic and 1597) stay. The
  nc2sc texts stay too: `mkinney/nc2sc` holds its own minimum.

**Why.** Nothing that a plugin calls has changed. Between the tags v0.77.0 and v0.78.0,
`crates/craft-plugin` (with its WIT folders), `docs/plugin-panels.md`, `docs/plugin-runtime.md` and
`apps/solidcraft-cli/src/plugin.rs` are byte-identical. `docs/plugins.md` gains one paragraph: a
run that an agent starts uses the plugin's approved folder only where that agent may go too. The
engine also leaves out an approved folder that a link has since taken to a network share. Both can
only refuse more than before. The plugin host, `crates/craft-plugin-wasm`, did change: it keeps the reply of
`ui-provider.describe` per component and no longer charges its fuel to the entry, with no effect seen on our
plugins.

One script rule changed: a `solid.move` with `copy: true` and no name can no longer be called `Move1`.
The scripts that our plugins write give each move a name. Some moves in `tools/solidcraft-parts/relief/` and in
`sequence-tests/relief-square-key.json` of Machinability have none. No script of ours copies, so the rule touches none.

**What differs in the corpus** (the 62 other designs give the report of 0.77.0: bodies, counts, returns, limits).

- `fillet_ending_at_a_slight_bend` and `cut_up_to_face_leaves_skin`: the same eight changes are refused, with
  the parameter and typed by hand. 0.78.0 also says which dimensions conflict and names the parameter behind
  each, "`d1` (`sketch_angle`)", which the design without the plugin has not. The run took that for another
  reason. It now leaves out the name that the plugin gave to that very dimension, and nothing else.
- `SELENE-functional` opens again, as on 0.67.0, and the scan stops at the limit recorded then: the reply of
  `parameters.list` is over 1 MiB and has no pages. So its expected result is that reason, not "not opened".
- `SELENE-showcase` is not built another way, but its rebuild needs more memory: about 13.5 GiB for the
  Apply of 120 groups (0.77.0: 11.8), and 12.4 GiB (8.5) for the same numbers typed by hand, without the
  plugin. The guard of the run then stopped it. The CI job now adds 8 GB of swap, and the guard counts free
  swap as room. Its limit, the groups and the checks stay.

**Cost to change.** The same five lines and the same texts.
