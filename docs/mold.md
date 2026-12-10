# mold check

`mold check` reads a part and a pull direction and reports what will make the part hard or impossible to injection mold. The findings use the shared form (CamCraftLabs#34). Issue: CamCraftLabs#232; parent CamCraftLabs#226; research and rule list: [decisions/226-mold-research.md](decisions/226-mold-research.md).

It reuses machinability's code: the reader (STEP through the OpenCascade container, SolidCraft designs through SolidCraft headless, or a stored reader `.json`), the mesh and ray casting, the surface samples, the cylinder groups, and the rule form of `data/machinability/rules.json`.

## Use

```sh
docker build -t camcraftlabs-step-reader tools/step-reader    # once, for STEP files
cargo build --release -p mold
target/release/mold check data/mold/parts/strip.step
target/release/mold check part.step --pull -y --parting 12 --material abs --texture 0.05:F3,F7
target/release/mold check data/mold/parts/draft.step --draft-script draft.json
target/release/mold mcp        # MCP server on stdio, tool check_part
```

| Option | Meaning | Default |
|---|---|---|
| `--pull` | The way the moving half leaves the part: `+z`, `-x`, `y` ... or `X,Y,Z` | `+z` |
| `--parting` | Height of the flat parting plane along the pull, in mm | the lowest point of the part |
| `--material` | `pp`, `hdpe`, `ldpe`, `ps` or `abs` (`data/mold/materials.json`) | `pp` |
| `--texture` | Texture depth in mm, and optionally the textured faces: `0.05` or `0.05:F3,F7` | no texture |
| `--format` | `text`, `json` or `markdown` | `text` |
| `--draft-script` | Write the offered draft as a SolidCraft command script (`{"note", "commands"}` of `solid.draft` steps); an error if there is no draft finding | none |

The MCP tool `check_part` takes `path`, `pull` (a string or `[x, y, z]`), `parting`, `material`, `texture_depth` and `texture_faces`, and returns the JSON form: `report` (the findings), `nominal_wall`, `parting`, `marks` (rule, faces and point of each finding, in the same order) and `draft_script`.

Exit code 2 means an error (a file that cannot be read, a bad option). Findings do not change the exit code.

## Rules

The rules, their texts, sources and limits are in `data/mold/rules.json`, the rule table of CamCraftLabs#231 (its pages re-checked from the books there). The ten rules below carry a `limits` map that the part check reads by name; the other rules of the table are not checked on a part yet. A test reads every limit key from the code, so no limit in the table is unused. The plastics' wall range and strip limit are the `wall` and `strip_undercut` values of the plastic rows of `data/mold/materials.json`.

| Rule | Fires when | Limit (rules.json) |
|---|---|---|
| `MOLD-DRAFT` | A face along the pull has less draft than the limit. Inside (core) faces are told apart from outside (cavity) faces by a sideways ray that meets the part again. One finding per group; its first suggestion is the `solid.draft` step | outside 0.5 deg, inside 1.0 deg |
| `MOLD-DRAFT-TEXTURE` | As MOLD-DRAFT, on textured faces, with the texture's extra draft added | 1.5 deg more per 0.025 mm of texture depth |
| `MOLD-UNDERCUT` | Part of the part is held: a ray from a sample along its way out (+pull above the parting plane, -pull below) meets the part again. Held faces are grouped by connectivity. Per cent undercut is above the material's strip limit | will fail |
| `MOLD-STRIP` | As MOLD-UNDERCUT, with a per cent undercut under the material's strip limit, so the part can be pushed off | `strip_undercut` of the material |
| `MOLD-WALL` | The nominal wall is outside the material's wall range, or faces are thinner than its minimum | `wall` of the material |
| `MOLD-WALL-UNIFORM` | The wall steps from one thickness to another faster than the taper limit: the change happens within less than 3 x the change | taper 3 : 1 |
| `MOLD-THICK` | A section is much thicker than the nominal wall (a sink and void risk) | wall above nominal / 0.6 (our own choice: the upper end of the Protolabs guide's neighbouring walls 40-60 %, research file section 2.1; not from the cited books) |
| `MOLD-CORNER` | A sharp inside corner, or an inside radius below the limit | 0.5 x nominal wall, at least 0.8 mm |
| `MOLD-RIB` | A rib (two opposite flat faces on a common face) is too thick or too tall for the nominal wall | thickness 0.6 x T, height 5 x T |
| `MOLD-BOSS` | A boss (a round convex cylinder standing on a face) has a wall, from its outside to its core hole, thicker than the limit | 0.6 x T |

### How the thickness is measured

The part is sampled on its surface (one sample per cell of the spacing; spacing at least 1 mm, coarser on big parts so that there are about 6000 samples). At each sample:

- the **ray** thickness is the length of the ray into the part, along the inward normal, to the first face that faces back;
- the **ball** thickness is the diameter of the largest ball that touches the sample and holds no other sample.

A wall measure counts where the hit face faces back (the two normals oppose by 0.7 or more) and the ball is at least half the ray. The section is the smaller of the two. The **nominal wall** is the median of the wall measures. Near drafted or sloped edges the ray meets a slanted face and reads a wedge; the faces-back test keeps those samples from reading as a thickness change.

### Limits of the geometry

- One flat parting plane, square to the pull. Side actions and stepped parting lines are not modelled.
- Rib spacing (ribs too close together) is not checked.
- A boss merged with a wall or rib is not found as a boss; it can show as MOLD-THICK.
- Thickness and draft come from samples: a face smaller than the spacing can be missed.

## Test parts

`data/mold/parts/` holds nine test parts as STEP and reader output (`.brep.json`). `data/mold/expected.json` gives the findings each part must give (a count per rule, and the nominal wall range). Together they make every rule fire; `clean` gives none.

| Part | Shape | Makes fire |
|---|---|---|
| `clean` | Plate 60 x 40 x 3 with 2 deg draft all round | nothing; with a 0.05 mm texture, MOLD-DRAFT-TEXTURE |
| `draft` | Open box 60 x 40 x 20, wall 2, no draft | MOLD-DRAFT (inside and outside) |
| `undercut` | The open box with a window in one side | MOLD-UNDERCUT |
| `strip` | Square tube with a bead round the outside near the top | MOLD-STRIP (1.5 %, under the 2 % of PP) |
| `wall` | Open box 30 x 20 x 10, wall 0.5 | MOLD-WALL |
| `wall_uniform` | Plate that steps from 3 mm to 2 mm | MOLD-WALL-UNIFORM |
| `thick` | Plate 2 mm thick with a solid block 10 x 10 x 8 | MOLD-THICK |
| `rib` | Plate with a rib 2 thick and 12 high | MOLD-RIB (thickness and height) |
| `boss` | Plate with a boss R6 and a hole R1.5 | MOLD-BOSS |

Each part is made by a SolidCraft command script in `tools/mold-parts/<name>.json`. `tools/mold-parts/make.sh` runs SolidCraft headless (`solidcraft-cli`) on each script and stores the STEP, the reader output and the design under `data/mold/solidcraft/`, as `tools/machinability-parts/make.sh` does for machinability. Until that output is stored, the parts in `data/mold/parts/` are made by the stand-in `tools/mold-parts/make_parts_plain.py` (Python standard library, the same shapes), and `crates/mold/tests/solidcraft.rs` lists the parts in `AWAITING_OUTPUT`.

## Tests

`cargo test -p mold` runs:

- `parts`: each part gives its expected findings; the parts make every rule fire;
- `behaviour`: what the pull, the parting plane, the material and the texture change, the `solid.draft` step (its points lie on the finding's faces, its angle, neutral plane and pull), an inside fillet below the limit, the parsing of the options;
- `cli`, `mcp`: the command, its formats and errors, and the MCP server;
- `sources`: the rule table holds the ten rules with sources, the material table is whole, every limit is used;
- `solidcraft`: every part has a script and a SolidCraft output or is listed as awaiting it; the scripts use only known SolidCraft commands; the stored output gives the expected findings.

Two lanes are opt-in:

- `MOLD_DOCKER_TESTS=1 cargo test -p mold --test step_reader` reads each STEP file through the reader container and checks the findings, and that the stored `.brep.json` matches a fresh read. CI runs it in the `machinability-step` job.
- `MOLD_SOLIDCRAFT_TESTS=1 cargo test -p mold --test solidcraft` runs SolidCraft headless on every script and design.
