# MOLD-SNAP-ROOT

**Fires when.** For each arm of `--snap`: the arm is thicker than 2/3 of the wall it stands on (costly; a note when MOLD-RIB already reports the same arm as too thick, so the score counts it once), or from 1/2 to 2/3 of it (note: a sink may show), or an inside corner at its root is sharp or has a radius under 0.38 mm (note: MOLD-CORNER reports the corner with its larger limit and is the cost). The wall is measured through the part from just beside the arm, on both of its broad sides, and the thinner one counts. An arm that goes on from the edge of a wall has no wall beside it, so its thickness is not judged; a root with a chamfer gets no radius

**Limit.** `thickness_ratio` 0.667, `thickness_note_ratio` 0.5, `root_radius_mm` 0.38 (Bayer p. 87, from CamCraftLabs#615, page not yet checked: OPEN-SNAP-ROOT-PAGE)
