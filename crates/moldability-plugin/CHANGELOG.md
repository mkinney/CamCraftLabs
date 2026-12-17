# Changelog

What changed for users of the moldability SolidCraft plugin. Each release's section is also the
section of `CHANGELOG.md` in `mkinney/solidcraft-moldability`, which the release workflow
publishes as the release notes.

## [Unreleased]

- The dialog takes side actions: the ways slides leave the part, across the pull (`+y`, or `+y;-x`). An undercut that a side action frees is now a costed finding (MOLD-SIDE-ACTION) with the slide's travel, angle pin and heel block, not "Cannot be made as designed" (CamCraftLabs#569).
- The pull can be any direction: pick a flat face (the pull is the way it faces) or a straight edge, or type x,y,z. Before, the panel offered only the six axes.

## [0.1.1] - 2026-12-16

- The README shows the plugin in SolidCraft: the install dialog, the review screen, the panel with its findings, draft, undercut and thin-wall findings marked on the model, and a clean part. The plugin's page in the SolidCraft Workshop shows a cover and four of these pictures.
- The README's install section says why the Mac App Store build of SolidCraft installs from a `.zip` only.
- Fixed: the rounded inside corner of a cylinder face could be reported as a sharp inside corner (MOLD-CORNER). The checks now take a cylinder's normal along its radius (CamCraftLabs#428).

## [0.1.0] - 2026-12-12

- First release: the mold checks (draft, undercuts, walls, corners, ribs, bosses; gravity casting) in a SolidCraft panel.
