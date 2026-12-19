---
issue: 659
summary: "Machinability 0.3.0 and Moldability 0.2.0 (minor: new checks and actions); changelog lines of changes that shipped in v0.2.3 / v0.1.1 (built from `9d9131ed`) move under those versions"
---

## CamCraftLabs#659 - Machinability 0.3.0 and Moldability 0.2.0

**Decided.** Machinability goes from 0.2.3 to 0.3.0 and Moldability from 0.1.1 to 0.2.0. Both are
minor steps, because each adds checks or actions: Machinability adds tapped holes with **Confirm
threads** (#651), machine limits with MACH-SPINDLE-SPEED (#594), MACH-SHEET-HOLE for bent sheet
parts (#641) and MACH-HOLE-EDGE (#612); Moldability adds MOLD-CORE-PIN (#621), gate types (#602), the
gate chosen from the part (#603), new materials (#628), outside corners in MOLD-CORNER and **Round
corners** (#614), the three-plate mold with a pin gate (#608), MOLD-SHRINK-ANISO (#645),
CAST-JUNCTION (#646) and MOLD-SNAP for picked snap-fit arms (#615).

The releases contain what `main` has at their commit. A change that merges after this one and before
the release goes into the new version's section too, not under `[Unreleased]`.

The `[Unreleased]` sections become the new versions, dated 2026-12-18, with lines added for #594,
#615, #621, #628 and #607, which had none. Lines for changes that already shipped move under the release
that shipped them: v0.2.3 and v0.1.1 were both built from CamCraftLabs `9d9131ed` (the `commit` in
each plugin repository's `source.toml`). So the #595 chamfer and widen fixes go under Machinability
0.2.3, and #571, #576, #569, #568 and the any-pull change go under Moldability 0.1.1.

No new SolidCraft command or permission since `9d9131ed`, so the update does not ask for approval
again.

**Why.** `publish.py` refuses a tag that is not the manifest's version, and the plugin repository's
`CHANGELOG.md` section is the release's notes. A section must list only what is new in it.

**Dropped.** Releasing without a version change: a tag is never moved, and v0.2.3 and v0.1.1 are
published.
