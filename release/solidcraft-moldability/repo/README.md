# Moldability for SolidCraft

A SolidCraft plugin that checks whether the open design can be molded, and where not: draft,
undercuts, walls, corners, ribs, gussets, bosses, holes, lettering, molded threads, snap-fit arms
and living hinges for injection molding, and the part checks of rotational molding, molded rubber
and gravity casting. Each finding is a row in the docked **Moldability** panel; click it and SolidCraft
selects its faces. It runs inside SolidCraft's plugin sandbox, needs no account and sends nothing
over the network.

It checks the part, and two buttons add missing draft and round sharp inside corners. **Make
mold** cuts a simple two-plate mold (flat parting plane, sprue, runner, gate, vents, ejector and
dowel holes) for the injection machine chosen in Settings, a three-plate mold when the gate is a
pin gate, or a gravity mold. It refuses a mold that does not fit the machine, and it makes none for
rotational molding or molded rubber. It does not make a mold with slides or a shaped parting surface.
It picks the gate's place and takes an edge, fan, tab, tunnel or pin gate. It does not yet keep the gate
off the show faces named in the dialog.

For slides, lifters, a curved parting surface, a mold base or a silicone pour box, see
[MoldCraft](https://github.com/Cyber-Tec-3D/solidcraft-mold), a separate SolidCraft plugin by
Cyber-Tec-3D. The two work well one after the other: check and fix the part here, then build the
mold there.

This repository holds only the release: the workflow that builds the plugin from
[CamCraftLabs](https://github.com/mkinney/CamCraftLabs) at the commit named in `source.toml`, tests
it with SolidCraft headless and publishes it, plus this README, the changelog and the license. The
code (`crates/moldability-plugin`, with the checks in `crates/mold`) and its guide are in
CamCraftLabs. Report a problem
[here](https://github.com/mkinney/solidcraft-moldability/issues/new/choose), in this repository.

![A part checked in SolidCraft: the count and the findings, most serious first](docs/cover.png)

| | |
|---|---|
| ![Draft finding: the faces without enough draft marked on the model](docs/images/06-draft-marked-on-model.png) | ![Undercut finding: the faces the pull cannot release marked on the model](docs/images/07-undercut-marked-on-model.png) |
| Faces without enough draft. | Faces that the pull cannot release. |
| ![Wall finding: the thin wall marked on the model](docs/images/08-thin-wall-marked-on-model.png) | ![A clean part: no problems found](docs/images/09-clean-part-no-problems.png) |
| A wall thinner than the material's range. | A part with nothing to fix. |

The pictures are from SolidCraft 0.68.0 (macOS) with the plugin at v0.3.0, on sample parts checked
with the dialog's defaults (injection, PP, pull +Z). The install dialog is from an earlier version.

## Install

You need SolidCraft 0.78.0 or later (the release names its own minimum in `plugin.json`).

1. In SolidCraft open **Preferences > Plugins**.
2. Choose **Install from URL…** and paste `mkinney/solidcraft-moldability`.
   To pin a version, paste `mkinney/solidcraft-moldability@v0.1.0`.

   ![The install dialog with mkinney/solidcraft-moldability](docs/images/02-install-from-github.png)

3. Choose **Review package**. SolidCraft downloads the release's one `.zip`, checks it against the
   SHA-256 that GitHub lists for it, and shows what the plugin asks for: the `file` command group
   (to export the design to STEP), one folder, `work-folder-for-step-export`, with read and write
   access, and its fuel and memory. For the folder, choose an empty folder of your own, for example
   `Documents/SolidCraft/moldability-work`.

   ![The review screen: what the plugin asks for](docs/images/03-permission-screen.png)

4. Choose **Install**. The **Moldability** button appears on the **Inspect** tab of the ribbon; no
   restart.

Or download `moldability-<version>.zip` from the
[latest release](https://github.com/mkinney/solidcraft-moldability/releases/latest) (do not unzip
it) and use **Install plugin…** on the same page. Every SolidCraft build this plugin supports
offers the **Install from URL…** form (0.52.0 and later); the Mac App Store build is the one
exception: it installs from a `.zip` the user picks only, because App Review guideline 2.5.2 bars
downloading code that adds features (SolidCraft `crates/ui-egui/src/plugin_install.rs`,
`from_addresses()`, issue #26091).

## Use it

1. Open a design with a solid body.
2. Click **Moldability** on the **Inspect** tab. The dialog asks for the process (injection molding,
   rotational molding, molded rubber, or a gravity casting process), the material,
   the pull direction (the way the moving half leaves the part), the height of the parting plane (-1: the lowest point of the part along the pull, or for injection molding the top of a rounded or chamfered lower edge) and
   an optional texture depth, and the side actions: the ways slides leave the part, across the
   pull (`+y`, or `+y;-x`; empty for none). The defaults are the command-line tool's: injection,
   PP, pull +Z, no side action. The next time the dialog shows what you chose.
   For another direction, set the pull to **From a picked face or edge** and click one flat face
   (the pull is the way it faces) or one straight edge (the pull runs along it, towards +Z, else
   +Y, else +X), or to **Typed x,y,z** and type it. A pick is saved as its numbers, which
   **Settings** shows; to turn a pull the other way, change their signs there.
   For a living hinge (a thin web that bends), set **Living hinge** to **Picked faces** and click
   the flat face of the thin web, one face for each hinge. Type the gate as x,y,z to check its
   distance from the hinge. The panel shows the web, the land, the shoulder radius and the gate
   distance with their limits. When an edit removes a marked face, the check asks you to pick it
   again.
3. The **Moldability** panel opens with one answer: "Ready to make", "Can be made, but costly" or
   "Can't be made yet", and how many kinds of problems there are to fix and to consider. The tab
   **Fix** goes through them one step at a time: what is wrong, why, where, and what **Fix this**
   does. The tab **All** has the whole list. The score stands at its end: 100, a lower score (each
   kind of costly finding takes points), or no score when the part cannot be made as designed. The
   score is this plugin's own scale, not an industry standard or a price.
4. Click a line in the tab **All**: it opens, and SolidCraft selects and frames its faces.
5. **Check part** checks with the saved settings; **Settings** opens the dialog again. A button that
   cannot work now is grey, and the panel says why. The tab **Mold** says what is missing before
   **Make mold**, and the tab **Pour** has advice for a first pour in sand or a metal mold.
   **Export report**, in the ribbon of the workspace **Moldability**, writes `moldability-report.html`,
   a page to send to a shop, in the folder that you approved.
6. **Fix draft** adds the missing draft about the parting plane to the faces of the draft findings.
   **Round corners** rounds the sharp inside corners with the smallest radius the rule accepts, and
   the outside corners behind them with that radius plus the wall. Each
   press is one step: **Undo** takes it back. The part is checked again after it; when a finding
   would still be there, or a new one would appear, the change is deleted and the panel says why.
   A design with more than one body is not changed.

When a check cannot run (an empty design, a refused folder, a design too large), the panel says
what went wrong and what to do.

## What each check means

Injection molding (the limits and their sources are in CamCraftLabs' `data/mold/rules` and
`materials.json`):

| Rule | Finding | When it fires |
|---|---|---|
| `MOLD-DRAFT` | Face without enough draft | A face along the pull has less draft than the limit (outside faces 0.5 degree, inside faces 1.0 degree): it drags on the steel as the part comes out. The fix offers a `solid.draft` step |
| `MOLD-DRAFT-TEXTURE` | Textured face without extra draft | As MOLD-DRAFT, on textured faces, with 1.5 degree more per 0.025 mm of texture depth |
| `MOLD-DRAFT-SHUTOFF` | Shut-off face with too little draft | A shut-off face of a stepped parting line, named in the dialog (`F3,F7`), closer to the pull than 3 degrees (costly), or from 3 to 5 degrees (a note: it molds, but the steel wears and the part flashes). Design to about 7 degrees. A textured shut-off face is still checked for its texture draft. Make mold refuses shut-off faces: it splits the mold at one flat plane |
| `MOLD-UNDERCUT` | Face that the pull cannot release | Part of the part is held: the mold would have to pass through it on the way out. It needs a side action, or a change to the part |
| `MOLD-STRIP` | Undercut that must be stripped off | A small undercut, below the material's strip limit, that can be pushed off the core |
| `MOLD-SIDE-ACTION` | Undercut formed by a side action | An undercut that a side action named in the dialog frees: the part can be made, with a slide. The finding gives the slide's travel and its angle pin (20 degrees) and heel block (22 degrees) |
| `MOLD-THREAD` | Molded thread | A thread that you name in the dialog by the face of its cylinder and its pitch (`F8:1.5`): an internal thread needs an unscrewing or collapsible core, an external one off the parting line needs slides, and a pitch under 0.8 mm is hard to mold. Threads are not found by themselves |
| `MOLD-WALL` | Wall outside the material's range | The nominal wall is outside the material's wall range, or faces are thinner than its minimum |
| `MOLD-HOLE-FLOOR` | Blind-hole floor | Along the pull: costly below 0.2 x hole diameter; a note below the nominal wall. Below the resin minimum is MOLD-WALL instead. Marks the hole, floor and opposite faces. |
| `MOLD-WALL-UNIFORM` | Abrupt change of wall thickness | The wall steps from one thickness to another faster than 3 : 1 |
| `MOLD-WALL-VAR` | Main walls vary too much | The main walls differ by more than 25 % of the nominal wall (amorphous and filled resins) or 12.5 % (unfilled semicrystalline resins, such as PP), even when each change is tapered. Ribs, bosses, small pads, the taper of the required draft and the flow-leader faces named in the dialog are left out |
| `MOLD-THICK` | Thick section | A section much thicker than the nominal wall: a sink and void risk |
| `MOLD-CORNER` | Corner radius | A sharp inside corner, or an inside radius below 0.5 x the nominal wall (at least 0.8 mm); or a square or small outside corner behind a rounded inside corner, thicker across the corner than 1.25 x the wall: the outside radius should be the inside radius plus the wall. **Round corners** rounds both |
| `MOLD-RIB` | Rib out of proportion | A rib thicker than the limit of its plastic and finish (ABS, PC and nylon have their own, stricter behind a show face named in the dialog; other plastics 0.6 x the wall), or taller than 5 x the wall; parallel ribs less than 3 x the wall apart, centre to centre (under 2 x costly, 2 to 3 x a note) |
| `MOLD-RIB-TIP` | Rib too thin at its edge, or too tall for its base | A drafted rib that thins to less than the material's least wall (costly), or a rib taller than 3 x its base thickness (a note: consider two shorter ribs) |
| `MOLD-GUSSET` | Gusset out of proportion | A gusset (a thin, sloped plate that braces a boss, rib or wall) higher than 95 % of what it braces, or thicker than 2/3 of the wall (costly); 1/2 to 2/3 of the wall, or a sharp inside corner at the boss (notes). Each finding gives the height ratio and the thickness ratio |
| `MOLD-BOSS-GAP` | Boss too close | A boss that stands less than 3 mm clear of a side wall without touching it, or two bosses less than 2 x the wall apart (clear gap, boss outside to wall inside or boss to boss); a boss tied to the wall by a rib passes |
| `MOLD-HINGE` | Living hinge | A hinge that you mark in the dialog (its web is then left out of `MOLD-WALL` and `MOLD-THICK`): a land under 3 x the web or a shoulder radius under 0.38 mm; with a gate set, a gate within one land length of the hinge or a weld line across it (costly); a web outside 0.38 to 0.51 mm, or a material other than PP (note). The panel shows web, land, radius and gate distance with their limits |
| `MOLD-SHRINK-ANISO` | Unequal shrinkage along and across the flow | A thin flat or box-like part in a glass-filled resin whose flow runs one way for more than 50 mm, from a gate near one end of the long side. With no gate set, the suggested gate is used. A middle gate, several gates or any other part shape gives a note |
| `MOLD-BOSS` | Boss that will sink or crack | A boss whose wall, from its outside to its core hole, is thicker than the limit of `MOLD-RIB`; a boss joined to a wall or rib as a thick section |
| `MOLD-HOLE-EDGE` | Hole too near an edge or another hole | The web from the side of a hole to the edge of the part, or to the next hole, is under 1 x the hole diameter (the larger one for two holes): the weld line behind the hole sits in a narrow web that cracks first. A note, but costly in a glass-filled grade (`pa66-gf`, `pa6-gf`); the command-line tool also takes `--glass-filled` for a filled plastic that is not in the list, and asks 3 x for a threaded hole |
| `MOLD-CORE-PIN` | Long thin core | A round hole along the pull, too deep for the core pin that forms it: a blind hole over 3 x its diameter (over 2 x below 12.7 mm), or a through hole over 6 x; a note from 4 x for a through hole under 12.7 mm |
| `MOLD-TEXT` | Text or detail too fine | Lettering raised or sunk more than 0.25 mm, with side walls that slope less than 30 degrees, or with strokes narrower than 2 x the height or 0.5 mm. One note for each logo or label; the draft and corner findings on its faces are folded into it, and it takes the most serious severity of them |
| `MOLD-SNAP` | Snap-fit arm strain | For each straight arm named in the **Snap-fit arms** field (its faces, as `F3,F4,F5`): its length, root thickness, hook overlap and the strain as it bends over the hook. It will fail over the plastic's limit for one assembly (ABS 1.8 %, PC 4.0 %, PA 4.0 %, PA with glass 1.5 %); a note when it holds for one assembly only (above 60 % of that), or for repeated use too. A plastic with no known limit (PP, PE, PS, POM, TPU) gets the strain and no limit |
| `MOLD-SNAP-ROOT` | Snap-fit arm at its wall | For each arm named in the **Snap-fit arms** field: thicker than 2/3 of the wall it stands on (costly), from 1/2 to 2/3 of it (a note: a sink may show), or an inside corner at its root that is sharp or under 0.38 mm (a note) |

At the end of the list in the tab **All** stand tips for injection molding, each with its
rule and the book it comes from. They come from an estimate of how the plastic fills the part
from the gate, not from a flow simulation. A click on a tip selects its faces.

| Rule | Tip |
|---|---|
| `MOLD-GATE` | Where to gate: the thickest section, near the middle of the part, off textured faces |
| `MOLD-WELD` | A weld line, where two flow fronts meet: behind a hole, round a boss's core hole, or between two gates, with its distance from the gate. Vent there, or move the gate so the line lands in a low-stress, hidden place |
| `MOLD-VENT` | The last place to fill, where the air is trapped: put a vent there |

Rotational molding (process `rotational`, HDPE or LDPE) checks the outside skin of a hollow part:
`ROTO-CORNER` (corner radius under 4.8 mm), `ROTO-ANGLE` (corner narrower than 90 degrees),
`ROTO-WALL` (wall under 1.3 mm), `ROTO-PASSAGE` (hollow rib or passage narrower than 4 x the wall),
`ROTO-BOSS` (solid boss) and `ROTO-PANEL` (large flat panel, a note), plus `MOLD-DRAFT` and
`MOLD-UNDERCUT`.

Molded rubber (process `rubber`, with a Shore A hardness): `RUBBER-KNIFE-EDGE` (an edge that tears:
it needs a flat of at least 0.25 mm), `RUBBER-HOLE` (hole deeper than 2 x its diameter, or narrower
than 1.27 mm), `RUBBER-CORNER` (corner radius under 0.25 mm; a note up to 1.27 mm),
`RUBBER-PARTING-EDGE` (a round on an edge at the parting line), `RUBBER-UNDERCUT` (an undercut, as a
cost with its measured per cent) and `RUBBER-HARDNESS` (an undercut in a rubber under 30 or over 80
Shore A, a note).

Gravity casting (process `gravity-permanent`, `zamak-gravity`, `gravity-sand` or `gravity-plaster`,
with a metal the process takes): `CAST-DRAFT` (permanent-mold face without enough draft),
`CAST-DRAFT-SAND` (sand pattern without draft), `CAST-CORED-HOLE` (cored hole too small or without
draft), `CAST-WALL` (cast wall too thin), `CAST-FILLET` (sharp corner in a casting mold),
`CAST-RISER` (thick section without a feeder), `CAST-JUNCTION` (hot spot where walls meet in an L, T
or X: more than 1.2 x the wall fits there), `CAST-CORE-FLOAT` (sand casting: a sand core that the
metal lifts, with the lift in grams), `CAST-THIN-SAND` (sand casting: thin sand between two thicker
walls, a note), `CAST-THIN-FEED` (a thin section with no feeder near it, a note), `CAST-SHRINK`
(pattern and mold scaled by the metal's shrinkage), `CAST-MACHINING` (no machining stock),
`CAST-COAT` (mold coating) and `CAST-DRY` (wet mold or tool), plus `MOLD-UNDERCUT`.

### Silicone molds

Choose the process **Resin casting into silicone** to check a part for a silicone mold: a block or
skin of silicone poured round your part, in one piece or as a harder face coat with a softer
backing. The pull direction is the way the mold lifts off your part, which is up while the
silicone is poured.

- **Trapped air** (costly): each place where air cannot rise out, while the silicone is poured
  round the part and while the mold is filled. A click selects the faces; the text has the height
  and the volume of the pocket. Turn the part, tilt it, or vent the pocket.
- **Stretch**: how far the silicone must stretch to let the part out, beside the elongation at
  break of your silicone, and of the backing when you chose one. At or over the elongation at
  break the mold tears: that stops the part. Below it, the two numbers are shown, with no margin,
  because no maker gives one.
- **Bubbles**: for the silicone and for what you cast, the size of the small bubbles that stay
  before the pot life ends, and the narrowest gap that still fills. These are estimates and no
  findings. They are in the details of the tab **All**.
- **Which way up**: the silicone pour and the casting each have their own. The pull direction is
  the way up while the silicone is poured over your part. "Way up while the mold is filled" is the
  way up for the casting: turned over, the same way, or an axis of its own. Switch on "all six
  axes" in Settings to see the trapped air of each pour for each way up, each with its own best.
- **Thin walls and amounts**: the thinnest wall of the part beside the gap that what you cast still
  runs through, and how many grams to mix. Give the length and width of your box for the silicone.
- **Pour**: advice from the makers' own sheets for making the mold and pouring.

Choose your silicone from the list. Many makers give no viscosity or density: then the panel names
what is missing, and you type it from the data sheet or the label (the net weight and the volume
of the label give the density). Nothing is taken from another silicone of the same hardness, since
two 30A silicones can differ by twice in viscosity.

If your silicone carries filler, such as recycled silicone or a powder, switch that on in
Settings. No bubble sizes are then given for the silicone, because its viscosity is no longer the
data sheet's, and the stretch finding says that the elongation at break is the fresh silicone's,
which a filled silicone does not reach. Type the elongation of your own mix when you have measured
it. The checks of the shape stand.

What you cast can be a resin of the list, your own resin with its values typed, or a filled mix
(plaster, concrete, Jesmonite, metal powder in resin). A filled mix can hold a bubble for good, so
it gets the checks of the shape only, and the panel says so.

This is not a flow simulation and not a stress analysis. Bubbles that cling to the surface of the
master, which make the small pits on a casting, are not covered. **Make mold** makes no silicone
mold; the MoldCraft plugin builds them, and it can call these checks.

**A mold that is already built.** When the design has the silicone beside your part, as MoldCraft
leaves it, **Check part** checks both in one press: the part alone, then the mold round it. It
finds the pieces by how their names begin: Silicone, Insert, and Support shell, Shell, Mold top,
Mold bottom, Lid, Floor or Door for the rigid pieces. The one body left is your part. The details
of the tab **All** then say which body was taken for what, the thinnest silicone, and any half of
the shell or box that does not come off freely. If you built the mold by hand, give its bodies
those names.

## Limits

- One flat parting plane, square to the pull. Stepped parting lines are not modelled: the shut-off
  faces of a step are checked only where the dialog names them. A side action counts only where
  the dialog names it; the plugin does not choose one.
- The pull is one of the six axes, typed x,y,z numbers, or the direction of one picked flat face
  or straight edge. The check does not look for a better direction by itself.
- Thickness and draft come from points sampled on the surface: a face smaller than the spacing can
  be missed.
- Rib spacing is checked between parallel ribs only; the space between a rib and a wall is not
  checked. A boss joined to a wall or rib is found when it goes at least half round.
- After an edit the panel says the check is out of date; press **Check part**. A change that
  leaves every body's volume, area and bounding box as they were is not noticed.
- The design is read through a STEP export to the approved folder (`moldability-plugin.step`); a
  very large design is refused with a message and can be checked with the command-line tool.
- Only draft and sharp inside corners have a fix button; the other fixes are advice. A radius that
  is too small is changed in its own feature.
- The texts in every language but English are machine translations that no native speaker has
  reviewed, the safety lines included.

## Updates

The plugin names this repository in `updates.github`. SolidCraft checks it at start and once a day
(unless you turned update checks off) and shows **Update to x.y.z** on the plugin's card in
**Preferences > Plugins** when a newer stable release is out. The update shows the same review
screen as an install. **Remove** on the same card removes the plugin.

## About

Moldability is part of the CamCraft Labs work around [CamCraft](https://github.com/NeoTech/Camcraft),
the open-source CAM program. Thanks to Andreas Pettersson ([NeoTech](https://github.com/NeoTech)),
CamCraft's creator and maintainer.

The plugin runs in [SolidCraft](https://solidcraft.io/)
([GitHub: tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft)), the CAD program.
This plugin is independent: it is not made, reviewed or endorsed by SolidCraft's makers, Tangency
Labs.

Outside SolidCraft the same checks run in the browser on a STEP or STL file, at
[labs.craftydevs.org/moldability](https://labs.craftydevs.org/moldability/) (nothing is uploaded),
and as the `mold check` command-line tool and MCP server of CamCraftLabs (`crates/mold`, guide in
`docs/mold.md`).

## Releasing (maintainers)

Each change to this repository's files is made in CamCraftLabs (`release/solidcraft-moldability/`)
and reviewed there like any CamCraftLabs pull request; nothing is pushed to `main` here by hand.

1. In CamCraftLabs, merge the change that sets the new `version` in the plugin's `plugin.json`.
2. From that merge commit, run CamCraftLabs'
   `python3 -I release/solidcraft-machinability/publish.py --plugin moldability --commit <merge commit> --tag vx.y.z --notes notes.md`
   (checks and prepares, pushes nothing), then the same with `--go`. It sets `commit` in
   `source.toml`, adds the `## [x.y.z]` section to `CHANGELOG.md`, pushes the reviewed files and
   the tag `vx.y.z` on a commit of this repository's `main`.
3. The release workflow refuses a tag on any other commit, a `source.toml` that names a repository
   other than CamCraftLabs, a tag that is not newer than every published release, a tag that
   is not the manifest's version, a commit that is not on CamCraftLabs main, a changelog without
   the section, and any failing plugin test case; it publishes nothing then. It uploads the tested
   zip, `moldability-<version>.zip`, to a draft release, checks the draft as SolidCraft reads it,
   and only then publishes it as the latest release.

A manual run of the workflow (Actions > release > Run workflow, with a tag) builds and tests the
same way and publishes nothing.

## License

Apache-2.0, the same as CamCraftLabs. See `LICENSE`.

Other plugins may call `moldability.check` and `moldability.fix-draft`.
Since 0.3.4 their replies carry [reply schema 1](https://github.com/mkinney/CamCraftLabs/blob/main/docs/tools/moldability-reply.md),
with field types, compatibility rules and a discovery/approval-aware caller example.
