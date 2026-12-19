---
issue: 24
summary: "offset-check pocket floors: `obj_floor` boundary from the catalog OBJ (upward faces at the floor Z, islands only where a wall rises), path compared per Z level; `2d/first-part` pocket agrees at 0.005 mm; contour-tabs, adaptive-pocket, edge-work left"
---

## CamCraftLabs#24 - offset-check: pocket floors from the model

**Decided.** A new boundary kind `obj_floor` reads the pocket region from the catalog's OBJ model (`obj.rs`): the upward (+Z) faces at the floor height `floor_z` (a number in the case file), their boundary edges chained into loops. The largest loop is the outer boundary. Another loop is an island only if a wall rises above the floor along one of its edges; otherwise it is filled. CamCraft's path at one Z level is all the closed loops of that level (one for each chain of feed moves), compared with all reference loops. The case `catalog/2d/first-part 2D Pocket1` agrees with both references at 0.0050 mm worst (outer wall at 3 mm, island ring with rounded corners).

**Why.** The first-part shelf has four 6.4 mm through-bores in its floor. Their walls lie below the floor, so a tool that cuts above the floor is not stopped by them. A first try that treated them as islands showed a 10.2 mm difference that was our error, not CamCraft's. Comparing one loop of a chain with the whole reference gave false "missing loop" findings, so the comparison is now per Z level. A test with a synthetic OBJ and project shows that a correct path agrees and a path that is 0.5 mm off is a difference.

**Dropped.**
- *Reading `floor_z` from the project's `bottom_z`.* It is a reference (model top plus an offset). The case file states the number instead.
- *Contour-tabs, adaptive-pocket, edge-work.* Tabs break the closed chain of the contour; the adaptive pocket is an open U (one side is not a wall); each needs its own boundary rule. They stay open in CamCraftLabs#24.
- *Comparing the clearing passes inside a pocket.* Still not compared.

**Cost to change.** Small. `obj.rs` is one function and `run.rs` has one arm for the kind. Another kind of boundary is another arm. No new dependency.
