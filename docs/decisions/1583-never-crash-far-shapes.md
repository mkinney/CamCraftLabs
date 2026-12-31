---
issue: 1583
summary: "never-crash harness: five targets skip a shape on which the polygon library leaves the 64-bit range (a flat edge times a large height); `region_ops_strict` keeps the finding"
---

## CamCraftLabs#1583 - never-crash: shapes that overflow the polygon library

**Decided.** `region_ops`, `kernel_region`, `pocket_gen`, `contour_gen` and `pocket_to_nc` skip a shape when one of its edges, carried over the height of the whole shape, leaves the 64-bit range of `clipper2-rust` (`src/far.rs`). A shape with a point that CamCraft refuses by itself (1e12 mm or more, or not finite) is still run. `kernel_region` looks only at the chains that the kernel gets, after `Chain` and `Selection` have checked them all. The finding itself stays in `known/region_ops_strict/`, and its test turns red when the panic is gone.

**Why.** The nightly run was red on this panic, and the search finds it again and again, so other faults behind it are not seen. The fault is in a library under CamCraft, and nothing is filed there without the owner.

**What gets weaker.** Another fault that needs a shape of this class is no longer found. On the 0.25 mm grid of the harness that takes points about 1.5 km away.

**Dropped.** A limit on the distance alone: it would also skip long thin shapes and large squares, which pass. To catch this one panic text: the same text from another place would then pass too. To test the points of `kernel_region` before `Chain`: that skipped about three quarters of its random inputs, most of them for a number that CamCraft refuses.

**Cost to change.** Low. Remove `src/far.rs` and its calls when the library is repaired.
