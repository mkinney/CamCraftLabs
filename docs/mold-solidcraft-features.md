# SolidCraft features the mold tool needs

CamCraftLabs#238 (parent CamCraftLabs#226). Section 6.3 of [decisions/226-mold-research.md](decisions/226-mold-research.md) lists six SolidCraft features that the `mold` tool ([mold.md](mold.md)) would use. They are filed in SolidCraft ([tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft)), not built here. Until they exist, the tool uses the fallback named in the table, and none of them blocks the flat-parting-plane mold that `mold make` writes today.

Checked on 2026-12-11 against SolidCraft v0.61.0 (tag at `4779e45`; first checked on 2026-12-10 at 0.60.2, `main` at `343e8e5`, with the same result): the issues below are open, `inspect.silhouette` returns a pixel mask and no area ([`crates/engine/src/schema/silhouette.rs`](https://github.com/tangency-labs/solidcraft/blob/4779e45a4dc7e81bded1b43a708281fc55cd3988/crates/engine/src/schema/silhouette.rs)), `inspect.draft` only turns on a view colour and returns no face list ([`crates/engine/src/cmd/surface_analysis.rs`](https://github.com/tangency-labs/solidcraft/blob/4779e45a4dc7e81bded1b43a708281fc55cd3988/crates/engine/src/cmd/surface_analysis.rs)), and no command keeps a shrinkage as a parameter. Checked again on 2026-12-11 at SolidCraft `main` `f58b1b8` (v0.61.0 is still the latest release), with the same result for all three. For the shrinkage claim: the command schemas for materials and plastic rules ([`materials.rs`](https://github.com/tangency-labs/solidcraft/blob/f58b1b8ce0c09b2d4f74cbd0400717e480fbdfbe/crates/engine/src/schema/materials.rs), [`material_properties.rs`](https://github.com/tangency-labs/solidcraft/blob/f58b1b8ce0c09b2d4f74cbd0400717e480fbdfbe/crates/engine/src/schema/material_properties.rs), [`plastic.rs`](https://github.com/tangency-labs/solidcraft/blob/f58b1b8ce0c09b2d4f74cbd0400717e480fbdfbe/crates/engine/src/schema/plastic.rs)) do not contain "shrink". A GitHub code search of SolidCraft's Rust files for `shrinkage` finds only two comments, both about other things (curve and mesh shrinkage).

## The six features and where each is filed

| # | Feature (research file 6.3) | Mold piece that needs it (research file 6.2) | SolidCraft issue | What the mold tool does until then |
|---|---|---|---|---|
| 1 | Split a body by a surface body of several faces | Halves on a stepped or curved parting surface | [#20734](https://github.com/tangency-labs/solidcraft/issues/20734) Split Body: split by a surface body as it is, and by several surfaces at once | Flat parting plane only: `solid.split_body` with `plane` (`crates/mold/src/make_script.rs`) |
| 2 | Parting line from a pull direction, and a parting surface run out from it | Halves on a stepped or curved parting surface | Parting line: [#30366](https://github.com/tangency-labs/solidcraft/issues/30366) isocline curves on faces (the silhouette is the 0 degree case) and splitting faces along them. Parting surface run out from the line: [#31177](https://github.com/tangency-labs/solidcraft/issues/31177) Parting surface from a pull direction, run out to the mold block (filed 2026-12-12) | Flat parting plane at `--parting` (default: the lowest point of the part); `mold check` reports what that plane leaves held as MOLD-UNDERCUT |
| 3 | Draft from a parting line, and split draft | Draft on part faces | [#12626](https://github.com/tangency-labs/solidcraft/issues/12626) Draft Command Enhancements (fixed edge and parting line draft, symmetric and asymmetric); [#26525](https://github.com/tangency-labs/solidcraft/issues/26525) Parting Draft (every wall drafted away from the parting plane on its own side; open pull requests [#30362](https://github.com/tangency-labs/solidcraft/pull/30362) and [#30385](https://github.com/tangency-labs/solidcraft/pull/30385) build it, not merged on 2026-12-11); [#30366](https://github.com/tangency-labs/solidcraft/issues/30366) (the face split that split draft on curved faces needs) | `solid.draft` with the flat parting plane as `neutral` (`mold check --draft-script`, `mold make --add-draft`) |
| 4 | Per-face draft angle as data | Draft on part faces (the MOLD-DRAFT check) | [#20452](https://github.com/tangency-labs/solidcraft/issues/20452) item 2: a read command that lists faces below the minimum draft with the measured angle and area, and faces with negative draft | The tool measures draft itself from its mesh (`crates/mold/src/draft.rs`) |
| 5 | Projected area along a direction, as a number | Projected area for MOLD-CLAMP | [#31178](https://github.com/tangency-labs/solidcraft/issues/31178) Projected area of bodies along a direction, as a number (filed 2026-12-12) | The tool computes the shadow area from its own mesh (`projected_area` in `crates/mold/src/mesh.rs`) |
| 6 | Shrinkage as a parameter tied to the material | Part scaled by the shrinkage (the cavity, MOLD-SHRINK) | [#31179](https://github.com/tangency-labs/solidcraft/issues/31179) Shrinkage: a scale that keeps its percentage and its material (filed 2026-12-12) | `solid.scale` by 1 + s about the middle of the part's footprint on the parting plane; s from `data/mold/materials.json` or `--shrink` (`crates/mold/src/make.rs`) |

All six are now filed in SolidCraft. Items 1, 3 and 4 are filed by existing issues; the parting surface of item 2, item 5 and item 6 were filed on 2026-12-12 as [#31177](https://github.com/tangency-labs/solidcraft/issues/31177), [#31178](https://github.com/tangency-labs/solidcraft/issues/31178) and [#31179](https://github.com/tangency-labs/solidcraft/issues/31179), one issue each, from the drafts below as they stand. The drafts are kept below as the record of what was filed; the issue numbers are on CamCraftLabs#238.

## The three drafts, as filed in SolidCraft on 2026-12-12

### A. Parting surface from a pull direction, run out to the mold block

**What are you trying to do**

Make the two halves of a mold for a part whose parting line is not flat: the edge where the part's faces turn from facing the pull direction to facing away from it steps up and down, or runs over curved faces. The mold block must be split along a sheet that starts at that line and runs outward, square to the pull, to the block's sides.

Pieces of this exist. #30366 asks the kernel for isocline curves (at 0 degrees, the silhouette for a pull direction) and a face split along them. `surface.ruled` builds a strip off a chain of picked edges, at a set distance. #20734 asks `solid.split_body` to split by a surface body of several faces. What is missing is the step between them: from a body and a pull direction, find the closed parting line as a chain of edges, and build the sheet that runs from it to a block, in one feature that redoes itself when the part changes. Today the edges must be picked by hand, the strip stops at a fixed distance, and on a curved face there is no edge to pick at all.

**How you imagine it working**

- A command (for example `surface.parting`) takes `body`, `pull` (a direction) and either `block` (a body whose outer faces the sheet runs out to) or `distance`.
- It finds the parting line: existing edges where the faces on the two sides face opposite ways along the pull, joined with the 0 degree isocline curves of #30366 on faces that cross the change. Faces that cross are split along the line, so each half of the part has its own faces.
- It returns the line as named edges, and a surface body: the strips run out from the line square to the pull, meeting cleanly at corners, then trimmed at the block's outer faces. The surface body can go straight to `solid.split_body` with `tool: {body}` (#20734).
- Where the line is not one closed loop, it refuses and lists the open ends. Where a wall is parallel to the pull (no draft), the line could sit anywhere on that wall: it refuses, names the face, and asks for a height or a picked edge on it, rather than guessing.

Examples: a ball, pull +Z: the parting line is its equator, a curve across one face with no edge to pick, and the sheet is a flat ring out to the block. A part whose widest outline sits at two heights: the line steps between them, and the sheet steps with it, so the two halves meet on a stepped face.

**Anything else?**

The mold piece that needs this: the halves of a two-plate mold on a stepped or curved parting surface. Until it exists, an outside tool that writes SolidCraft command scripts for a mold can only split at a flat plane.

### B. Projected area of bodies along a direction, as a number

**What are you trying to do**

Read the projected area of a part along a direction: the area of its shadow on a plane square to that direction, in mm². A mold designer needs it to check the clamp: the clamp force a molding machine needs is that area times a pressure for the material, and it must stay under the machine's rated clamp. A script or an agent must be able to read it as a number.

Today `inspect.silhouette` gives the shadow as a run-length pixel mask, with `mm_per_px`. Counting pixels gives an estimate whose error depends on the mask size (default 240 rows, at most 1024), not on a tolerance the caller asks for. `inspect.measure` gives volume and bounding box but no projected area.

**How you imagine it working**

- `inspect.measure` (or a new `inspect.projected_area`) takes `bodies` and `direction` and returns `projected_area_mm2`: the area of the union of the bodies' shadows, holes in the shadow left out, overlaps counted once.
- It is computed from the exact faces (or from a mesh with a stated tolerance, and the tolerance returned with the result).
- Optionally it also returns the outline of the shadow as closed loops in the plane, which a mold tool could use to place the gate, the runner and the ejector pins.

Example: a box 60 x 40 x 20 mm gives 2400 mm² along Z, 800 mm² along X and 1200 mm² along Y. The same box with a 20 mm through hole along Z gives 2400 - 100π mm² along Z.

**Anything else?**

The mold piece that needs this: the clamp check of a mold (projected area of the cavities and the feed). Until it exists, an outside mold tool computes the area from its own mesh of the part.

### C. Shrinkage: a scale that keeps its percentage and its material

**What are you trying to do**

Make a mold cavity larger than the part by the material's shrinkage, so that the part comes out of the mold at its drawn size. Plastics and cast metals each shrink by their own amount as they cool, and a material can shrink more along the flow than across it.

Today `solid.scale` does the geometry (`factor`, or three `factors`, about an `origin`), but the timeline only holds the bare factor. Nothing records that it is a shrinkage, which material it came from, or the percentage, so changing the material means finding and editing the scale by hand.

**How you imagine it working**

- A feature (for example `solid.shrinkage`) takes `bodies`, `percent` (one value, or three along the axes), and `origin`. It is shown and edited as a percentage, and saved as a named parameter that other features and scripts can read.
- `percent` can come from the body's material (a shrinkage value, or a range and which end to use, on the material card or on the plastic rule that already holds draft and wall values). When the material changes, the shrinkage follows.
- It scales the part by 1 + percent / 100, just as `solid.scale` does, so a design that uses `solid.scale` now gives the same geometry.

Example: a part with a 2 % shrinkage about the middle of its base gives a 60 mm length of 61.2 mm in the cavity. Changing the percentage to 1.5 % gives 60.9 mm, with no other edit.

**Anything else?**

The mold piece that needs this: the part scaled by the shrinkage before it is cut from the mold block (the cavity). Until it exists, an outside mold tool writes `solid.scale` with the factor worked out from its own material table.

Related: #21070 (manufacturing intent in the design); [a comment there](https://github.com/tangency-labs/solidcraft/issues/21070#issuecomment-7090768792) lists a shrinkage allowance as intent for injection moulding. That issue does not ask for this feature.

## Filing record

On 2026-12-12, the agent `labs-q238-qwen4`, under the owner's dispatch to finish CamCraftLabs#238, filed the three drafts in [tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft), one issue each, in the form of SolidCraft's feature request template: A as [#31177](https://github.com/tangency-labs/solidcraft/issues/31177), B as [#31178](https://github.com/tangency-labs/solidcraft/issues/31178), C as [#31179](https://github.com/tangency-labs/solidcraft/issues/31179); all three are open. The numbers went into the table above and onto CamCraftLabs#238. See [decisions/238-solidcraft-features-filed.md](decisions/238-solidcraft-features-filed.md).

Still optional, and not part of the Done means as the reviews of #324, #341 and #364 read it: a comment on #20734, #30366, #12626, #26525 and #20452 that names the mold piece each one serves (the table's third column), so that SolidCraft sees a user for each.
