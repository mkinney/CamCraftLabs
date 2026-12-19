---
issue: 121
summary: "nc-sim machine geometry and collision (CamCraftLabs#176): optional sourced table/column/head/enclosure boxes and one tool/holder envelope in the machine file; sampled vertical-cylinder checks report `NS-COLLISION` in the shared form; a missing solid, tool envelope, rotary move or too-long move is \"not simulated\"; seeded hits and a clear path use a test machine because the 770MX file has no sourced geometry yet"
---

## CamCraftLabs#121 - nc-sim step 4 (CamCraftLabs#176): machine geometry and collision

**Decided.** The machine file can carry `[geometry.table]`, `[geometry.column]`,
`[geometry.head]` and `[geometry.enclosure]` as axis-aligned boxes, plus one
`[collision]` tool and holder envelope. Every solid and the envelope carry `source` and
`basis`; a manual value also carries `page`. The loader refuses an empty source, a manual
value with no page, a box whose maximum is not above its minimum, and a tool or holder
size that is not finite and above zero (the holder may be zero in both sizes or above
zero in both).

`nc-sim` checks an accepted run against those solids. Lines and arcs are sampled in the
machine file's units; the step is at most the smaller tool or holder radius and half the
smallest box extent. At each sample, the vertical tool and holder cylinders are checked
against each box. A hit becomes one `NS-COLLISION` finding, severity `unsafe`, in the
shared form of CamCraftLabs#34, with the geometry source, the tool-envelope source, the
Z overlap and a suggestion. A move too long for the sample cap, a rotary move and a
missing solid or tool envelope make the whole collision check "not simulated", with the
reason; nothing is guessed. `--format json` adds a `collision` object with the status,
the reasons, every solid and the tool envelope; the brief output prints one collision
line.

**Why.** CamCraftLabs#176 asks for simple machine geometry with a source for each
dimension, a seeded tool-into-table hit, a seeded holder-into-column hit and no finding
on a clear program. The 770MX manual values on record give travel, spindle range and
spindle-to-table clearance, but no table, column, head or enclosure dimensions
(`docs/nc-sim-770mx-manual-values.md`). CamCraft's `tormach-770mx.mch` gives kinematics
and spindle data, not those boxes. Putting invented numbers in the real machine file
would be a guess, so the seeded cases live in `crates/nc-sim/tests/data/collision-test-mill.toml`,
marked as test fixtures, and the real 770MX file stays "not simulated" until the owner
supplies sourced values. The missing list is posted on CamCraftLabs#121.

**Dropped.**
- Reusing `camcraft-clcheck`'s `parry3d` shapes: that crate checks meshes and fixtures
  for posted toolpaths; this check needs axis-aligned boxes and vertical cylinders, and
  a new dependency in `nc-sim` is not justified for that.
- Continuous collision detection: sampling is simple and honest about its limit. A move
  that needs more than 8192 samples is "not simulated", not a silent miss.
- A per-tool tool table: `nc-sim` does not read one. The machine file gives one envelope
  with its own source; a program that uses another tool needs a machine file or a later
  tool-table step.
- Machine-coordinate geometry while work offsets are unknown: the path and the collision
  check share the simulator's stated assumption that work offsets are zero. The owner
  must give boxes in that frame, or a later step must track work offsets.

**Cost to change.** Adding sourced geometry to a machine file is data only. A different
shape, a per-tool envelope or real work-offset tracking is an engine change. The JSON
`collision` object is new; renaming its fields breaks callers.
