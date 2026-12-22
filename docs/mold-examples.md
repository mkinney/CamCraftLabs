# Mold example parts (CamCraftLabs#970)

A small set of our own parts, one per kind of mold, each with a known right answer. They are for
tests, for the docs, and for users who want something to try. The command scripts are
[`tools/mold-examples/`](../tools/mold-examples); each is built headless with the SolidCraft CLI
(`solidcraft-cli`), and its known volume is checked by
`crates/mold/tests/examples_970.rs`. All were built with SolidCraft 0.68.0.

| Part | Volume, cm3 | Kind of mold | What the check says | Script | Design |
|---|---|---|---|---|---|
| `medallion` | 13.07 | open-face mold (plaster, resin, wax) | flat back on the table; one-piece, no undercut along +Z | [json](../tools/mold-examples/medallion.json) | [sc](../tools/mold-examples/designs/medallion.sc) |
| `fluted-cup` | 93.77 | one-piece silicone with a core | cast mouth down: no trapped air; core taper 1.5 degrees (script from [CamCraftLabs#966](https://github.com/mkinney/CamCraftLabs/issues/966)) | [json](../tools/mold-examples/fluted-cup.json) | [sc](../tools/mold-examples/designs/fluted-cup.sc) |
| `bottle-shape` | 97.83 | two-part silicone or casting mold, split through the axis | undercut along Z at the neck; none when split along X or Y | [json](../tools/mold-examples/bottle-shape.json) | [sc](../tools/mold-examples/designs/bottle-shape.sc) |
| `flanged-pipe` | 54.16 | sand casting with a core | bore 16 mm, 60 mm long: core length to diameter 3.75; by hand 54.162 cm3 | [json](../tools/mold-examples/flanged-pipe.json) | [sc](../tools/mold-examples/designs/flanged-pipe.sc) |
| `float` | 138.75 | cold rotocasting | outside only matters; splits at mid height with no undercut | [json](../tools/mold-examples/float.json) | [sc](../tools/mold-examples/designs/float.sc) |
| `housing-side-hole` | 11.18 | injection mold with a side action | one undercut along Z: the 8 mm hole in the side; wall 2 mm; no draft, so draft findings are right; by hand 11.182 cm3 | [json](../tools/mold-examples/housing-side-hole.json) | [sc](../tools/mold-examples/designs/housing-side-hole.sc) |
| `grooved-ring` | 34.08 | demolding a silicone sleeve | groove 4 mm deep: 32 to 40 mm diameter is a 25 % stretch; by hand 34.080 cm3 | [json](../tools/mold-examples/grooved-ring.json) | [sc](../tools/mold-examples/designs/grooved-ring.sc) |
| `blind-pocket` | 56.40 | trapped air | silicone or resin poured with the pocket facing down traps up to 20 x 15 x 12 mm = 3.6 cm3 of air; none when the pocket faces up; by hand 56.400 cm3 | [json](../tools/mold-examples/blind-pocket.json) | [sc](../tools/mold-examples/designs/blind-pocket.sc) |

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

`cargo test -p mold` checks the scripts are well formed and the known volumes are stored. With the
SolidCraft headless CLI available, `MOLD_SOLIDCRAFT_TESTS=1 cargo test -p mold --test examples_970`
builds each part and checks its volume against the known answer. CI does not have SolidCraft, so that
lane runs where SolidCraft is.

## The mold check and the pictures

The mold check findings and the rendered pictures read the STEP reader output
(`data/mold/examples/<name>.brep.json`), which `make.sh` writes when a reader is available. Until
then the parts carry their STEP and design only, so the findings and the pictures are not stored yet.
The site's mold example pages (`scripts/site/moldability_examples.py`) are made from `mold render`,
so they follow the reader output too.

The process each part is checked under is a proposal below; the mold check findings and the process
choice need a person to compare them with the table before they are stored as expected output
(CamCraftLabs#970, "a person or a second reviewer"). A wrong result gets its own issue.

| Part | Suggested process |
|---|---|
| `medallion` | `gravity-plaster` (the open-face block; the resin and wax casts use the same block) |
| `fluted-cup` | `resin-silicone` (CamCraftLabs#966 casts this cup with `--process resin-silicone`) |
| `bottle-shape` | `resin-silicone` (two-part silicone) |
| `flanged-pipe` | `gravity-sand` |
| `float` | `rotational` |
| `housing-side-hole` | `injection` (with a side action for the 8 mm hole) |
| `grooved-ring` | `resin-silicone` (the demolding stretch is CamCraftLabs#961) |
| `blind-pocket` | `resin-silicone` (the trapped air of the pour) |

## Used by CamCraftLabs#961

The parts for silicone, trapped air and stretch are the ones CamCraftLabs#961 needs for its tests:
`blind-pocket` (a blind pocket facing down, trapped air), `grooved-ring` (a ring groove with a known
stretch) and `fluted-cup` (the synthetic fluted cup of [CamCraftLabs#966](https://github.com/mkinney/CamCraftLabs/issues/966)).
They are available here as the scripts and data above.

## The pipe spool: a worked sand casting with a published answer

[`tools/mold-examples/pipe-spool/`](../tools/mold-examples/pipe-spool) is the cast iron pipe spool of
the US Navy *Patternmaker 3 & 2* course (NAVTRA 10578-C, figure 14-2), built headless with its split
pattern, core, core box, sand halves and flask. Its casting is 983.6 cm3, the same as by hand. See
its [README](../tools/mold-examples/pipe-spool/README.md) for the sources and what is still needed
(sprue, runner, gates, risers, vents).
