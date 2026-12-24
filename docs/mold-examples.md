# Mold example parts (CamCraftLabs#970)

A small set of our own parts, one per kind of mold, each with a known right answer. They are for
tests, for the docs, and for users who want something to try. The command scripts are
[`tools/mold-examples/`](../tools/mold-examples); each is built headless with the SolidCraft CLI
(`solidcraft-cli`), and its known volume is checked by `crates/mold/tests/examples_970.rs`. All were
built with SolidCraft 0.68.0. The reader output (`.brep.json`), the mold check findings and the
pictures are stored with the parts.

| Part | Volume, cm3 | Picture | Kind of mold | What the check says | Script | Design |
|---|---|---|---|---|---|---|
| `medallion` | 13.07 | [picture](images/mold-examples/medallion.svg) | open-face mold (plaster, resin, wax) | one-piece, no undercut along +Z; the 9 findings are the injection-specific ones (boss, draft, wall) | [json](../tools/mold-examples/medallion.json) | [sc](../tools/mold-examples/designs/medallion.sc) |
| `fluted-cup` | 93.77 | [picture](images/mold-examples/fluted-cup.svg) | one-piece silicone with a core | no trapped air in either pour (`mold air`: silicone with the mouth up, cast with the mouth down); the core taper check comes with [CamCraftLabs#961](https://github.com/mkinney/CamCraftLabs/issues/961); the picture marks the default check's findings | [json](../tools/mold-examples/fluted-cup.json) | [sc](../tools/mold-examples/designs/fluted-cup.sc) |
| `bottle-shape` | 97.83 | [picture](images/mold-examples/bottle-shape.svg) | two-part silicone or casting mold, split through the axis | one undercut along Z at the neck (`--parting 26.2`, the widest section); none when split through the axis (`--pull +x` or `+y`, `--parting 0`) | [json](../tools/mold-examples/bottle-shape.json) | [sc](../tools/mold-examples/designs/bottle-shape.sc) |
| `flanged-pipe` | 54.16 | [picture](images/mold-examples/flanged-pipe.svg) | sand casting with a core | the sand-casting check: no draft on the pattern or the core (2 findings), the shrinkage and machining notes; bore 16 mm, 60 mm long, core length to diameter 3.75 | [json](../tools/mold-examples/flanged-pipe.json) | [sc](../tools/mold-examples/designs/flanged-pipe.sc) |
| `float` | 138.75 | [picture](images/mold-examples/float.svg) | cold rotocasting | splits at mid height with no undercut; the rotational check finds none, and no sharp corner ([CamCraftLabs#1064](https://github.com/mkinney/CamCraftLabs/issues/1064)) | [json](../tools/mold-examples/float.json) | [sc](../tools/mold-examples/designs/float.sc) |
| `housing-side-hole` | 11.18 | [picture](images/mold-examples/housing-side-hole.svg) | injection mold with a side action | one undercut along Z (`--pull -z`, the open side down): the 8 mm hole in the side, and a side action (`--side-action -y`) forms it; wall 2 mm; no draft, so the draft findings are right | [json](../tools/mold-examples/housing-side-hole.json) | [sc](../tools/mold-examples/designs/housing-side-hole.sc) |
| `grooved-ring` | 34.08 | [picture](images/mold-examples/grooved-ring.svg) | demolding a silicone sleeve | [`mold stretch`](tools/mold-stretch.md): the silicone must stretch by at least 25.0 % (32 to 40 mm diameter); the picture marks the default check's findings | [json](../tools/mold-examples/grooved-ring.json) | [sc](../tools/mold-examples/designs/grooved-ring.sc) |
| `blind-pocket` | 56.40 | [picture](images/mold-examples/blind-pocket.svg) | trapped air | `mold air`: 3.60 cm3 of trapped air when the silicone is poured with the pocket facing down, none with `--silicone-up -z`; the picture marks the default check's findings | [json](../tools/mold-examples/blind-pocket.json) | [sc](../tools/mold-examples/designs/blind-pocket.sc) |

The parts are plain shapes on purpose. More can follow, for example a part with a living hinge or a
two-material mold.

## Building them

`tools/mold-examples/make.sh` turns each script into its STEP, its SolidCraft design and the reader
output, like `tools/mold-parts/make.sh`:

```sh
sh tools/mold-examples/make.sh            # every part, or name some: sh tools/mold-examples/make.sh float
```

It needs the SolidCraft headless CLI (`solidcraft-cli` on PATH, or `SOLIDCRAFT=<command>`) and the
STEP reader (`MACHINABILITY_READER="<python> <path>/step_to_json.py"` with OCP installed, or docker
with `tools/step-reader` built). The STEP is the gate; the design zip stores SolidCraft's model
cache, whose bytes change from run to run.

`cargo test -p mold` checks the scripts are well formed and the stored reader output gives each
part's expected findings, and for every part its known volume. With the SolidCraft headless CLI available,
`MOLD_SOLIDCRAFT_TESTS=1 cargo test -p mold --test examples_970` builds each part and checks its
volume against the known answer. CI does not have SolidCraft, so that lane runs where SolidCraft is.
With a reader (docker with `tools/step-reader` built, or `MACHINABILITY_READER`),
`MOLD_DOCKER_TESTS=1 cargo test -p mold --test examples_970` checks the stored reader output
against a fresh read of each STEP. The CI `machinability-step` job runs that lane too (CamCraftLabs#970).

## The mold check

The mold check of each part, from its stored reader output
(`data/mold/examples/<name>.brep.json`); `data/mold/examples/expected.json` stores the settings and
the expected findings, and `crates/mold/tests/examples_970.rs` checks them in every CI. The
pictures are `mold render` of the same parts, committed under
[`docs/images/mold-examples/`](images/mold-examples):

```sh
cargo run -p mold -- render data/mold/examples/float.brep.json --process rotational --material hdpe --parting 40 > docs/images/mold-examples/float.svg
```

The findings were compared with the table of
[CamCraftLabs#970](https://github.com/mkinney/CamCraftLabs/issues/970) when they were stored (the
notes under the table) and again by a second reviewer ([the second look](#the-second-look)). A wrong
result gets its own issue. The trapped air of the silicone parts is checked by `mold air`; the silicone
rheology (CamCraftLabs#961) is not in the tool yet.

| Part | Check | Findings |
|---|---|---|
| `medallion` | default, `--pull +z` (the open-face block: flat back on the table) | `MOLD-BOSS` 1, `MOLD-CORNER` 1, `MOLD-DRAFT` 2, `MOLD-WALL-UNIFORM` 4, `MOLD-WALL-VAR` 1; no `MOLD-UNDERCUT` |
| `fluted-cup` | `mold air` | no trapped air; the default check's 5 findings are injection-specific; the silicone rheology is still to come (CamCraftLabs#961) |
| `bottle-shape` | `--pull +z --parting 26.2` (the widest section) | `MOLD-UNDERCUT` 1 (the neck, 48.89 %), `MOLD-WALL` 1, `MOLD-WALL-UNIFORM` 2 |
| `bottle-shape` | split through the axis, `--pull +x --parting 0` and `--pull +y --parting 0` | the same for both: `MOLD-DRAFT` 1 (the flat ends), `MOLD-WALL` 1, `MOLD-WALL-UNIFORM` 5; no `MOLD-UNDERCUT` |
| `flanged-pipe` | `--process gravity-sand --material aluminium-a356` | `CAST-DRAFT-SAND` 2, `CAST-DRY` 1, `CAST-MACHINING` 1, `CAST-SHRINK` 1, `MOLD-CORNER` 1, `MOLD-UNDERCUT` 1 (the space between the flanges), `MOLD-WALL-UNIFORM` 6 |
| `float` | `--process rotational --material hdpe --parting 40` (the split at mid height) | `MOLD-DRAFT` 1 (the straight cylinder, 0 deg); no undercut, no sharp corner |
| `housing-side-hole` | `--pull -z` | `MOLD-CORNER` 1, `MOLD-DRAFT` 2, `MOLD-HOLE-EDGE` 1, `MOLD-UNDERCUT` 1 (the side hole alone), `MOLD-WALL-UNIFORM` 4; nominal wall 2.0 mm |
| `housing-side-hole` | with a side action, `--pull -z --side-action -y` | the same, with `MOLD-SIDE-ACTION` 1 in place of `MOLD-UNDERCUT`; score 60 |
| `grooved-ring` | `mold stretch` (the part leaves along -Z) | `RESIN-STRETCH` 1: at least 25.0 % over a groove 4 mm deep; the default check's 9 findings are injection-specific |
| `blind-pocket` | `mold air` | `RESIN-AIR` 1 (3.60 cm3, 12 mm high); the default check's 5 findings are injection-specific |

Notes on the comparison with the issue's table:

- `medallion`: the issue asks for "flat back on the table; one-piece, no undercut along +Z" — the
  check gives no undercut with the parting plane at the flat back. The boss, draft and wall
  findings are the injection rules on an open-face part; the raised center reads as a solid boss.
  `MOLD-WALL-UNIFORM` gives 4 rows: the step at the inner edge of the rim seen from the top
  (6.00 to 4.00 mm over 2.57 mm), the step of the raised center (5.60 to 4.00 mm), the taper of
  the rim wall along its fillet (3.02 to 2.44 mm over 1.71 mm), and the rim step seen from the
  flat back (6.00 to 4.00 mm over 1.57 mm). The taper of the rim wall has kept its own row since
  [CamCraftLabs#1059](https://github.com/mkinney/CamCraftLabs/issues/1059); before it, the
  distance-only join hid it inside the rim row.
- `bottle-shape`: the issue asks for "undercut along Z at the neck; none when split along X or Y" —
  with the parting plane at the widest section (26.2 mm) the check gives the neck undercut along +Z
  (14 mm lip over the 9.43 mm neck). The default plane is at the base; the belly over the narrower
  base then counts too, and its 68 % hides the neck. There is none with the parting plane through the axis
  (`--pull +x` or `+y` with `--parting 0`, the clamshell split). All three checks are in
  `expected.json` and tested. With the default parting plane at
  the lowest point a lateral pull flags the back faces, as it does for any part.
- `flanged-pipe`: the issue gives no metal; the check runs aluminium A356 (a sand-casting default).
  The core is 16 mm bore, 60 mm long, length to diameter 3.75, as the issue says. The sand-draft
  findings are the pattern without draft, as a sand casting part has. The undercut is the space
  between the two flanges: the pull runs along the pipe. With the split through the axis
  (`--pull +x --parting 0`) those faces are free, and only the bore (the core) and the bolt holes
  are held.
- The undercuts are held to their place, not only counted: `held` in `expected.json` names the faces
  and the height of each one.
- `float`: the issue asks for "outside only matters; splits at mid height with no undercut" — with
  the parting plane at mid height the check gives no undercut and no sharp corner. The one finding
  is `MOLD-DRAFT` on the straight cylinder, which has no draft: the rotational check reuses the
  draft rule of the injection check on the outside skin (as for the square box of
  `crates/mold/tests/rotational.rs`). Until
  [CamCraftLabs#1064](https://github.com/mkinney/CamCraftLabs/issues/1064) the check gave a false
  `MOLD-STRIP` of 0.05 % on the cylinder, which also hid the draft finding (a held face gets no
  draft finding), and a false `ROTO-CORNER` on the tangent edges of the 18 mm end rounds.
- `housing-side-hole`: the issue asks for "one undercut along Z: the 8 mm hole in the side; wall
  2 mm; no draft, so draft findings are right" — the housing is open at the bottom, so
  it is pulled along -Z. The check then gives one undercut, the side hole alone (4.94 %), the 2 mm
  wall and the draft findings of the outside and the inside. With a side action along -Y the hole is
  `MOLD-SIDE-ACTION` and the part can be made. With `--pull +z` the parting plane is at the open
  edge and the whole cavity counts as held; that is the wrong pull for this part.
- `fluted-cup`, `blind-pocket`: the trapped air is checked by `mold air` (`crates/mold/tests/air.rs`).
  `grooved-ring`: the demolding stretch is checked by [`mold stretch`](tools/mold-stretch.md). The
  silicone rheology is [CamCraftLabs#961](https://github.com/mkinney/CamCraftLabs/issues/961).

## Used by CamCraftLabs#961

The silicone checks of CamCraftLabs#961 take these parts as their known answers:

- `grooved-ring` (a ring groove with a known stretch) and `fluted-cup` (the synthetic fluted cup of
  [CamCraftLabs#966](https://github.com/mkinney/CamCraftLabs/issues/966)): the demolding stretch,
  `crates/mold/tests/stretch.rs`. The cup's mold stretches only over the 1 mm rounded edge at its
  open side, by at least 3.3 %, and the 1.5 degree core leaves freely.
- `blind-pocket` (a blind pocket facing down) and `fluted-cup`: the trapped air.

## The second look

On 2026-12-23 a second reviewer, an agent that had not stored the results, compared each part with
the table of CamCraftLabs#970. It is not a confirmation by the owner.

| Part | Worked out apart from the check | Stored result | Agrees |
|---|---|---|---|
| all | six volumes from the numbers in the scripts (`crates/mold/tests/examples_970_review.rs`): 13.07, 54.16, 138.75, 11.18, 34.08, 56.40 cm3; the bottle and the cup have a spline and flutes and were not worked by hand | the volumes of the table | yes, to 0.01 cm3 |
| `medallion` | every section above the flat back lies inside the one below it, so nothing holds along +Z | no undercut | yes |
| `bottle-shape` | hulls of the sections: the 14 mm lip over the neck is 48.4 % | undercut at the neck, 48.89 %; none along X or Y | yes |
| `flanged-pipe` | 60 / 16 = 3.75; the 15 mm pipe between two 27 mm flanges holds along the pipe | undercut on the pipe and the two inner flange sides | yes |
| `float` | widest from 18 to 62 mm, so a split at 40 mm frees both halves; the straight side has no draft | no undercut; one draft finding | yes |
| `housing-side-hole` | walls (60 - 56) / 2 = 2 mm; the hole is the only face across the pull | undercut on the hole alone; wall 2.0 mm; draft findings | yes |
| `grooved-ring` | 40 / 32 - 1 = 25 % | at least 25.0 % | yes |
| `blind-pocket` | 20 x 15 x 12 mm = 3.6 cm3 under the silicone poured with the pocket down | none stored by this set | the table says "silicone or resin"; in the filled mold the pocket is a silicone core, so only the silicone pour can trap that air |

One number was wrong in a right finding: `MOLD-BOSS` gives the raised center of the medallion as
0.6 mm high, and it is 1.6 mm ([CamCraftLabs#1112](https://github.com/mkinney/CamCraftLabs/issues/1112)).

## The pipe spool: a worked sand casting with a published answer

[`tools/mold-examples/pipe-spool/`](../tools/mold-examples/pipe-spool) is the cast iron pipe spool of
the US Navy *Patternmaker 3 & 2* course (NAVTRA 10578-C, figure 14-2), built headless with its split
pattern, core, core box, sand halves and flask. Its casting is 983.6 cm3, the same as by hand. See
its [README](../tools/mold-examples/pipe-spool/README.md) for the sources and what is still needed
(sprue, runner, gates, risers, vents). The material table has no cast iron yet, so the spool is a
worked example of the build rather than a checked part; `flanged-pipe` is the sand casting part of
the table.

`crates/mold/tests/pipe_spool_970.rs` checks the three generated scripts in every CI: they match
what `make_pipe_spool.py` writes byte for byte, and they stay within the known SolidCraft commands.
With SolidCraft headless (`MOLD_SOLIDCRAFT_TESTS=1`, the lane of the eight parts) the same test
builds all three and checks the casting against the published 983.6 cm3.
