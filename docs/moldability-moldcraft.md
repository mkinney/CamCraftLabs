# Moldability and MoldCraft together

CamCraftLabs#959. [MoldCraft](https://github.com/Cyber-Tec-3D/solidcraft-mold) (MIT or Apache-2.0)
is a SolidCraft plugin that builds a mold around a part: injection inserts with a parting that
follows the part's outline, side actions and lifters, a casting mold or a silicone box. Moldability checks
whether the part can be molded, and adds the missing draft. This page is what we found when we ran
the two one after the other — check, fix, build — headless with `solidcraft-cli`, on four of our own
synthetic parts. MoldCraft ran as a released plugin; none of its code, text or pictures is copied
here, and everything about its behaviour below is our own run in our own words. The decision file:
[decisions/959-moldcraft-together.md](decisions/959-moldcraft-together.md).

## What ran

| Program | Version | From | SHA-256 of the package |
|---|---|---|---|
| `solidcraft-cli` (SolidCraft headless) | 0.68.0 | the SolidCraft release | — |
| Moldability plugin | 0.3.3 | `mkinney/solidcraft-moldability` v0.3.3, `moldability-0.3.3.zip` | `8fa4ed163455ac11066d5aab37326b935f1ab897595338ea354829125c23f4ad` |
| MoldCraft plugin | 0.7.0 | `Cyber-Tec-3D/solidcraft-mold` v0.7.0, `solidcraft-mold.zip` | `6404171b20f622a17b559d6f92c1d97c315811de55b79ab221cecbb1ba85b032` |

MoldCraft 0.7.0 needs SolidCraft 0.68.0 or newer; the CLI above is that version. Both plugins were
installed the way Install does (a review, then the install with the reviewed hashes and the
approvals), and every run is one SolidCraft session per plugin entry, headless.

The parts are four of the mold test parts of [`tools/mold-parts`](../tools/mold-parts/make.sh), our
own synthetic command scripts, made into designs by `solidcraft-cli run`; all sit on Z 0:

| Part | What it is |
|---|---|
| `clean` | a plate 60 x 40 x 3 whose four sides lean in 2 degrees towards the top |
| `draft` | an open box 60 x 40 x 20, walls and floor 2, square walls and sharp inside corners |
| `undercut` | the `draft` box with a window 10 x 6 through its +Y wall, from z 8 to 14 |
| `wall` | an open box 30 x 20 x 10 with walls and floor 0.5 |

## Follow it yourself

In the SolidCraft app:

1. Install both plugins (Preferences › Plugins): Moldability from `mkinney/solidcraft-moldability`
   (Install plugin… or Install from URL…), MoldCraft from `Cyber-Tec-3D/solidcraft-mold`. Moldability
   asks for the `file` group and its work folder and 512 MiB of memory; approve what the review
   shows. MoldCraft asks for nothing.
2. Open a part. Click **Moldability** on the **Inspect** tab: the dialog's first values are the
   checks' defaults (injection, PP, pull +Z, the parting plane at the part's lowest point), and the
   panel lists the findings.
3. Where a finding says draft is missing, **Fix draft** (tab **All**) tapers the faces the
   check names, and the part is checked again.
4. On the **Mold** tab (or Plugins › MoldCraft), **injection mold**: set **Opens along** to the
   check's pull (Z here) and **Parting** to **Height** with the check's parting height above the
   part's base — the check's parting coordinate minus the part's lowest point along the pull (the
   same number for these parts, which sit on Z 0) — so both plugins work on the same pull and
   parting. The rest can stay default. The reply names what it made, and its checks report any
   draft and undercuts left.

Headless, with the two release zips (the same calls the run above made):

```sh
PLUGINS=$PWD/plugins WORK=$PWD/work        # any folders; WORK is Moldability's approved folder
mkdir -p "$WORK"                           # the approving install needs the folder to exist
# install, the way Install does: a review, then the install with the approvals. Each review
# (dry_run) answers with the two hashes of the package: `approval` (its manifest and component) and
# `archive` (the whole zip). Keep the `approval` each review answers as mold-approval and craft-approval,
# the files the runs below read. Install with --keep-plugin-approvals: the grants then last beyond the
# run that gave them (SolidCraft v0.68.0 docs/plugins.md, Headless use); without it an approval lasts
# for its run only.
solidcraft-cli --plugins-dir "$PLUGINS" exec plugin.install '{"path":"moldability-0.3.3.zip","dry_run":true}'
solidcraft-cli --plugins-dir "$PLUGINS" --keep-plugin-approvals exec plugin.install '{"path":"moldability-0.3.3.zip","approval":"<from the review>","archive":"<from the review>","approve":{"command_groups":["file"],"folders":[{"name":"work-folder-for-step-export","path":"'"$WORK"'","read":true,"write":true}],"memory_mib":512}}'
solidcraft-cli --plugins-dir "$PLUGINS" exec plugin.install '{"path":"solidcraft-mold.zip","dry_run":true}'
solidcraft-cli --plugins-dir "$PLUGINS" --keep-plugin-approvals exec plugin.install '{"path":"solidcraft-mold.zip","approval":"<from the review>","archive":"<from the review>"}'
MOLD=$(cat mold-approval) CRAFT=$(cat craft-approval)
# check a part (the approval hash of each plugin, as installed)
solidcraft-cli --plugins-dir "$PLUGINS" --keep-plugin-approvals exec --in part.sc plugin.run \
  '{"path":"'"$PLUGINS"'/moldability","approval":"'$MOLD'","entry":"check","params":{}}'
# fix the draft, saving the fixed design (--save writes the design the run leaves)
solidcraft-cli --plugins-dir "$PLUGINS" --keep-plugin-approvals exec --in part.sc --save part-fixed.sc plugin.run \
  '{"path":"'"$PLUGINS"'/moldability","approval":"'$MOLD'","entry":"fix-draft","params":{}}'
# check the fixed design again
solidcraft-cli --plugins-dir "$PLUGINS" --keep-plugin-approvals exec --in part-fixed.sc plugin.run \
  '{"path":"'"$PLUGINS"'/moldability","approval":"'$MOLD'","entry":"check","params":{}}'
# the same pull and parting in MoldCraft: pull Z, flat parting at the part's base, on the part
# and on the fixed design
solidcraft-cli --plugins-dir "$PLUGINS" --keep-plugin-approvals exec --in part.sc plugin.run \
  '{"path":"'"$PLUGINS"'/solidcraft-mold","approval":"'$CRAFT'","entry":"injection-mold","params":{"pull":"Z","parting":"height","parting_height":0}}'
solidcraft-cli --plugins-dir "$PLUGINS" --keep-plugin-approvals exec --in part-fixed.sc plugin.run \
  '{"path":"'"$PLUGINS"'/solidcraft-mold","approval":"'$CRAFT'","entry":"injection-mold","params":{"pull":"Z","parting":"height","parting_height":0}}'
```

On a machine whose SolidCraft user folder (`~/Library/Application Support` on the Mac) is not
writable — a sandboxed CI, for instance — point `HOME` at a writable folder before the runs:
SolidCraft keeps the plugins' user data, logs and caches under it. Every MoldCraft run above
finished inside its limits (at most 69 of its 256 host calls, about 1.3 MiB of its 64 MiB).

## The results

Moldability with the defaults (injection, PP, pull +Z, parting at the part's lowest point, z 0):

| Part | Findings | Rating |
|---|---|---|
| `clean` | none | 100, ready |
| `draft` | MOLD-DRAFT x2 (costly: the outside faces at 0.00 deg along +Z, and the inside faces at 0.00 deg), MOLD-CORNER x1 (costly: 8 sharp inside edges) | 82, costly |
| `undercut` | MOLD-UNDERCUT x1 (will_fail: the window's four faces cannot leave the mold along the pull), MOLD-DRAFT x2, MOLD-CORNER x2 | no score: cannot be made as designed |
| `wall` | MOLD-WALL x1 (will_fail: the nominal wall is 0.50 mm, thinner than PP fills), MOLD-DRAFT x2, MOLD-CORNER x1 | no score: cannot be made as designed |

After **Fix draft** (where a draft finding exists; the fixed design is checked again):

| Part | After the fix | Rating |
|---|---|---|
| `clean` | nothing to do: the part has no draft finding | 100 |
| `draft` | no MOLD-DRAFT left; the outside faces measure 0.5000 deg and the inside 1.0000 deg; MOLD-CORNER x1 remains | 92, costly |
| `undercut` | the draft is gone; MOLD-UNDERCUT x1 and MOLD-CORNER x2 remain | cannot be made as designed |
| `wall` | MOLD-WALL remains — and the nominal wall now measures 0.44 mm: the draft taper thinned it; MOLD-CORNER x1 | cannot be made as designed |

MoldCraft **injection-mold** at the same pull and parting (pull Z, parting height 0 — its plane
lands 0.05 mm below the part's base, its tolerance; the rest default):

| Part | MoldCraft's result |
|---|---|
| `clean` | built: cavity and core inserts, a 102.3 x 70.2 x 33.0 mm block; its draft check finds 0.0 % of the surface below 1 deg; no undercuts |
| `draft` | built: a 102.5 x 70.2 x 50.1 mm block; a note says 60.4 % of the part's surface is below 1 deg of draft; no undercuts |
| `undercut` | built: it makes a slide ("Side action 1") that leaves through +Y at the window — near (0.0, 18.8, 11.0), travel 3.5 mm, a 15 deg angle pin — and reports no undercuts left; the draft note says 59.9 % below 1 deg |
| `undercut`, side actions off | built; one undercut left is reported at the window (the +Y wall, x about -4.7); the draft note as above |
| `wall` | built: a 72.2 x 50.1 x 40.1 mm block; the draft note says 61.4 % below 1 deg; no wall-thickness check |

And MoldCraft on the designs after Fix draft:

| Part | MoldCraft's result |
|---|---|
| `draft` fixed | built; 52.4 % of the surface below its 1 deg threshold; at a 0.5 deg threshold, 26.5 % below |
| `undercut` fixed | built; the slide is still made at the window; 49.6 % below 1 deg |
| `wall` fixed | built; 56.1 % below 1 deg |

MoldCraft refused none of the parts: every run built, some with the draft note above as its warning.

## The comparison: the same pull and parting

Both plugins saw the same part at the same pull (+Z) and the same parting height (the part's base:
Moldability's parting is z 0, MoldCraft puts its plane 0.05 mm below it as its tolerance). Each
difference below is checked against the part's own known dimensions.

**The undercut.** The `undercut` part's window is a 10 x 6 mm tunnel through the 2 mm +Y wall
(y 18 to 20), from z 8 to 14. Its four side faces are not all alike: the two vertical ones
(normals ±X) run parallel to the pull, and the top and bottom ones (normals ±Z) face across it.
The window goes through the wall along Y, so only a side action can release it: a mold that only
opens along Z cannot release the window, and PP strips at most 2 % of an undercut (menges p. 447,
in `data/mold/materials.json`): the window traps more than any strip takes. Moldability says
MOLD-UNDERCUT, will_fail — right. MoldCraft, with side actions on (its default), builds a slide that
leaves exactly through +Y at the window and reports nothing left — right, and it builds the standard
fix; with side actions off it reports one undercut left at the window — right again. The two agree,
and neither result is wrong. Our MOLD-SIDE-ACTION (CamCraftLabs#569, `mold check --side-action +y`)
costs the same fix MoldCraft builds.

**The draft.** The `draft` box's walls are square to the pull (0.00 deg). Moldability reports
MOLD-DRAFT x2, costly, score 82; MoldCraft builds the mold and its draft check — one threshold, 1 deg
by default — reports 60.4 % of the surface below it. Both are right about the geometry. After Fix
draft the tools part ways, and the part's dimensions say why: the fix tapers the outside faces to
exactly 0.5000 deg and the inside faces to exactly 1.0000 deg (measured on the fixed design's
faces), which is what our rule asks — outside 0.5 deg, inside 1.0 deg
(`data/mold/rules/MOLD-DRAFT.json`, from Campo, Xometry, Protolabs, Hubs, DARCOM-P 706-314 and
Bayer) — and our re-check passes. MoldCraft's check uses one threshold for every face: the 0.5 deg
outside faces are below its 1 deg, and the inside faces, sitting exactly on a threshold, scatter
around it in its 0.05 mm triangle sampling — its below-threshold area falls from 6374 mm2 at the 1 deg
threshold to 3225 mm2 at a 0.5 deg threshold, although no face measures below 0.5 deg. So MoldCraft
still reports the fixed part as dragging: that is its threshold, not a wrong measurement of the
part, and `draft_angle` is a field you set. Our result on our side is right by the limits we cite,
so no new issue is filed (CamCraftLabs#959 asks for one only for a wrong result on our side).

**The thin wall.** Moldability reports MOLD-WALL, will_fail: the 0.50 mm wall is under PP's
0.635-7.62 mm range (bryce2 p. 257). MoldCraft builds the part without a word: it has no
wall-thickness check — its `wall` field is how much insert surrounds the part, not a check of the
part. That is a difference of scope, not a wrong result on either side; under our PP range the part
fails, and our check says so. After Fix draft the wall measures 0.44 mm — the taper thinned it — and
the finding stays, correctly: the wall needs a redesign, not draft.

**The clean part.** Both say it is ready: Moldability finds nothing, score 100; MoldCraft builds it
with 0.0 % of the surface below 1 deg and no undercuts.

## Can a plugin start another plugin's command?

Yes. SolidCraft 0.68.0 documents and codes it (tag `v0.68.0` of
[tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft), the release the pinned
`solidcraft-cli` comes from):

- A plugin's WIT world gives it `commands.run` — "the app's command surface: the same commands,
  inputs and results its MCP clients get" (`crates/craft-plugin/wit/plugin.wit`, interface
  `commands`).
- "Every command in the MCP catalog is reachable", and the command-group table lists `plugin` —
  "`plugin.*`: inspecting or running plugins" (`docs/plugin-runtime.md`, "Command and data surface").
- The host's group map puts every `plugin.*` command in the `plugin` group — "reviews, installs,
  removes, inspects or runs plugins" (`crates/engine/src/plugin.rs`, `COMMAND_GROUPS` and
  `command_group`) — with two exceptions that need no grant because they read nothing past the
  plugin itself: `plugin.preview` and `plugin.last_failure`.
- A manifest that lists a grouped command without its group is refused when it is read, and a
  refused call is a typed `permission_denied` (`docs/plugin-runtime.md`). The install screen explains
  the group to the user in plain words: "files, designs, application settings or other plugins"
  (`docs/plugins.md`).

So for Moldability to run `solidcraft-mold.injection-mold` — an entry MoldCraft documents in its
README and its `plugin.json` — from its own code, its manifest would have to list `plugin.run` (and
`plugin.inspect`, to get the approval hash the call needs) in `runtime.commands`, ask for `"plugin"`
in `permissions.command_groups`, and the user would have to grant that group at install;
`plugin.run` checks the stored grants against the current manifest on every call, and approvals may
only narrow (`docs/plugin-runtime.md`). Neither released plugin does this today: Moldability 0.3.3
asks only for the `file` group and declares no `plugin.*` command, and MoldCraft 0.7.0 declares
none either. We answered from SolidCraft's documentation and code at the pinned version; we did not
build a cross-plugin demo plugin, so no live cross-plugin call is in the results above.

Since Moldability 0.3.8 the call MoldCraft needs goes the other way and needs no folder:
MoldCraft can call `moldability.check-part` through `plugin.run` (CamCraftLabs#1228), and the
file scope of `plugin.run` that refuses `check` there does not touch it. What the caller needs,
and the reply it gets: [tools/moldability-reply.md](tools/moldability-reply.md).

The values that map, for a part Moldability has checked and fixed:

| Moldability holds | MoldCraft field | Notes |
|---|---|---|
| pull `+z`, or any direction (`pull_xyz`) or a picked face (`pull_pick`) | `pull` | MoldCraft opens along one axis only: `Z`, `Y` or `X`. An axis-aligned pull maps; an arbitrary direction has no field, and for those MoldCraft is the wrong tool. |
| parting, mm along the pull (default the part's lowest point) | `parting`: `height`, `parting_height` (mm from the part's base) | Moldability's parting is a coordinate along the pull (mm); MoldCraft's `parting_height` is the height above the part's base. Pass the check's parting minus the part's lowest point along the pull (for +Z: the plane's z minus the part's lowest z — a part starting at z 10 with the plane at z 15 takes 5, not 15). The subtraction is the right conversion for a positive-axis pull; we ran +Z only, so other axes, signs and directions are untested. At 0 (the base) MoldCraft puts its plane 0.05 mm below it. Moldability's default is `parting_height` 0 at the lowest point; over a rounded lower edge the default is raised (CamCraftLabs#971), so do the same subtraction with the check's `parting`. MoldCraft's other modes (`follow`, `widest`, `middle`, `face`) have no Moldability equivalent — `follow` is their curved parting. |
| gate: edge, fan, tab, tunnel or pin, at a point (`gate`, `gate_at`) | `gate`: `edge` or `direct`; `gate_side`: `auto`, ±X, ±Y, ±Z | Only our edge gate maps: their gate goes in from a side across the opening direction, perpendicular to the pull — with pull Z, `gate_side` ±Z is refused (we ran it), so only `auto`, ±X and ±Y go at a Z pull. Our fan, tab, tunnel and pin gates have no field; only our pin gate uses a three-plate mold. Their `direct` (a sprue straight down into the part's top) is not one of ours. |
| the material's shrinkage (`data/mold/materials.json`; PP 1.0-2.5 %, rees pp. 216, 218; Make mold scales the part by it) | `shrink`, per cent (default 0.5) | Pass the material's value: their default 0.5 % suits ABS-like resins; their own guidance puts PP and PE at 1.5-2 % and nylon at 1.5 %. |
| side actions `+y` or `+y;-x` (a direction you name; MOLD-SIDE-ACTION costs it) | `side_actions` (on or off; `lifter_angle`, default 8 deg) | MoldCraft finds where an insert would lock and builds the slide or lifter itself; there is no direction field, so our named direction has nothing to map to. |
| process (injection, gravity casting, rotational, rubber) and material | separate entries: `injection-mold`, `casting-mold`, `silicone-box`; `density` and `cavity_pressure` for the shot and clamp estimates | No rotational or rubber entry — as in our Make mold, which refuses both. |
| texture depth and faces | none | Texture raises our draft requirement; MoldCraft's draft threshold is one number you set, with no texture field. |

## What this says about our README

The Moldability README says Make mold "does not make a mold with slides or a shaped parting
surface" — and that is exactly what MoldCraft builds: a slide wherever an insert would lock on the
part, and a parting that follows the part's outline. Our run shows the two agreeing on what the
part needs (the window's slide, the draft on the walls) and complementing each other: Moldability
checks and fixes, MoldCraft builds. So yes — our README should point to MoldCraft for slides and
curved partings: a line after the Make mold paragraph of the plugin README
(`release/solidcraft-moldability/repo/README.md`) saying that Make mold builds a two-plate mold
without slides or a shaped parting, and that the MoldCraft plugin (`Cyber-Tec-3D/solidcraft-mold`)
builds molds with slides and an outline-following parting. We did not make that edit here: pointing a
public README at a third-party plugin is the owner's call, and CamCraftLabs#959 keeps any contact
with MoldCraft's author the owner's.

## Silicone molds: the two plugins end to end (CamCraftLabs#961)

MoldCraft builds silicone molds in the design: the skin, the box, the support shell, the ports.
Moldability now has the checks for each end of that work, and both are entries that MoldCraft can
call (the contract: [tools/moldability-reply.md](tools/moldability-reply.md)).

| When | Entry | What MoldCraft gets |
|---|---|---|
| Before it builds, on the part | `check-part` with `process: "resin-silicone"`, the `pull` (the way the mold lifts off) and the silicone | Trapped air in both pours with its faces (RESIN-AIR), the stretch that lets the part out beside the elongation at break of the silicone and of a backing (RESIN-STRETCH), and under `silicone` the numbers: pockets, air, level roofs, the most stretch, and the bubbles of the silicone and of what is cast |
| After it built, on the mold | `check-mold` with the names of the master, the silicone, the inserts, the halves of the shell and the part | The thinnest silicone and the silicone to an opening, each insert's distance to the part and its cover (RESIN-INSERT), the scale of the master beside the shrinkage (RESIN-SCALE), and whether each half of the support shell comes off, with what stands in its way and how far (RESIN-SHELL) |

What fits what, by MoldCraft's own commands:

- **Silicone mold, silicone box:** `check-part` first. A pocket that faces down in the chosen
  direction is the reason to turn the part or add a vent in the ports; the stretch says whether a
  one-piece skin comes off or the mold must split. With `all_directions` the reply has the trapped
  air of each pour for each of the six axes, so the two ways up (`pull` for the silicone pour,
  `fill_up` for the casting) can each be chosen before anything is built. Once the mold stands in
  the design, **Check part** with the silicone process checks the part and the mold together
  ([moldability-plugin.md](moldability-plugin.md)).
- **Mold ports:** `silicone.vents` in the reply of `check-part` has the highest point of each pocket
  of trapped air, in the coordinates of the design, with the pour that it belongs to. That is where
  a vent lets the air out.
- **Amounts:** `silicone.amounts` has the volume of the part and, with the box and the densities,
  the grams of silicone and of what is cast.
- **Support shell:** `check-mold` with `shell` and `shell_pulls`. A place of the silicone that
  reaches over a half is given with its depth, which is how far the skin must give or the shell
  must be cut back.
- **Inserts and rigid cores:** `check-mold` with `inserts`: one that touches the part or has no
  silicone towards the cavity is a finding.
- **Shrinkage:** `check-mold` with `part` and `shrink`. A material that grows (Jesmonite AC100,
  0.15 %) takes a `shrink` below 0, so the master must be smaller.

In Moldability's own panel the user sees the same checks of the part with the process **Resin
casting into silicone**, and the advice for the pour in the tab **Pour**.

**Not tried yet:** neither entry has been called from MoldCraft with these parameters. Both run in
SolidCraft headless in Moldability's own test cases (`check-part-silicone.json`,
`check-mold*.json`), on the fluted cup and on a made-up mold. The first run of both plugins
together belongs here, with its results, as the runs above.

## Provenance

MoldCraft ran as a released plugin (the v0.7.0 zip above); none of its code, text or pictures is
copied — its field names are quoted as identifiers, and its behaviour here is described from our own
runs in our own words. SolidCraft's plugin documentation and code are cited at tag `v0.68.0` of
tangency-labs/solidcraft. The part scripts are ours (`tools/mold-parts`); the rule limits and the
material values are ours with their cited sources (`data/mold/rules/MOLD-DRAFT.json`,
`data/mold/materials.json`). Every reply of every run above is kept as JSON from the headless run.
