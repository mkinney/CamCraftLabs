---
issue: 708
summary: "Make Parametric's release template ships three desk pictures of its panel on the sample plate (03 Scan, 04 rename, 05 Apply), checked for no account name, path or private design; they lead the Workshop gallery before the two headless renders; the cover and 06/07 (need the release) are left as they are"
---

## CamCraftLabs#708 - Make Parametric: pictures of the panel

**Decided.** Three pictures of the panel, 1200 x 900, taken in SolidCraft 0.68.0's window on the
plugin's own sample plate (`designs/plate.json`), go public in
`release/solidcraft-make-parametric/repo/docs/images/`: `03-scanned-rows.png`,
`04-rename-a-row.png` and `05-applied.png`, the three rows of the list in
`docs/make-parametric-plugin.md`. Each was looked at before commit: it shows SolidCraft's model
view, the plugin's panel, its rename form or the parameter table, and no account name, path, other
window or private design. They are in `EXTRAS`, in `GALLERY`, in `template.rs` and in the README.

The Workshop gallery shows them first, in the order of the steps (Scan, rename, Apply), then the two
headless renders of the part. The other two plugins' galleries show their panel.

**Why.** CamCraftLabs#742 left the panel pictures for a desk session (CamCraftLabs#708,
`742-make-parametric-workshop.md`): the panel is drawn only in SolidCraft's real window. A reader
should see what the plugin looks like before installing it.

**Dropped.** `05-applied.png` as the cover: the guide calls it the better cover, but the cover is a
separate file (`docs/cover.png`) that CI draws, and changing it is a change of its own. The install
and permission pictures (06 and 07): they need the published repository, so they wait for the
release.

**Cost to change.** Retaking a picture replaces its file. Another order in the Workshop is a change
of `GALLERY` only.
