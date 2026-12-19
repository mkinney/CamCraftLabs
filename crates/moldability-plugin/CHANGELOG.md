# Changelog

What changed for users of the moldability SolidCraft plugin. Each release's section is also the
section of `CHANGELOG.md` in `mkinney/solidcraft-moldability`, which the release workflow
publishes as the release notes.

## [Unreleased]

- Gussets are checked (MOLD-GUSSET): one higher than 95 % of the boss, wall or rib it braces, or thicker than 2/3 of the wall, is costly; thickness from 1/2 to 2/3 of the wall and a sharp inside corner at the boss are notes. Each finding gives the height ratio and the thickness ratio. A gusset is no longer reported as a rib (CamCraftLabs#624).
- A boss that stands close to a side wall without touching it (clear gap under 3 mm), or two bosses less than 2 x the wall apart, are reported (MOLD-BOSS-GAP). The gap is measured clear, from the outside of the boss; a wall that the boss runs into, or that a rib ties to it, is not reported, and each other wall near the boss still is. Round strokes of raised lettering are left to MOLD-TEXT (CamCraftLabs#625).
- A new process, **Molded rubber**, for seals, grommets and lip seals in one generic rubber, with a hardness field (Shore A). The part is checked for a knife edge that tears (a lip that runs out to 0 mm needs a flat of at least 0.25 mm), a hole deeper than 2 x its diameter or narrower than 1.27 mm, a corner radius under 0.25 mm seen from the top (a note up to 1.27 mm), a round on an edge at the parting line, and an undercut. A rubber stretches off the core, so an undercut is a cost with its measured per cent and no limit, not "Cannot be made as designed"; a hardness under 30 or over 80 Shore A with an undercut gets a note. No rib, boss or gate advice. The numbers are from the Minnesota Rubber and Plastics design guide (2011). **Make mold** refuses this process with the reason (CamCraftLabs#619).

## [0.2.0] - 2026-12-18

- New check: deep core pins (MOLD-CORE-PIN). A round hole along the pull is costly when it is too deep for its diameter: a blind hole over 3 x (over 2 x below 12.7 mm), a through hole over 6 x, with a note from 4 x for small through holes (CamCraftLabs#621).
- New check: the bending strain of a snap-fit arm (MOLD-SNAP). Give the faces of each straight arm in the new **Snap-fit arms** field of the check dialog, as `F3,F4,F5` (`;` between arms). The finding shows the arm's length, thickness and hook height with the strain: over the plastic's limit for one assembly it will fail, and over 60 % of that limit a note says "for one assembly only". ABS, polycarbonate and nylon have a limit; for other plastics a note shows the strain without one. Without a picked arm nothing changes (CamCraftLabs#615).
- New materials: acetal, nylon 6 and 66 (plain and glass-filled), polycarbonate and TPU. Glass-filled grades ask for at least 1 degree of draft, and each material has its own limit for an undercut stripped off the core. Where the makers' guides give no wall range, the wall is not checked and a note says so (CamCraftLabs#628).
- Fixed: the status after a fix or **Make mold** lost its last sentence ("Undo to go back.") or left an empty row (CamCraftLabs#607).
- A hole too near the edge of the part or another hole is reported (MOLD-HOLE-EDGE): the web beside it under 1 x the hole diameter, as a note, and as costly in a glass-filled grade (`pa66-gf`, `pa6-gf`); click it to select the hole and the edge. The dialog does not yet ask for a filled plastic that is not in its list, or which holes are threaded (3 x then): `mold check --glass-filled --threaded` does (CamCraftLabs#613).
- **Make mold** makes a three-plate mold for a pin gate: the runner lies between a sprue plate and a floating plate, and a pin gate sits under the part, where the flow path is shortest (MOLD-GATE-PIN). The notes say how far each plane must open and in which order. Two and four cavities are options of `mold make --cavities` (CamCraftLabs#608).
- A glass-filled resin on a long part is checked for warp (MOLD-SHRINK-ANISO): it shrinks less along the flow than across it, so a one-way flow over 50 mm is costly, and a middle gate or several gates give a note (CamCraftLabs#645).
- Gravity casting reports hot spots where walls meet (CAST-JUNCTION): when the largest circle that fits in an L, T or X junction is over 1.2 x the thickest wall there, the metal freezes last and can shrink inside. The finding gives the circle, the walls and the fixes: a thinner joining wall with a small fillet, staggered instead of crossing ribs, a cored junction or a feeder. **Make mold** also reports a riser or an ingate planted on a wall (CamCraftLabs#646).
- Outside corners are checked (MOLD-CORNER, now titled "Corner radius"): a square or small outside corner behind a rounded inside corner leaves a thick lump that sinks. It is reported when the section across the corner is over 1.25 x the wall; the outside radius should be the inside radius plus the wall. **Round corners** rounds such an outside corner with that radius, and when it rounds a sharp inside corner it now rounds the outside corner behind it in the same undo step. An outside edge on the parting plane stays sharp (CamCraftLabs#614).
- **Make mold** now chooses the gate from the part: into the thickest wall at the parting line, at an end of the long axis, with the shortest flow path, and never on a cosmetic face. The panel shows a `Gate: ...` note with the place and the reason, and a `Weld-line risk` note behind each hole in the part. A flow path above the material's ratio is reported (CamCraftLabs#578).
- **Make mold** and `mold make --gate` take the gate type: edge (the default, as before), fan, tab or tunnel (submarine), each sized by its rule with its book and page (MOLD-GATE-FAN, MOLD-GATE-TAB, MOLD-GATE-TUNNEL). An unknown type is refused (CamCraftLabs#577).

## [0.1.1] - 2026-12-16

- A **Hints** table below the findings: where to gate, where weld lines are likely (behind holes, round boss cores, between gates) and the last place to fill, as advice with the rule and the book each comes from. Click a hint to select its faces (CamCraftLabs#571).
- **Make mold** in the panel cuts the mold of `mold make` into the design in one undo step: a two-plate injection mold with sprue, runner, gate, vents, ejector and dowel holes for the machine chosen in Settings (new field), or a gravity mold. The shot, clamp, flow and size findings show in the panel, and a mold that does not fit the machine is refused with the reason (CamCraftLabs#576).
- The dialog takes side actions: the ways slides leave the part, across the pull (`+y`, or `+y;-x`). An undercut that a side action frees is now a costed finding (MOLD-SIDE-ACTION) with the slide's travel, angle pin and heel block, not "Cannot be made as designed" (CamCraftLabs#569).
- Ribs set too close together are reported (MOLD-RIB): parallel ribs less than 2 x the wall apart, centre to centre, as costly, and from 2 to 3 x as a note (CamCraftLabs#568).
- A boss joined to a wall or rib is found as a boss, not reported as a thick section (MOLD-THICK). When the joint itself is a thick lump, a MOLD-BOSS finding asks for a thin connecting rib instead (CamCraftLabs#568).
- The pull can be any direction: pick a flat face (the pull is the way it faces) or a straight edge, or type x,y,z. Before, the panel offered only the six axes.
- The README shows the plugin in SolidCraft: the install dialog, the review screen, the panel with its findings, draft, undercut and thin-wall findings marked on the model, and a clean part. The plugin's page in the SolidCraft Workshop shows a cover and four of these pictures.
- The README's install section says why the Mac App Store build of SolidCraft installs from a `.zip` only.
- Fixed: the rounded inside corner of a cylinder face could be reported as a sharp inside corner (MOLD-CORNER). The checks now take a cylinder's normal along its radius (CamCraftLabs#428).

## [0.1.0] - 2026-12-12

- First release: the mold checks (draft, undercuts, walls, corners, ribs, bosses; gravity casting) in a SolidCraft panel.
