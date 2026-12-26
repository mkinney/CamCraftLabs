---
issue: 1338
summary: "Machinability is tested against the newest SolidCraft: the plugin CI's host moves from 0.60.2 to 0.73.0; two click sequences follow the new fillet answers; the release tooling's pin waits for Moldability"
---

## CamCraftLabs#1338 - Machinability on the newest SolidCraft

**Decided.** The SolidCraft command line the plugin's CI uses (`crates/machinability-plugin/ci/install-tools.sh`) moves from 0.60.2 to 0.73.0, the newest release at this date, checked against the SHA-256 GitHub lists for the Linux x86_64 asset. The two click sequences that recorded 0.60.2's fillet answers (`refused-corner-hole`, `refused-corner-pin`) record 0.73.0's. The release tooling's pin
(`release/solidcraft-machinability/repo/ci/install-tools.sh`) stays 0.60.2 for now: the template test `the_tools_are_pinned_with_their_digests` keeps Machinability and Moldability on the same pin, and this issue is Machinability alone. The plugin's minimum SolidCraft stays 0.60.2: the manifest, the changelog and the pages do not change.

**Why.** CamCraftLabs#1338 asks that every button be pressed once in the newest SolidCraft. On 2026-12-26 the whole headless suite ran against 0.73.0 on macOS (arm64): `plugin check`, the package's 60 test cases (the panel, clicks on findings, the jaws, every fix, Make it, the intent, undo), the release zip and its check, the install, and all 26 click sequences. All passed. The only two differences from 0.60.2 are the host's own answers: 0.73.0 builds the fillet of the corner beside a cross hole, so the plugin rounds 8 corners where 0.60.2 made it leave 7, and its refusal reason lost the "not supported yet:" prefix. Neither is a fault of the plugin. The CI pin moves so that the `machinability_plugin` lane keeps proving the plugin against the newest host; it passed on 0.73.0 with this change, the lanes that need the STEP reader container included.

**Dropped.** Moving the release tooling's pin in the same change: the template test refuses it while Moldability stays on 0.60.2, and moving Moldability is another plugin's work, unproved here. The owner decides when the two move together (Make Parametric and Shop Recipes are already on 0.67.0). Moving the wasm-tools pin (1.243.0 works and need not move). Raising or lowering the plugin's minimum SolidCraft (the promise stays 0.60.2, as the changelog and the pages say). Updating the provenance comments that record what was checked against 0.60.2 (they say what was true then). Rewriting the public README's walkthrough line (it stays true: the steps were walked through on 0.60.2).

**Cost to change.** To move the release pin later: change the version and the digest in the two `install-tools.sh` files of Machinability and Moldability together, run both plugins' CI lanes, and update any sequence expectation that records an answer of the old host.
