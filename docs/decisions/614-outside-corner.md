---
issue: 614
summary: "the outside corner behind a rounded inside corner is a second measure of MOLD-CORNER (title \"Corner radius\"): the section across the corner along its bisector over 1.25 x the wall (our own choice) is a finding, the outside radius should be inside radius + wall (Rosato, Fictiv, Bayer p. 21, Ticona TDM-1 p. 64); parting-line edges, rib and boss joints left out; Round corners fillets the outside edges with inside radius + wall, and rounds the outside behind a sharp inside corner in the same step"
---

## CamCraftLabs#614 - The outside corner behind a rounded inside corner

**Decided.** The outside corner is a second measure of `MOLD-CORNER`, not a new rule id, and the
rule's title becomes "Corner radius". For each rounded inside corner (a concave cylinder that is
no hole and spans less than about 172 deg) a ray from the middle of the rounding along the corner's
bisector measures the section across the corner to the outside. When that section is over
1.25 x the nominal wall (`outside_section_ratio` in `data/mold/rules.json`) it is a finding;
corners that share a wall are one finding. Left out: an outside edge that lies in the parting
plane, a rounding next to a rib side or a boss, and a ray that leaves through no outside corner.
Sharp inside corners are not measured this way: they stay the existing inside finding. **Round
corners** (`fix-corners`) now also fillets, in the same undo step, the sharp outside edges behind
the sharp inside edges it rounds (radius: the inside fillet plus the wall) and the sharp outside
edges of an outside-corner finding (its inside radius plus the wall), one `solid.fillet` per
radius. A casting check keeps the old fix (the outside measure runs for injection only).

**Why.** The `MOLD-CORNER` row already says outside radius = inside radius + wall (Rosato p. 727,
Fictiv p. 12); the issue adds Bayer, Part and Mold Design: Thermoplastics, p. 21 and Ticona,
Designing With Plastic: The Fundamentals (TDM-1), p. 64. One rule keeps one source list and one
sketch, as `MOLD-RIB` and `MOLD-BOSS` hold more than one measure (CamCraftLabs#568). The 1.25 x is
our own choice: none of the cited pages gives a limit; the issue's example (wall 2, inside R1,
square outside: 3.24 mm, 1.62 x) is caught, and a radius a little under inside plus wall is not.
The measure is taken on the part, so it holds for corners that are not right angles. Rounding a
sharp inside corner alone would make its outside corner a new finding, and the fix's own judge
would delete the change; rounding both together is what the rule's suggestion already says. A
parting-line edge stays sharp so the two halves shut off on it.

**Dropped.** A new rule id (`MOLD-CORNER-OUT`): it needs its own sketch, a stored test part in
`expected.json` with SolidCraft output (no SolidCraft here), and repeats the MOLD-CORNER sources.
Measuring sharp inside corners too: that finding is already reported, and its fix now rounds both
sides. Letting the judge accept a new outside-corner finding after an inside fix: it would leave
the part worse after one press.

**A round outside corner that is too small.** A sharp inside corner whose outside corner is
already round, but with a radius under the inside radius plus the wall (wall 2, inside R1: any
outside radius under about 1.79 mm), would pass the inside rounding and then show a new
MOLD-CORNER finding. The fix cannot round an outside corner that is already round: that radius
belongs to another feature. So the fix leaves that finding whole, changes nothing for it, and says
`Finding N: the outside corner behind it is R1: change it to R3 in its feature.` (the same way as
"change the small radius in its feature"). The test uses the right-angle section; the judge still
checks the real part afterwards. Found in review of PR 650.

**Open.** The Bayer (printed p. 21) and Ticona TDM-1 (printed p. 64) pages were read from library
copies in the review of this PR and say what the row says. The fix's SolidCraft run on the `draft`
box (`package-tests/fix-corners.json`, CI) runs two fillet steps and passed in CI. The outside-only
path (one R3 fillet on the `filleted` part) runs in SolidCraft nowhere yet: it needs a `filleted.sc`
design, and only `filleted.json` exists.

**Cost to change.** Local: `crates/mold/src/corner_out.rs`, the Corners branch of
`crates/moldability-plugin/src/fix.rs` and the MOLD-CORNER row of `data/mold/rules.json`. A new
rule id later needs the rule row, a sketch and a stored test part.
