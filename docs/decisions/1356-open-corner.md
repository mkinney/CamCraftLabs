---
issue: 1356
summary: "A sharp upright inside corner that is open on two sides (an L outline, crossed ribs) is MACH-SHARP-CORNER when no allowed direction can cut it from the side and the smallest tool leaves at least 0.1 mm in it"
---

## CamCraftLabs#1356 - A sharp inside corner that is open on two sides

**Decided.** This adds to item 8 of [33-machinability.md](33-machinability.md), which counts a corner
only when the space beside it is closed on at least three of four sides. A corner that is more open
counts too when both of these hold:

1. **No tool from a side cuts it.** An allowed direction across the edge cuts the corner sharp when
   the square end of the tool fits between the two walls with its tip on the edge, and the whole
   width of the smallest tool is free there, at a quarter, a half and three quarters of the edge.
2. **The smallest tool leaves at least 0.1 mm** between the corner and its round. With the default
   3 mm radius that is a bend of about 29 degrees or more. The 0.1 mm is our own number, not a value
   from a source: an outline that bends by a few degrees is milled within any usual tolerance.

The inside-corner test (`corners::is_concave`) now looks at the face right beside the edge. Before,
it took the middle of one triangle of the face, and on an L-shaped face that triangle can lie on the
other side of the edge. The old test stays for curved faces.

**Why.** The default is the tool from the top only, and an end mill then leaves its radius in the
inside of an L outline: a "score 100" for `thick_outline` and `ribbed_flange` was wrong. The foot of
a rib and the shoulder of a step lie across the tool, so the tool from the top cuts them and they are
still not reported. Without the better inside-corner test the new rule would have reported the ends
of the step of `stepped_block`, which are outside edges.

**What changes on the 221 stored parts,** each rated from the top and from the six sides. All 717
corners that the rating reported before or after were compared with the solid itself, by an
independent count of the walls that a ray crosses: each one reported now is an inside corner.

| Parts | Change | Reason |
|---|---|---|
| `thick_outline`, `ribbed_flange` | 1 and 4 corners from the top, score 100 to 39 | the parts of the issue |
| `gusset_wall`, `gusset_wall_chamfer`, `gusset_wall_far` | 2 corners from the top | the gusset meets the wall in two upright corners |
| `rubber_seal_flat`, `_knife`, `_round_020`, `_round_025`, `_sliver` | 2 corners from the top | the lip meets the body at about 64 degrees, upright as stored |
| `hole_edge_step`, `snap_root_sharp`, `keychain` | 1 corner more from the top | an upright corner open on two sides |
| `machinability_demo` | 12 corners, not 11, in both | the T-slot has four corners; one was taken for an outside edge |
| `clean-morgan`, `draft-tormach`, `epoxy-clean`, `pin-clean` (halves) | 1 corner more from six sides | the same fault of the old test |
| `thick-permanent`, `thick-zamak` (halves) | 1 corner less in both | it is an outside edge |
| `deep_groove`, `deep_groove_edge`, `deep_groove_widened`, `narrow_slot_hole`, `holes_notched`, `holes_slit` | the slitting saw is one more fix of a narrow slot | the walls of the slot are now found |

**Dropped.** Reporting every open corner: with six sides the L outline is milled sharp from a side.
Using the 0.1 mm for closed corners too: it would change findings that nobody questioned. Changing
the closed corners that a tool from a side could cut (the end of an open slot): not asked here, and
the stored answers of the six sides stay.

**Cost to change.** Contained in `corners.rs` (`cut_from_a_side`, `left_by_tool`,
`starts_in_front`). The tests are `crates/machinability/tests/open_corners.rs` and
`crates/machinability-web/tests/open_corner.rs`.
