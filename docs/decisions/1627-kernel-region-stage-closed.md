---
issue: 1627
summary: "never-crash: the path kernel's region stage is closed to the harness; the harness does not open that gate, says so, and shows the known panic on camcraft-geometry"
---

## CamCraftLabs#1627 - never-crash: the region stage is closed to the harness

**Decided.** The harness does not turn on the kernel's cargo feature `tests` and does not call `host::enter`. `kernel_region` goes on with what is open: `Chain`, `Selection`, `ToolShape`, `WorkPlane` and `Bounds`. The filter of CamCraftLabs#1583 stays, because the panic is still there. The fixed input of the filter is now run on `camcraft-geometry`, the library the kernel's region stage builds with (`kernel_outline_strict`: a loop per chain, the region, the cutter-centre offset), and it still shows the panic; the kernel's own strict target is checked against a plain square: while the kernel refuses it with the maintainer's text, the refusal is what the test expects, and the test demands the panic from the kernel again as soon as it accepts the square.

**Why.** Since NeoTech/Camcraft@7ad000d7a449d9af29d6e3bc5710c18bdf221a28 and NeoTech/Camcraft@08c8a4ee974fc2ff0d5b4a7527e2a1e89080d0ca the kernel gives a region or a plan in CamCraft and in the tests of its own crates only, by the word of CamCraft's maintainer in its `host.rs`. The two switches are public, but this harness is neither of the two; opening them is the owner's decision, with CamCraft's maintainer. The panic of CamCraftLabs#1583 is not repaired: CamCraft still uses clipper2-rust 1.2.0, and `known/region_ops_strict/far-point-1e9` still panics.

**What gets weaker.** The region stage of the kernel (its offsets, stock and keep-out steps) is not searched by `kernel_region` any more. CamCraft's change did that, not this one; `region_ops` still searches the booleans and offsets of the same library, and the fixed input still shows the panic there.

**Open, for the owner.** Whether to ask CamCraft's maintainer if this harness may run the kernel (its cargo feature `tests`). Until then the harness does not open that gate.

**Dropped.** To take the filter and the `known/` entry out: the library is the same version and still panics. To delete the fixed input: it is the only one with a refused chain next to one of the class. To read `host::FOR_TESTS` instead of trying a plain square: the probe says what the kernel does here now and later, not what a config constant says.

**Cost to change.** Low. With permission it is one line in `Cargo.toml` (the feature `tests`), and the test then checks the kernel by itself.
