## CamCraftLabs#291 - machinability: MACH-EDGE-ROUND, outside edge rounds and chamfers

**Proposed by the implementing PR; open for the owner.** The issue sets the rule and its two grades. The points below are the choices the issue left open.

1. **Rule.** `MACH-EDGE-ROUND`, severity `costly` in `rules.json`. One finding per round or chamfer (a chain of touching rounds of one radius is one finding). A stock fit is a note; anything else is costly.
2. **Rounds.** A convex cylinder face that sweeps less than 3 rad (area / (r x length)), and a convex torus or sphere face. The STEP reader gives no torus or sphere radius, so it is read from the mesh curvature (90th percentile, `edgegeo::mesh_radius`), and the swept angle is taken as 90 degrees. A round whose cylinder axis is along a tool direction is a plain profile, which any end mill cuts, and is not reported.
3. **Stock radii.** 1/16, 3/32, 1/8, 5/32, 3/16, 1/4, 5/16, 3/8, 7/16 and 1/2 in, the ANSI corner-rounding cutters of Machinery's Handbook 29th ed. p. 812. Little Machine Shop Catalog 33 p. 20 lists 1/16, 1/8 and 1/4 in corner-rounding end mills. A match is within 0.01 mm for an exact (cylinder) radius and within 2 % for a radius read from the mesh. The issue's metric radii (0.5, 1, 2, 3, 5 mm) are in neither page and are left out; the owner can add a catalogue page that lists them.
4. **Chamfer angles.** A chamfer is a note when its included angle is 60, 82 or 90 degrees, within 0.5 degree, from some tool direction that reaches it: 45, 60 and 90 degree double-angle cutters, MH 29e p. 814; 82 degree countersinks for deburring, LMS Catalog 33 p. 18; 90 degree chamfer drill-mills and 60 degree centre drills, LMS Catalog 33 p. 20. The issue's 100 and 120 degree tools are in neither page and are left out. Any other angle is costly and names the sine vise or tilting table.
5. **Chamfer shape.** A plane face no wider than a quarter of its length and no more than 12.7 mm (1/2 in) wide, between two plane faces it meets on convex edges, with its normal between theirs; or a cone with a constant angle to a tool direction (a countersink) and a slant width of at most 12.7 mm. The 12.7 mm and the quarter are our own screens, not sourced numbers. A chamfer face reported here is not reported again by MACH-ODD-ANGLE.
6. **Passes.** For any round that is not stock: a ball of `tool_min_radius` (the smallest tool, 3 mm by default) across the arc, for a 0.01 mm scallop (the issue's value). The step comes from the law of cosines on the arc (`edgegeo::passes`), our own geometry. On a large radius it matches the flat-surface scallop of a ball-ended cutter (Smith, *CNC Machining Technology* Vol. III, p. 313); a unit test checks that against `formulas::scallop_stepover`. The R7 test round takes 28 passes.
7. **Bottom and sides.** A round or chamfer is reported from the first direction that reaches it, the allowed setup directions first. When that is not the top, the finding says the part is turned and that the side counts in the setups. MACH-SETUPS counts it as usual.
8. **Sources.** MH 29e pp. 812, 814; LMS Catalog 33 pp. 18, 20; Smith Vol. III p. 313; Xometry Design Guide: CNC Machining p. 11 (complex 3D surfaces cost more machine time). All were read in the library copies.

**Why.** This rule is the issue's own split (a stock tool, one pass per edge, against 3D finishing), made concrete with only sourced stock sizes.

**Dropped.**
- Metric corner-rounding radii and 100 or 120 degree chamfer tools: no page read lists them (points 3 and 4).
- A separate rule for chamfers: the issue asks for one rule.
- Passes with a bull-nose tool: the issue names ball or bull-nose. The ball gives the upper bound and needs no corner radius setting.

**Cost to change.** The stock lists are `edges::STOCK_RADII_IN` and `edges::STOCK_ANGLES`, and the scallop is `edges::SCALLOP`. The chamfer screens are `edgegeo::MAX_CHAMFER_SHARE` and `MAX_CHAMFER_WIDTH`. `tests/edge_round.rs` and the `edgegeo` unit tests pin them. A new catalogue page adds its sizes to the list and its page to `rules.json`.
