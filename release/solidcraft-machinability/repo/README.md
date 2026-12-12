# Machinability for SolidCraft

A SolidCraft plugin that rates how well the open design can be machined: a score, a verdict, the
setups it needs, and a table of findings (thin walls, deep holes, sharp inside corners, faces a
tool cannot reach, and the other checks of the CamCraftLabs machinability tool). It runs inside
SolidCraft's plugin sandbox, needs no account and sends nothing over the network.

This repository holds only the release: the workflow that builds the plugin from
[CamCraftLabs](https://github.com/mkinney/CamCraftLabs) at the commit named in `source.toml`, tests
it with SolidCraft headless and publishes it, plus this README, the changelog and the license. The
plugin's source code and its release guide are in CamCraftLabs.

**Questions, bugs and ideas:** open an issue here, in
[mkinney/solidcraft-machinability](https://github.com/mkinney/solidcraft-machinability/issues/new/choose).
Include the plugin version (Preferences > Plugins) and, if you can, the part (a `.step` file is enough).
You can also try the checks in a browser, with no install: https://labs.craftydevs.org/machinability/

![A part rated in SolidCraft: score, setups and findings](docs/images/05-rated-score-and-findings.png)

| | |
|---|---|
| ![Findings marked on the model](docs/images/06-findings-marked-on-model.png) | ![Fix chosen: the square pocket's corners rounded](docs/images/07-apply-fix-result.png) |
| Click a finding: its faces are marked on the model. | **Fix chosen** rounds a corner as a normal undoable step. The score stays 0 here: the part's other findings remain. |
| ![A clean part: no problems found](docs/images/08-clean-part-no-problems.png) | ![Install from URL](docs/images/02-install-from-github.png) |
| A part with nothing to fix. | Install from URL with `mkinney/solidcraft-machinability`. |

## Install

You need SolidCraft 0.60.2 or later (the release names its own minimum in `plugin.json`).

1. In SolidCraft open **Preferences > Plugins** (or **File > Plugins…**).
2. Choose **Install from URL…** and paste `mkinney/solidcraft-machinability`.
   To pin a version, paste `mkinney/solidcraft-machinability@v1.0.0`.
3. Choose **Review package**. SolidCraft downloads the release's one `.zip`, checks it against the
   SHA-256 that GitHub lists for it, and shows the name, version, the command groups, folders,
   fuel and memory the plugin asks for. It is not in the SolidCraft Workshop yet, so the screen says
   "Not in the Workshop, not reviewed".

   ![The install screen](docs/images/03-permission-screen.png)
4. Choose **Install**. The plugin's button and panel appear at once; no restart.

Or download `machinability-<version>.zip` from the
[latest release](https://github.com/mkinney/solidcraft-machinability/releases/latest) and use
**Install plugin…** on the same page.

Headless (scripts, CI), with SolidCraft's command line:

```sh
solidcraft-cli exec plugin.install '{"url":"https://github.com/mkinney/solidcraft-machinability","dry_run":true}'
# read the reply, then install with its two hashes:
solidcraft-cli --keep-plugin-approvals exec plugin.install '{"url":"https://github.com/mkinney/solidcraft-machinability","approval":"…","archive":"…","approve":{"command_groups":[…]}}'
```

## Updates

The plugin names this repository in `updates.github`. SolidCraft checks it at start and once a day
(unless you turned update checks off) and shows **Update to x.y.z** on the plugin's card in
**Preferences > Plugins** when a newer stable release is out. The update shows the same review
screen as an install.

If SolidCraft's banner "The plugin could not refresh after the design changed" still shows above the
panel after an update, it is from the old version: restart SolidCraft to finish the update, or go
on working, as the next change of the design clears it.

## Agents

SolidCraft gives AI agents (its assistant chat and MCP clients) every entry of an installed plugin
as a tool, `machinability.<entry>`, so an agent that models a part can check it after each stage.
A tool call opens no dialog and is one undo step; the assistant asks you before each one. The
replies are JSON with a documented schema:
[rate.schema.json](https://github.com/mkinney/CamCraftLabs/blob/main/docs/schemas/machinability-plugin/rate.schema.json)
and
[intent.schema.json](https://github.com/mkinney/CamCraftLabs/blob/main/docs/schemas/machinability-plugin/intent.schema.json).

- `machinability.set-intent` keeps the machining intent in the design: `material`, `machine`
  (`3axis`, `6`, `3+2`, `4axis`, `4axis-b`), `finish_ra` (Ra in micrometres), `tool_min_diameter`
  (mm) and the stock (`stock_x`, `stock_y`, `stock_z`). Every rating of the design then uses it,
  whoever rates it. `machinability.intent` reads it back.
- `machinability.rate` rates the open design: `score`, `verdict`, `setups`, `requirement` (the
  design's pass/fail line, if it has one), `intent` (the values used and where each came from) and
  `findings`, each with the names of its faces, its point `at` in mm, and `fix_calls`: the calls
  that fix it, ready to send.
- `machinability.fix` (sharp inside corners) and `machinability.fix-finding` (holes and small
  radii) apply one fix and reply with the new rating.

An example flow:

```text
machinability.set-intent {"material": "aluminum-6061", "machine": "3+2", "tool_min_diameter": 6}
  ... model the first stage ...
machinability.rate {"requirement": "score>=70 no \"cannot be made\""}
  -> findings[2].fix_calls: [{"entry": "fix", "params": {"finding": 3}}]
machinability.fix {"finding": 3}
  -> applied: true, rating: {...}
  ... model the next stage ...
machinability.rate {}
```

The guide's "Agents and scripts" section in CamCraftLabs has every field.

## Screenshots

The screens above are from SolidCraft 0.61.0 (macOS) with the plugin at v0.2.2: the rated panel,
its findings marked on the model, a chosen fix, a clean part, and the install from URL screens (the
install screen is that of an update from v0.2.0, so its button reads **Update**).

## Releasing (maintainers)

1. In CamCraftLabs, merge the change that raises the plugin's version in
   `crates/machinability-plugin/Cargo.toml`; the manifest `plugin.json` is generated from it.
2. Here, set `commit` in `source.toml` to that merge commit, and add a `## [x.y.z]` section to
   `CHANGELOG.md`.
3. Push the tag `vx.y.z` on a commit of this repository's `main`. The release workflow refuses a tag
   on any other commit, a `source.toml` that names a repository other than CamCraftLabs, a tag
   that is not newer than every published
   release, a tag that is not the manifest's version, a commit that is not on CamCraftLabs main, a
   changelog without the section, and any failing plugin test case; it publishes nothing then. It
   uploads the tested zip to a draft release, checks the draft as SolidCraft reads it, and only then
   publishes it as the latest release.

A manual run of the workflow (Actions > release > Run workflow, with a tag) builds and tests the
same way and publishes nothing. Pick `main` as the branch to run it on: the workflow refuses a run
on a commit that is not on `main`, the same as a tag.

## License

Apache-2.0, the same as CamCraftLabs. See `LICENSE`.
