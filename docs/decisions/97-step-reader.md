---
issue: 97
summary: "machinability in the browser: `monstertruck-io` reads the STEP file, our own mesher (with `spade`) meshes each face; same findings as the CLI on the eight test parts; exact for planes and cylinders, other surfaces numeric; no wasm-bindgen of our own (throwing import stubs); `truck` and `ruststep` dropped"
---

## CamCraftLabs#97 - machinability in the browser: the Rust STEP reader

**Decided.**

1. **Reader: `monstertruck-io` 0.4.3** (Apache-2.0), feature `step` only. It parses the STEP file (ISO 10303-21) and converts each shell into B-rep topology with exact geometry: faces with their surface (plane, cylinder, cone, sphere, torus, swept, B-spline), oriented edge loops and edge curves. `monstertruck-topology` 0.4.3 (same project and licence, already in its tree) is a direct dependency only to name the shell type.
2. **Our own face mesher, with `spade` 2.15** (MIT OR Apache-2.0) for the constrained Delaunay triangulation. Each edge curve is cut into points once (at most 0.1 mm from the curve and 0.3 rad of turn per step, the deflection and angle of the OpenCascade reader), so neighbour faces share their boundary points and the mesh has no gaps. Each face is triangulated in its own (u, v) plane and mapped back. Planes and cylinders have exact maps (a cylinder in arc length and height, pressed flat along the height so the triangles run along it); the face area of these two kinds is the exact B-rep area, from a fine boundary. Other surfaces use the surface's own evaluation and nearest-point search (`crates/machinability-web/src/chart.rs`).
3. **The analysis is unchanged.** The reader writes the same `Brep` form as the OpenCascade container (`crates/machinability/src/brep.rs`, the seam that CamCraftLabs#33 left for this), and the page runs the `machinability` crate on it: all checks of the CLI run in the browser. Length units: millimetre, inch and metre files are scaled to mm; any other unit is refused. A file with an open shell is refused (the sign of the volume decides the side of every face, and an open shell has none).
4. **No wasm-bindgen of our own.** The module has the plain C interface of nclint-web. The reader's dependencies (`getrandom`, `chrono`, `web-time`) link 15 wasm-bindgen host imports; the glue gives each one a function that throws, so a call would be a clear error, never a silent wrong answer, and a module that traps is replaced by a fresh instance. The Node test runs all eight parts with these stubs: none is called.

**Why.** Measured on the eight test parts (`data/machinability/parts/*.step`) with the stored OpenCascade output as the reference:

| Crate (compared) | Licence | Reads the 8 parts | Mesh | In wasm32 with plain imports |
|---|---|---|---|---|
| `truck-stepio` 0.3.0 + `truck-meshalgo` 0.4.0 | Apache-2.0 | yes, same face counts | wrong: `clean` face 15 (top face with a pocket and a hole) 222 mm2 against 378.5; `undercut` did not finish in 10 minutes (both `triangulation` and `robust_triangulation`) | not reached |
| `monstertruck-io` 0.4.3 + `monstertruck-meshing` 0.4.3 | Apache-2.0 | yes, 2 to 6 ms a part | areas close to OpenCascade | the mesher calls the clock (`performance.now` through wasm-bindgen) and fails at the first part; the reader alone calls no host import |
| `ruststep` 0.4.0 | Apache-2.0 | parser only | none | not tried: it is the Part 21 parser under `truck-stepio`; alone it leaves the whole B-rep conversion to us |

With `monstertruck-io` and our mesher, the browser path gives the CLI's findings on all eight parts: the same rules with the same severity and count, the same setups and directions, score, verdict and marked faces (`crates/machinability-web/tests/parts.rs` natively, `web/test.mjs` on the built `.wasm` against the CLI binary). Face kinds, concave flags, plane normals and radii are equal, areas within 0.2% and volumes within 1% of OpenCascade.

Licences: the wasm build pulls 102 crates from crates.io. All are permissive: Apache-2.0, MIT, MIT OR Apache-2.0, BSD-2-Clause (`Inflector`), BSL-1.0 (`xxhash-rust`), Zlib (`foldhash`), Unlicense OR MIT, Unicode-3.0. No GPL or LGPL.

**Dropped.**
- *`truck-stepio` with `truck-meshalgo`*: the mesher is wrong on one part and hangs on another (table above).
- *`monstertruck-meshing`*: works natively, but needs wasm-bindgen glue in the browser (a build tool and generated JavaScript), which nclint-web avoided on purpose.
- *`ruststep` alone*: means writing the topology and geometry conversion that `monstertruck-io` gives.
- *OpenCascade compiled to WebAssembly*: LGPL code linked into the page, against the GPL/LGPL boundary of AGENTS.md.
- *The wasm-bindgen CLI*: see `monstertruck-meshing`; the stubs are enough while the reader calls no host import.

**Partial.** Plane and cylinder faces are exact and pinned by the eight test parts. Cone, sphere, torus and freeform faces go through the numeric map; no test part has them yet. A cylinder face that closes on itself without a seam edge is refused with the face named. Shells are read in their own coordinates: an assembly that places parts by a transform is not assembled. The module is 3.0 MB (nclint-web: 0.65 MB).

**Cost to change.** The reader is `step.rs` and `chart.rs` behind one function, `step::read(&str) -> Brep`; another reader replaces only these two files. The mesher (`mesh.rs`) depends only on `spade`. If the reader starts to call a host import, the Node test fails on the named import.
