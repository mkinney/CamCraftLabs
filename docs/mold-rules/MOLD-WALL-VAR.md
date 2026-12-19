# MOLD-WALL-VAR

**Fires when.** The main walls vary too much overall, even when every change is tapered (CamCraftLabs#649): (thickest - thinnest) / nominal wall. The main walls are the regions of like thickness in the wall measures whose two skins are within about 14 deg of parallel, each at least 5 % of the wall area (our own choice), without ribs, bosses, sections that `MOLD-THICK` reports and faces marked with `--flow-leader`. The taper that the required draft gives a wall along the pull does not count (our own choice): such a wall counts with the thickness in its height that is nearest to the other walls. A gate in the thinner wall is named in the finding: fill from thick to thin. A marked flow leader more than 25 % thicker than the nominal wall is a note

**Limit.** 25 % for amorphous and filled resins (Bayer p. 20); 12.5 % for unfilled semicrystalline ones, our own reading of the source's "less" (`OPEN-WALL-VAR-CRYSTALLINE`). The family is the `family` of the material's row
