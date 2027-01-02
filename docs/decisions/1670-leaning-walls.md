---
issue: 1670
summary: "mold check (injection): the default parting plane goes to the top of walls that lean outward from the bottom; a face in an opening that is closed all round at the plane may be a core of the other half and is then no undercut, but a bore that leans from the pull stays one; mold make refuses a part with such a core"
---

## CamCraftLabs#1670 - trays and cups whose walls lean outward

**Decided.**

- **A core may go through the parting plane.** Until now every point above the plane had to leave along the pull and every point below it against the pull. Now a point that its own half would hold is free when three things are true: it can leave the other way, the part closes its opening all round at the plane, and no wall across the opening needs the first half. The last test keeps a bore that leans from the pull an undercut: each half would form one side of it along the whole length. The cut is taken 0.01 mm beside the plane (our own choice). Draft is measured the way each face leaves, and a draft step pulls that way.
- **The default plane goes to the top of sides that lean outward from the bottom.** It does so only when that frees all these sides and holds no face that was free. At most four heights are tried, from the top down.
- **`mold make` refuses a part with a core through the plane.** It splits the block at one flat plane. The core would be left loose in the wrong half. Before, such a part had an undercut finding and the mold was drawn all the same, with the loose core.
- **Injection only.** The casting, rotational and rubber checks keep the plain rule, as in CamCraftLabs#971.

**This changes CamCraftLabs#971 and CamCraftLabs#1071.** They kept the plane at the bottom under walls that open upward, and called a recess deeper than the lower rounding, or a hole that opens upward from under the plane, held. A two-part mold makes all of these. The tests of those cases now ask for the new answer; at a plane typed at the bottom a leaning wall is still an undercut.

**Measured.** 99 stored parts along six pulls, and three other processes: 891 checks against the program before. The other processes give the same answers. For injection 43 undercut and 3 strip findings are gone, and 5 smaller undercut findings take the place of 5 of them: the part of the finding that was real (the windows and side holes of `undercut`, `housing-side-hole` and `tray971_low`). Each lost finding has one of two reasons:

| Reason | Parts (pull) |
|---|---|
| The opening is a core through the plane | `blind-pocket` (+Z); `housing-side-hole` (+Z, +Y); `undercut` (-Z, -Y); `draft`, `wall`, `boss_wall_cored`, `boss_wall_pocket`, `floor_*`, `pin_blind_*`, `tray971_low` (-Z) |
| The plane goes to the top of walls that lean outward, or of the lower rounding that the opening had kept it from | `clean`, `hole_edge_draft`, `gusset_tall`, `rib_tip_low`, `rib_tip_note`, `rib_tip_thin`, `rubber_ring_*` (-Z); `keychain` (+Y, -Y); `cup`, `cup966`, `fluted-cup`, `medallion` (-Z) and `cup-down` (+Z), which have a core too |

24 draft findings are new, on faces that were left out of the draft check as undercuts.

**Dropped.** To move the plane to any ledge, flange or collar that it would free: a bead on upright walls would then never be a strip finding, and earlier reviews hold such ledges as real undercuts. To draw the core in `mold make`: a larger change to the script, for an issue of its own. To let a channel that is open to the side be a core: it needs a stepped parting line.

**Cost to change.** `crates/mold/src/core_way.rs` holds the rule for the cores and `over_leaning_walls` in `parting.rs` the raise. Both can go without a change of the data. `core_faces` and `leaning` in the JSON are left out when they are empty or false.
