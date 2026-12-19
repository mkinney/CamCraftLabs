# Machinability for SolidCraft

A [SolidCraft](https://solidcraft.io/) plugin that rates how easy the open design is to machine:
a score, a verdict, the setups it needs, and a list of findings (thin walls, deep holes, sharp
inside corners, faces a tool cannot reach, and the other checks of the CamCraftLabs machinability
tool). It runs inside SolidCraft's plugin sandbox, needs no account and sends nothing over the
network.

Try it without installing: [drop a STEP file in your browser][web].

[web]: https://labs.craftydevs.org/machinability/

This repository holds only the release: the workflow that builds the plugin from
[CamCraftLabs](https://github.com/mkinney/CamCraftLabs) at the commit named in `source.toml`, tests
it with SolidCraft headless and publishes it, plus this README, the changelog and the license. The
plugin's source code and its full guide are in CamCraftLabs.

**Questions, bugs and ideas:** open an issue here, in
[mkinney/solidcraft-machinability](https://github.com/mkinney/solidcraft-machinability/issues/new/choose).
Include the plugin version (Preferences > Plugins) and, if you can, the part (a `.step` file is enough).

![A part rated in SolidCraft: score, setups and findings](docs/images/05-rated-score-and-findings.png)

| | |
|---|---|
| ![Findings marked on the model](docs/images/06-findings-marked-on-model.png) | ![Fix chosen: the square pocket's corners rounded](docs/images/07-apply-fix-result.png) |
| Click a finding: its faces are marked on the model. | **Fix chosen** rounds a corner as a normal undoable step. The score stays 0 here: the part's other findings remain. |
| ![A clean part: no problems found](docs/images/08-clean-part-no-problems.png) | ![Install from URL](docs/images/02-install-from-github.png) |
| A part with nothing to fix. | Install from URL with `mkinney/solidcraft-machinability`. |

The pictures in this README are from SolidCraft 0.61.0 (macOS) with the plugin at v0.2.2. Newer
checks are not in them.

## What it checks

- **Reach and setups:** faces that no tool can reach, the number of setups, how each setup is held,
  odd angles, drafted walls and freeform faces.
- **Walls and corners:** thin walls, sharp inside corners, radii too small for your tool, and rounds
  and chamfers on outside edges.
- **Pockets and slots:** deep narrow pockets, full-width slots too deep for the material, and
  features narrower than your smallest tool.
- **Holes:** too deep, too small, not a common drill size, flat-bottomed, started on a slanted face,
  too near an edge or another hole, crossing another hole or a pocket, bored holes past the reach
  of a boring bar, and counterbores that do not fit a standard cap screw.
- **Threads:** tapped holes found from the shape and confirmed by you, thread depth, room for the
  tap, and threads too short to hold.
- **Sheet metal:** bent sheet parts, holes and tabs that punch or bend badly, bends tighter than the
  sheet takes, and closed folds.
- **Stock, machine and material:** stock and travel limits, spindle speed, coolant, surface finish,
  wasted stock, and the shape of a steel part that is hardened after machining.

Some limits come from book pages that nobody has read again yet; those findings say so.

## Install in SolidCraft

You need SolidCraft 0.60.2 or later on the desktop (macOS, Windows or Linux). The steps below
were walked through on SolidCraft 0.60.2 on macOS.

1. Download `machinability-<version>.zip` from the
   [latest release](https://github.com/mkinney/solidcraft-machinability/releases/latest). Do not
   unzip it: SolidCraft installs the zip itself.
2. Make an empty folder for the plugin's work files, for example
   `Documents/SolidCraft/machinability-work` in your home folder. All the files that the plugin
   writes go there: the STEP file it rates, its saved panels and, when you save it, its log.
3. In SolidCraft, click **Home**: the house icon at the top left, next to the SolidCraft name.
4. On the Start page, click **Preferences** in the left column. The shortcut is Cmd+, (comma) on
   macOS and Ctrl+, on Windows and Linux.
5. In Preferences, under **Extend**, click **Plugins**.
6. Click **Install plugin…** and pick the zip you downloaded.
7. The install screen shows what the plugin is and what it asks for. Read it. It asks for:
   - the `file` command group, to export the open design to STEP;
   - a folder, `work-folder-for-step-export`, to read and write: click **Browse…** and pick the
     empty folder of step 2 (**Install** stays off until a folder is chosen);
   - data in the design: one small document of its own, the pass/fail requirement and the
     machining intent, saved in the `.sc` file;
   - sixteen SolidCraft commands, the clock (for its run log) and 512 MiB of memory. That is more
     than SolidCraft's default ceiling, so the screen names both numbers; **Install** allows it for
     this package only.

   ![The install screen, here for an update](docs/images/03-permission-screen.png)

   The picture shows an update from v0.2.0 to v0.2.2, so its button reads **Update** and it says
   what changed in the permissions.
8. Click **Install**.
9. Back on the Plugins page, **Machinability** is listed under **Installed** with its switch on.
   Click **OK**.

No restart is needed. To install straight from GitHub instead of a downloaded zip, click
**Install from URL…** on the same page (step 6), paste `mkinney/solidcraft-machinability`, click
**Review package** and go on from step 7. SolidCraft then checks the zip against the SHA-256 that
GitHub lists for it. To pin a version, add it to the name:
`mkinney/solidcraft-machinability@v0.2.2`. The plugin is not in the SolidCraft Workshop yet, so the
screen says "Not in the Workshop, not reviewed". (The Mac App Store build of SolidCraft installs
plugins from a file only.)

## Use it

1. Open a design.
2. On the ribbon's **Inspect** tab, the **Machinability** group has **Rate**, **Fix corners**,
   **Fix finding** and **Intent**. The Plugins menu has the same as **Rate this design**, **Fix
   sharp corners**, **Fix a hole or a small radius** and **Edit the machining intent**, and also
   **Set the machining intent** and **Show the machining intent** (see **Agents** below).
3. Click **Rate**. A settings dialog opens (material, coolant, tool directions, smallest tool
   radius, stock and machine); the defaults are fine for a first try. Then the **Machinability**
   panel opens on the right with the score, the verdict, the setups and the findings. If the list
   is cut off, make the panel taller.
4. Click a finding to select its faces in the model. For a sharp inside corner, **Fix chosen**
   rounds it with SolidCraft's own fillet, as one step that **Undo** takes back. For a hole or a
   small inside radius, the panel's buttons **Make it a through hole**, **Shorten the hole**,
   **Smaller common drill**, **Larger common drill** and **Grow the radius to the tool** fix the
   chosen row, each also as one step that **Undo** takes back. For a round on an outside edge,
   **Chamfer instead of the round** makes it a 45° chamfer of the same width; for a deep narrow
   slot, **Widen to a common cutter** moves its walls back to the next common end mill size. Each
   refuses with the reason when it cannot be done, and **Undo** takes either one back.

After you change the design, the panel says the rating is out of date: click **Rate again**. The
full guide, with every button and setting, is
[docs/machinability-plugin.md](https://github.com/mkinney/CamCraftLabs/blob/main/docs/machinability-plugin.md)
in CamCraftLabs.

## Update / remove

- **Update.** SolidCraft checks this repository at start and once a day (unless you turned update
  checks off) and shows **Update to x.y.z** on the plugin's card in **Preferences > Plugins** when
  a newer release is out. Or install the newer zip with **Install plugin…** over the old one: the
  install screen shows the installed and the new version, and its button reads **Update**. Both
  show the same review as a first install; approve the memory again.
- **Remove.** In **Preferences > Plugins**, click **Remove** on the plugin's card. Tick **Remove this
  plugin’s saved user settings too** to drop its saved settings as well. The work folder and its
  files stay; delete them yourself if you like.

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

## Troubleshooting

- **The panel stays empty, or a message flashes at the bottom of the window.** Click the message
  box at the bottom to open **Messages**: it lists every message of this session. SolidCraft's log
  has more, in `logs/solidcraft.log` in its data folder:
  - macOS: `~/Library/Application Support/SolidCraft/logs/solidcraft.log`
  - Windows: `%LOCALAPPDATA%\SolidCraft\logs\solidcraft.log`
  - Linux: `~/.local/share/solidcraft/logs/solidcraft.log`
    (Flatpak: `~/.var/app/io.tangencylabs.solidcraft/data/solidcraft/logs/solidcraft.log`)
- **"needed more than the … MiB of memory allowed".** The plugin was installed without allowing its
  memory, or your ceiling is lower than what it asks for. Install the zip again and allow the
  memory, or raise the ceiling (next item).
- **Show advanced fuel and memory limits** on the Plugins page shows your ceilings: the most any
  plugin may use. The defaults are 128 MiB of memory, 256 host calls, 30000 ms of time and
  100,000,000,000 fuel. A ceiling does not give the plugin more than it asks for. If the plugin
  asks for more memory than your ceiling, raise **Max plugin memory (MiB)** there, click **Apply**,
  then install the plugin again and approve it.
- **"this design is too large for the plugin's memory".** The plugin checks this before it rates.
  Export the design to STEP and rate it on the [web page][web] or with the command-line tool.
- **"permission denied" for the work folder.** Install again and pick a folder with **Browse…**.

More messages and what to do about each are in the full guide's
[Troubleshooting](https://github.com/mkinney/CamCraftLabs/blob/main/docs/machinability-plugin.md#troubleshooting).

## About / credits

The rating is part of the CamCraft Labs work around [CamCraft](https://github.com/NeoTech/Camcraft),
the open-source CAM program. Thanks to Andreas Pettersson ([NeoTech](https://github.com/NeoTech)),
CamCraft's creator and maintainer, for his contributions.

The plugin runs in [SolidCraft](https://solidcraft.io/)
([GitHub: tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft)), the CAD program.
This plugin is independent: it is not made, reviewed or endorsed by SolidCraft's makers, Tangency
Labs.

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

Headless install (scripts, CI), with SolidCraft's command line:

```sh
solidcraft-cli exec plugin.install '{"url":"https://github.com/mkinney/solidcraft-machinability","dry_run":true}'
# read the reply, then install with its two hashes:
solidcraft-cli --keep-plugin-approvals exec plugin.install '{"url":"https://github.com/mkinney/solidcraft-machinability","approval":"…","archive":"…","approve":{"command_groups":[…]}}'
```

## License

Apache-2.0, the same as CamCraftLabs. See `LICENSE`.
