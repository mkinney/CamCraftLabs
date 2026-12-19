---
issue: 22
summary: "cl-check indexed completion: real OpenCAMLib lane for the tilt-head 3+2 catalog case, pinned clean-finding triage baseline, posted-axis/CL-axis finding in CLI and shared form, part-frame mapping for tilted findings, pure oracle-argument test, and wrong-angle plus rotated-gouge seeds; part-turning table-type 4th axis remains separate"
---

## CamCraftLabs#22 - cl-check indexed OpenCAMLib lane and report wiring

**Decided.** The tilt-head 3+2 catalog case runs through the existing OpenCAMLib drop-cutter check in a CI lane pinned to CamCraft commit `bd6c63e61c8f56f9f9a2bfff4d67046f072c57c1`. The lane checks the posted NC path and CamCraft's CL path, then generates and checks two indexed seeds: a wrong index angle and a gouge in the rotated tool frame. A posted axis that differs from the CL axis becomes `Kind::AxisMismatch`, rule `CLCHECK-AXIS-MISMATCH`, with its angle in degrees and its point and line on the block that turned the head. Tilted-frame path findings are mapped back to the part frame before they are merged.

**Why.** The first indexed slice proved the rotation and axis comparison in Rust, but its OpenCAMLib path had never run and the axis rule was library-only. A drop-cutter check on a wrong index angle reports cutting lines, not the block holding the wrong rotary word; comparing the posted axis with the CL axis of the same operation names that block without another oracle. The CI lane uses the real external oracle and the public catalog, so the method and both seeded faults are reproducible instead of resting on a syntax check. Mapping findings back keeps their printed coordinates in the same frame as the NC program.

**Dropped.** Committing CamCraft programs, projects or meshes to this repository: the lane checks them out read-only at a pinned commit and removes the container afterwards. Running the lane on a schedule: the current corpus is one indexed catalog case, and the useful gate is the PR and manual dispatch. Adding a millimetre tolerance to the axis finding: an angle is not a distance, so `axis_degrees` is separate and validated in `(0, 90]`. Guessing the inverse rotation for a part-turning table: there is no catalog case or verified sign convention in this repository, so that remains a separate follow-up rather than a claimed 4th-axis result.

**Cost to change.** A new CamCraft commit requires a new pinned run and result record. A part-turning machine needs its own kinematics, a posted catalog case and seeded faults; the current refusal stays until then. The axis rule depends on a CL path in the project; a program without one can still run the drop-cutter check but cannot get this independent angle comparison.

### The clean indexed case uses a pinned exact-finding baseline

**Decided.** The clean NC and CL findings of `multiaxis/indexed` are recorded in `pilot/clcheck/indexed-known-findings.json` and checked by `pilot/clcheck/indexed-triage.jq`. Each entry matches one source, kind, operation, line and sample count, with a +/-0.005 mm depth band. The lane also requires no errors and rejects a missing, duplicated or additional finding. The wrong-angle and rotated-gouge seeds are checked strictly, and the rotated seed must differ from the clean baseline at its NC line.

**Why.** The catalog has three 8 x 8 x 2 mm pockets and a 6 mm flat cutter. On final passes the cutter is tangent to the finished vertical walls; OpenCAMLib's `BatchDropCutter` reports that contact, so the front and back findings have exactly the 2 mm pocket depth and their retract samples report 1.75 mm. The 0.010-0.017 mm tilted-pocket entries lie along the sloped corner and agree with the posted three-decimal path and mesh chord. Pinning the exact clean findings keeps the check independent and makes any new or changed finding visible, while the small depth band absorbs floating-point and mesh-chord noise without accepting the seeded 0.3 mm change.

**Dropped.** Raising the global gouge tolerance to 2 mm: it would hide real cuts and could hide the 0.3 mm seeded floor change. Ignoring a whole finding class or operation: it would hide faults of the same kind elsewhere. Adding point coordinates to the clean match: the pinned oracle and sampler make kind, operation, line, count and depth band enough, and the seeded checks still require their exact points.

**Cost to change.** A new CamCraft commit, oracle version, tool or pocket geometry requires a new pinned run and a reviewed baseline diff. The baseline must stay tied to the commit and oracle named in the file; otherwise it would turn into an unreviewed tolerance.
