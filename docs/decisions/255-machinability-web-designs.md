---
issue: 255
summary: "machinability web reads SolidCraft designs (`.sc`, `.solidcraft`) in the browser: SolidCraft's own engine (git rev pinned, MIT OR Apache-2.0) built for wasm32 in its own workspace (`crates/machinability-sc`), exporting STEP for the page's reader; wasm-bindgen glue generated at build time with the import list pinned; the module loads only when a design is dropped; a failed feature is refused; no upload server"
---

## CamCraftLabs#255 - machinability web: SolidCraft designs on the page

**Decided.**

1. **The issue's first choice: SolidCraft's own engine, built for wasm32.** A new crate, `crates/machinability-sc`, calls the same path as `solidcraft run <design> --out <file>.step`, which the CLI uses (`crates/machinability/src/solidcraft.rs`): `solidcraft_engine::io::read_design_with_model`, `Session::opened_at_validating`, then the `file.export` command to STEP. In the browser SolidCraft writes the STEP file into its in-memory file system (`solidcraft_io::vfs`), and the crate takes it from there. The page's existing STEP reader (CamCraftLabs#97) reads that STEP, so a design gets the same checks, score, setups and findings as a dropped STEP file and as the CLI.
2. **Dependencies:** `solidcraft-engine` and `solidcraft-engine-app` from the public SolidCraft repository (https://github.com/tangency-labs/solidcraft, MIT OR Apache-2.0), pinned to the git commit `5811eb4e7f4bd1d1c9418e663f7f46686002f748` (version 0.61.0), `default-features = false` with only the `solidcore` kernel. `serde_json` for the command's parameters. `wasm-bindgen` `=0.2.130` (the version SolidCraft's tree already locks) for the one exported function.
3. **Its own workspace.** `crates/machinability-sc` is excluded from the root workspace and has its own `Cargo.lock`, so the 400 SolidCraft crates do not enter the lock, the build or the `cargo test --workspace` of every other crate. CI builds and tests it in its own job (`.github/workflows/machinability-web.yml`, job `design-reader`).
4. **wasm-bindgen glue, generated at build time.** The engine's dependencies call the clock, random numbers and JavaScript's global object through wasm-bindgen; with the throwing stubs of CamCraftLabs#97 decision item 4 the engine stops at its first call. `build.sh` runs the `wasm-bindgen` program of the pinned version (`--target web`), and checks the version first. `web/test.mjs` pins the module's import list (clock, random numbers, global object, wasm-bindgen's own helpers), so a new import fails the test.
5. **Loaded only for a design.** The module is large (below), so the page fetches it when the first `.sc` or `.solidcraft` file is dropped, and says so in the status line. A STEP file never loads it.
6. **A design whose feature fails is refused**, with SolidCraft's feature name and error, as the CLI refuses it: there is no part to check. A file that is not a zip container, or is larger than SolidCraft's own limit (`solidcraft_engine::io::limits::max_design_bytes`), is refused before it is read.
7. **Release profile of the crate: `opt-level = "z"`, thin LTO, `strip = true`.** Size matters more than speed here: the slowest test design converts and checks in 1.3 s.

**Why.** Measured on the 14 SolidCraft test designs (`tools/solidcraft-parts/designs/*.sc`):

- Every design converts in Node through the generated glue, and the page path (design to STEP to the page's reader to the analysis) gives the same rules with severity and count, setups and directions, score, verdict and marked faces as `machinability analyze` on the design's stored SolidCraft output (`data/machinability/solidcraft/<name>.brep.json`, which decision 33-solidcraft-input items 3 and 4 keep checked against the designs), and the findings of `data/machinability/expected.json`. Tests: `crates/machinability-sc/tests/designs.rs` natively, `crates/machinability-web/web/test.mjs` on the built module against the CLI binary, `web/smoke.mjs` dropping designs on the page in headless Chrome.
- Module size (`machinability_sc_bg.wasm` after wasm-bindgen): 152.3 MB, 38.9 MB with gzip, 29.4 MB with brotli; whether the web server compresses it is the server's setting. With `opt-level = "s"` and names kept it was 281 MB. The page's own module (3.6 MB) is unchanged and loads as before.
- Speed: in Node, a test design takes 50 ms to 1.3 s to convert and check (the slot plate, with 72 corners, is the slowest).
- Licences: the wasm build has 409 crates. All are permissive (MIT, Apache-2.0, BSD-2/3-Clause, Zlib, Unicode-3.0, CC0-1.0, Unlicense OR MIT, BSL-1.0 as one choice) except `smartstring` 1.0.1, MPL-2.0+: file-level copyleft, used unchanged from crates.io, not GPL or LGPL. No GPL or LGPL crate.

**Dropped.**
- *An upload server running the CLI*: the issue rules it out without an owner decision, and the page promises that the file stays on the computer.
- *Reading the design's zip and model JSON in our own code*: the design stores parameters and features, not the shape; the shape needs SolidCraft's kernel to rebuild it, which is item 1.
- *A local helper program the page talks to*: a second install for the user, and the page would no longer be static.
- *Throwing stubs instead of wasm-bindgen*: the engine calls the clock and the global object at once (item 4).
- *`opt-level = "s"` with names kept*: 281 MB raw. *Fat LTO with one codegen unit*: 137.7 MB (15 MB smaller than item 7), but a 15-minute build.

**Partial.** A design is checked as its STEP shape, so "Apply fix" on a design offers a changed STEP file, not a changed `.sc` (the SolidCraft plugin of CamCraftLabs#264 fixes the design itself). The first design waits for the module download; the browser caches it after that.

**Cost to change.** The SolidCraft version is one `rev` in `crates/machinability-sc/Cargo.toml` (and its lock); a new engine API touches only `src/lib.rs`. If SolidCraft ships its own wasm build of the exporter, `design.js` can load that instead, and `machinability-sc` goes away. The test designs and stored outputs stay the reference either way.
