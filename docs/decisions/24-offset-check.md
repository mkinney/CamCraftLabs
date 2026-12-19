---
issue: 24
summary: "offset-check first slice: Clipper2 (pure Rust port) and i_overlay as references, Hausdorff and loop checks, hard cases and seeded faults as data, slot case from the catalog; `geo` and C++ Clipper2 dropped"
---

## CamCraftLabs#24 - offset-check: first slice

**Decided.** A new crate `offset-check` offsets a region (an outer loop and islands) by the tool radius plus the stock to leave, with two references, and compares the result with a candidate path: Hausdorff distance, missing or extra loops, wrong loop direction. The references are `clipper2-rust` (a pure Rust port of Clipper2, Boost licence) and `i_overlay` (MIT or Apache-2.0), both with round joins. Cases are data in `lane/offset-check.toml`: ten generated hard cases (thin slot, slot narrower than the tool, island near the wall, island gap equal to the tool, self-touching loop, very small arcs, offset larger than the feature, an outside contour), one catalog case (`2d/slots` `Slot1`, read from CamCraft's `.camproj`) and three seeded faults (wrong tool radius, missing island loop, reversed loop). A difference gets numbers and an SVG picture in `report.md`; the run exits 1 on an unexplained difference, an error, or a seeded fault that was not caught. A case can carry a `triage` text that turns a difference into a triaged one.

**Why.** The issue asks for an independent check of CamCraft's 2D offsets. The first slice that stands alone is the whole measuring chain (references, metric, report, seeded faults) with the one catalog operation whose boundary is fully given by its parameters (a slot), so each part is tested now and later cases only add data. Arcs are sampled on the true arc, as the cl-check pilot showed chords give false errors. On the generated cases the two references agree within 0.01 mm; the catalog slot agrees with both at 0.0078 mm at the worst, so the tolerance is not loose.

**Dropped.**
- *`geo` as a third crate.* Its buffer sits on `i_overlay`, so it would add a large dependency tree and no independent answer. `i_overlay` is used directly. Revisit if `geo`'s own buffer logic is wanted.
- *`clipper2` (C++ binding) or `clipper2-sys`.* They need a C++ build in CI. The pure Rust port gives the same Clipper2 behaviour; the cost is that a bug in the port is not a bug in the C++ original, to be borne in mind when a difference shows up.
- *Pocket and contour cases from the model meshes (OBJ), and the clearing passes of a pocket.* Out of this slice (see the PR for what remains). The candidate for a pocket is the outermost closed loop of the feed moves at each Z level, which is the finishing pass for a slot; the stepover passes inside it are not compared.
- *Using the `findings` crate for the report.* The report is plain Markdown plus SVG for now; the shared form can wrap it later.
- *Filing differences on CamCraft.* Not done, as the issue says: a difference is a finding for review first.

**Cost to change.** Small. The comparison, the references and the case format are separate modules; a new boundary kind is one function in `cases.rs` and one arm in `run.rs`. Changing a reference means editing `offset.rs` only. New dependencies: `clipper2-rust`, `i_overlay` (plus `serde`, `serde_json` and `toml`, already used in this workspace).
