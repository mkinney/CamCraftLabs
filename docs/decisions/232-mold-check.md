---
issue: 232
summary: "mold check: crate `mold` (CLI and MCP `check_part`) on machinability's reader and geometry; ten `MOLD-*` rules in the shared form from the CamCraftLabs#231 table `data/mold/rules.json` (its checked sources and pages, plus `limits` on the ten rules) and the plastics of `materials.json` (`wall`, `strip_undercut`); one flat parting plane; wall = the inward ray where the face it meets faces back and the empty ball is at least half of it (the min of ray and ball is the section MOLD-THICK uses), nominal = median; added draft offered as a SolidCraft `solid.draft` step; nine test parts from SolidCraft scripts with expected findings, SolidCraft output stored (see the next row)"
---

## CamCraftLabs#232 - mold check: rules, findings and test parts

**Decided.**

- A new workspace crate `mold` with `mold check` and an MCP tool `check_part`. It reuses machinability's reader (STEP through the OpenCascade container, SolidCraft designs through SolidCraft headless), its mesh, ray casting, surface samples and cylinder groups. It adds no new outside dependency.
- Findings use the shared form (CamCraftLabs#34) with `tool: "mold"` and the ten rule ids of the issue. The JSON form of a check adds `nominal_wall`, `parting`, `marks` (faces and point per finding, same order as the findings) and `draft_script`.
- The rules come from the one rule table of CamCraftLabs#231, `data/mold/rules.json` (machinability's form plus numbers, processes, a source registry and open questions; pages re-checked there). The ten rules of this check add a `limits` map that the checks read by name; each limit lies within the numbers of its rule, except MOLD-THICK's 0.6, which its `why` marks as our own choice. The wall range and strip limit of a plastic are the `wall` and `strip_undercut` values of its row in `data/mold/materials.json`. (Before CamCraftLabs#231 merged, this PR had its own smaller tables; the merge of main folded them into the #231 tables, so there is one table of each.)
- One flat parting plane, square to the pull, at the lowest point unless it is given. Each sample's way out is +pull above the plane and -pull below it.
- Wall thickness at a sample is the inward ray, and it counts only where the surface the ray meets faces back at the sample (within about 45 degrees) and the largest empty ball is at least half of the ray. The smaller of the ray and the ball is the *section*, which MOLD-THICK uses. The nominal wall is the median of the wall measures.
- The offered draft is a SolidCraft `solid.draft` step. Its parameters are `faces` (a point on each face), `angle` (the limit), `neutral` (the parting plane as origin and normal) and `pull`. The step is the first suggestion of each MOLD-DRAFT and MOLD-DRAFT-TEXTURE finding, and `--draft-script` writes all of them as one command script.
- Nine test parts, each made by a SolidCraft command script in `tools/mold-parts/` and listed with its expected findings in `data/mold/expected.json`, as machinability does.
  - The SolidCraft output (`make.sh`) could not be made in this job. The STEP and reader files in `data/mold/parts/` therefore come from a Python stand-in with the same shapes, and the parts stay in `AWAITING_OUTPUT` until the output is stored (the same path the machinability parts took, CamCraftLabs#33).
  - CI reads the STEP files through the real reader in the `machinability-step` job.

**Why.** The issue asks for findings in the shared form, reuse of the machinability code, test parts from SolidCraft scripts with expected findings in a file, and draft offered as a `solid.draft` step. Other tools (the mold maker of CamCraftLabs#233 to #238, and the web page) will read the rule ids, the `limits` keys and the JSON form, so these are a data form that others depend on.

- Near a drafted edge the inward ray meets a slanted face and reads a wedge, not a wall. Without the faces-back test, the 2 deg drafted plate gave a false MOLD-WALL-UNIFORM. The ball also keeps a ray that runs along a wall or an edge from counting as a wall.
- The rule table keeps machinability's form, so its source check and page rendering apply unchanged.

**Dropped.**

- A medial-axis or voxel thickness: it needs more code or a dependency for the same answer on these parts.
- A parting line found from silhouettes, and side actions: those belong to the mold maker issues.
- Rib spacing, and bosses merged into walls: they are listed as limits in `docs/mold.md`.
- Limits written in the code instead of the table: the table is what CamCraftLabs#231 checks.

**Cost to change.**

- Renaming a rule id or a `limits` key changes `rules.json`, the checks that read it, `expected.json` and the tests; the `sources` test fails on a key that no code reads.
- Changing the JSON form changes the MCP and CLI output, which other tools read.
- Storing the SolidCraft output is additive: run `tools/mold-parts/make.sh`, empty `AWAITING_OUTPUT`, and run the opt-in lane.
