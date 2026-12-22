---
issue: 663
summary: "Refuse overflowing browser machine limits before JSON serialization; enforce zero limits"
---

## CamCraftLabs#663 - Preserve typed browser machine limits

**Decided.** The post checker browser form accepts only finite decimal numbers.
It refuses numeric overflow before serialization to JSON. Travel endpoints may
be equal and spindle/feed maxima may be zero, matching the existing Rust
`Limits` contract. An empty field still means the limit was omitted.

**Why.** JavaScript converts a sufficiently long decimal to infinity and JSON
serializes infinity as `null`. The Rust API reads a null optional limit as
absent. A typed spindle or feed maximum could therefore silently disappear.
The browser also refused zero maxima and equal travel endpoints that the
library already accepts and enforces. Synthetic form-to-WebAssembly tests
cover both boundaries without machine data or third-party CAM output.

**Dropped.** Relying only on Rust validation cannot distinguish a typed
overflow serialized as null from an omitted limit. Clamping overflow would
invent a machine limit. Changing the Rust format would affect existing callers
without fixing the browser conversion itself.

**Cost to change.** A different numeric format needs form validation and
browser-to-checker regression coverage. No dependency or schema changes here.

**Fold-in.** Carry `postcheck-web/web/limits.js` and its form-to-checker tests
into CamCraft's post checker browser integration alongside `camcraft-postcheck`.
No dependencies are added. Draft CamCraft issue: "Preserve finite machine
limits from the post checker form, including zero maxima and fixed travel
endpoints"; link back to CamCraftLabs#663. CamCraft's maintainer decides fold-in.
