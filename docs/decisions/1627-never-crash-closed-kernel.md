---
issue: 1627
summary: "never-crash harness: CamCraft's path kernel refuses to run outside CamCraft; the harness does not open that gate, says so, and shows the known panic on the geometry crate"
---

## CamCraftLabs#1627 - never-crash: the path kernel is closed to the harness

**Decided.** The harness does not turn on the kernel's cargo feature `tests` and does not call `host::enter()`. `kernel_region` goes on with what is open: chains, selection, tool, plane and bounds. The filter of CamCraftLabs#1583 stays, because the panic is still there. Its fixed input is now run on `camcraft-geometry`: the first two steps of the kernel's region stage, with the chains that the kernel would get. The kernel itself has to panic on it again as soon as it accepts a plain square here.

**Why.** Since NeoTech/Camcraft@08c8a4ee974fc2ff0d5b4a7527e2a1e89080d0ca the kernel gives a region in CamCraft and in the tests of its own crates only, by the word of CamCraft's maintainer in its `host.rs`. The two switches are public, but this harness is neither of the two.

**What gets weaker.** The region stage of the kernel (its offsets, stock and keep-out steps) is not searched. CamCraft's change did that, not this one. `region_ops` still searches the booleans and offsets under it.

**Open, for the owner.** Whether to ask CamCraft's maintainer if this harness may use the feature `tests`.

**Dropped.** To take the filter and the `known/` entry out: the library is the same version and still panics. To delete the fixed input: it is the only one with a refused chain next to one of the class.

**Cost to change.** Low. With permission it is one line in `Cargo.toml`; the test then checks the kernel by itself.
