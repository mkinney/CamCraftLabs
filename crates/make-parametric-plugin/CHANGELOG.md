# Changelog

What changed for users of the Make Parametric SolidCraft plugin. Each release's section is also
the section of `CHANGELOG.md` in `mkinney/solidcraft-make-parametric`, which the release workflow
publishes as the release notes.

## [Unreleased]

## [0.1.0] - Unreleased

- New: **Scan** lists every plain number in the open design's features and sketch dimensions,
  grouped by kind and value, with a proposed parameter name (`m6_clearance`, `hole_depth`,
  `fillet_radius`, `pocket_depth`, `plate_length`). Repeated numbers and the main sizes of the part
  are ticked.
- New: click a row to tick or untick it; double-click it (or press **Rename**) to change its name.
- New: **Apply** makes a parameter for each ticked group and sets every number of the group to it.
  One Undo takes it all back.
- Needs SolidCraft 0.67.0 or later. Asks for no permission: no files, no network.
