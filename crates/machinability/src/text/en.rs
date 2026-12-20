//! The English texts of the machinability findings: the catalog that every other language falls
//! back to (text.rs; CamCraftLabs#711). One line for each text, sorted by id. `{name}` is replaced
//! by a value and must stay in a translation; it may move. `.one` is the text for exactly one and
//! `.other` the one for every other number. `D8` is a diameter and `R3` a radius, in mm.
//!
//! The ids end alike: `.what` is the problem (it follows the rule's title and a colon, so it starts
//! with a small letter), `.measure` the measured value, `.limit` what it is compared with, and
//! `.why` a sentence after the rule's reason.
//! Provenance: our own wording.

use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    // Faces and hole axes at an odd angle to the part's axes (`{axis}` is `+Z`, `-X` ...).
    ("angle.compound.what", "{thing} at a compound angle, {deg} deg from {axis}"),
    ("angle.compound.why", "It needs a compound sine plate, a tilting rotary table, or a 3+2 or 5-axis machine."),
    ("angle.face.why", "It needs a sine plate or sine vise, an angle plate, a tilting table or a 4th axis, or a 3D finishing path with a ball end mill."),
    ("angle.hole.why", "It needs a sine plate or sine vise, an angle plate, a tilting table or a 4th axis."),
    ("angle.hole_axis", "hole axis (faces {faces})"),
    ("angle.limit", "square to an axis, or 30, 45 or 60 deg about one axis (a standard angle cutter)"),
    ("angle.measure", "{deg} deg from {axis}"),
    ("angle.tilted.what", "{thing} at {deg} deg from {axis} (tilted about {about})"),
    // Bored holes. `bored_holes` is the name of a setting.
    ("bore.blind.limit", "{room} mm (D / 4) if bored"),
    ("bore.blind.measure", "{room} mm axial chip room"),
    ("bore.blind.no_measure", "axial chip room could not be measured"),
    ("bore.blind.what", "D{d} blind bore needs chip room if bored"),
    ("bore.blind.why", "Boring needs a drilled or roughed recess below the full-diameter wall. When the machining method is unknown, this is a note because circular milling does not need the D / 4 allowance; check the end mill's reach instead. Only axial depth is measured, not chip volume."),
    ("bore.long.what", "D{d} bore, {length} mm long"),
    ("bore.long.why", "Conventional boring bars reach about 5 x D; solid carbide bars about 8 x D. Circular milling needs an end mill with enough reach instead. Only this diameter's wall length is measured, not the smaller bore below a step."),
    ("bore.not_a_hole", "bored_holes: face {face} is not the wall of a round hole"),
    ("bore.through", "A through hole would exit square on outside face {face} through {floor} mm of material."),
    // Counterbores. `{screw}` is a cap screw (`M6`, `1/4`).
    ("cbore.at", "counterbore at {at}"),
    ("cbore.diameter.limit", "D{d} mm +/- {tolerance} for {screw}"),
    ("cbore.diameter.what", "D{d} counterbore over a D{hole} clearance hole"),
    ("cbore.diameter.why", "If this is for a cap screw ({screw}): its counterbore is D{d}, and a stock counterbore tool will not cut D{found}."),
    ("cbore.shallow.limit", "at least {head} mm ({screw} head)"),
    ("cbore.shallow.measure", "{depth} mm deep"),
    ("cbore.shallow.what", "D{d} counterbore over a D{hole} clearance hole, {depth} mm deep"),
    ("cbore.shallow.why", "If this is for a cap screw ({screw}): its head is {head} mm high and stands above the face."),
    ("cbore.shallow_too", "It is also {depth} mm deep, less than the {head} mm head."),
    ("cbore.unread", "The {screw} row of counterbores.json is not yet compared with p. {page} of the handbook."),
    // Chamfers on outside edges. `{side}` is the side of the part the tool comes from.
    ("chamfer.odd.limit", "a stock chamfer-tool angle: {list} deg included"),
    ("chamfer.odd.measure", "chamfer face {deg} deg to the face square to the tool: a {included} deg included tool"),
    ("chamfer.odd.what", "chamfer on an edge, {size}, {deg} deg to the face square to the tool, from the {side}: no stock chamfer tool"),
    ("chamfer.odd.why", "No stock chamfer tool has a {included} deg included angle, so the chamfer is cut flat with the part tilted to its angle (a sine vise or a tilting table: one more setup), or in many 3D passes with a ball end mill."),
    ("chamfer.size", "{width} mm wide, {length} mm long"),
    ("chamfer.tool", "{angle} deg chamfer mill from the {side}, 1 pass per edge: the chamfer on face {face}, {size}."),
    // A part that no vise can hold.
    ("clamp.limit", "two opposite flat faces that overlap by {grip} x {grip} mm or more"),
    ("clamp.measure", "no parallel pair"),
    ("clamp.what", "no two parallel faces to hold the finished part in a vise"),
    // Inside corners: sharp, with a small radius, and with a radius that is deep for its tool.
    // Coolant: material names, source notes and ids come from the material data.
    // `have` and `need` in measure/limit are CLI ids; the other uses are labels.
    ("coolant.deep", "Deep holes and pockets suffer first, because the chips must be carried out of them: {features}."),
    ("coolant.extra", "{material} wants {need} ({why}); the machine has {have}. {consequence} Source for this material: {source}. {suffers}"),
    ("coolant.features.one", "whole part; {n} deep feature"),
    ("coolant.features.other", "whole part; {n} deep features"),
    ("coolant.hole", "hole D{d}, {depth} mm deep ({ratio} x D) at {at}"),
    ("coolant.hot", "With less, the cut runs hot and the chips stay in the cut."),
    ("coolant.label.air", "Air blast only"),
    ("coolant.label.dry", "None (dry)"),
    ("coolant.label.flood", "Flood"),
    ("coolant.label.mist", "Mist"),
    ("coolant.limit", "{need} or more"),
    ("coolant.measure", "machine coolant: {have}"),
    ("coolant.more", "and {n} more"),
    ("coolant.no_deep", "The part has no hole deeper than {hole} x D and no pocket deeper than {pocket} x the tool diameter, so the whole part pays in tool life and finish."),
    ("coolant.parse", "coolant '{text}': use flood, mist, air or none"),
    ("coolant.pocket", "pocket floor face {face}, {depth} mm deep ({ratio} x the {tool} mm tool) near {at}"),
    ("coolant.tool_life", "The source says that less coolant mainly shortens the tool life."),
    ("coolant.what", "{material} ({id}) wants {need}, the machine has {have}"),
    ("coolant.whole", "whole part (the work material and the machine's coolant)"),
    ("corner.deep.measure", "depth {ratio} x tool diameter"),
    ("corner.deep.what", "inside radius R{r} is {depth} mm deep"),
    ("corner.deep.why", "The tool is {d} mm in diameter and must reach {depth} mm."),
    ("corner.sharp.at", "edge between face {a} and face {b} at {at}"),
    ("corner.sharp.limit", "at least {r} mm"),
    ("corner.sharp.measure", "inside radius 0 mm"),
    ("corner.sharp.what", "inside corner of faces {a} and {b}, {length} mm long, along {axis}"),
    ("corner.sharp.why", "The corner will have the radius of the tool, at least {r} mm."),
    ("corner.small.limit", "R{r} mm or more"),
    ("corner.small.measure", "R{r} mm"),
    ("corner.small.what", "inside radius R{r}"),
    // Holes that meet, break through their side, or start or end on a curved face. `{hole}` and
    // `{faces}` are `hole.name` and `faces.*`.
    ("cross.curved.limit", "a flat end square to the hole"),
    ("cross.curved.measure", "a curved end"),
    ("cross.curved.what", "{hole} starts or ends on curved {faces}"),
    ("cross.first", "Drill the {first} first: the {second} then keeps its point in solid material."),
    ("cross.limit", "a wall with no break"),
    ("cross.meet.what", "{a} and {b} meet"),
    ("cross.one_side", "Bad case: over part of the depth the axis of the hole lies outside the material, so the drill has metal on one side only and nothing holds its point."),
    ("cross.point_open", "point in the open"),
    ("cross.point_solid", "point in solid material"),
    ("cross.side.what", "{hole} breaks through its side at {faces}"),
    // Drafted walls. `{sides}` and `{faces}` are the counts below.
    ("draft.faces.one", "{n} face"),
    ("draft.faces.other", "{n} faces"),
    ("draft.measure", "{deg} deg per side from the {side} tool axis"),
    ("draft.odd.limit", "square to an axis, or a stock tapered end mill angle: {list} deg per side"),
    ("draft.odd.what", "drafted walls at {deg} deg, {sides}, {faces}: no stock tapered end mill has this angle"),
    ("draft.odd.why", "No stock tapered end mill cuts this draft: finish the walls in 3D with a ball end mill from the {side}, or change the draft to a stock taper ({list} deg per side)."),
    ("draft.sides.one", "{n} side"),
    ("draft.sides.other", "{n} sides"),
    ("draft.stock.limit", "a stock tapered end mill: {list} deg per side (within {tolerance} deg)"),
    ("draft.stock.what", "{deg} deg, {sides}, {faces}: a tapered end mill of {taper} deg per side from the {side}"),
    ("draft.stock.why", "These walls take a tapered end mill of {taper} deg per side, from the {side}, in the setup that cuts the rest of that side."),
    // The faces of a finding, inside other texts.
    ("faces.one", "face {faces}"),
    ("faces.other", "faces {faces}"),
    // A part too thin to grip.
    ("grip.limit", "{grip} mm or more to grip in a vise"),
    ("grip.what", "the part is {t} mm thick along {axis}"),
    ("grip.why", "A vise needs about {grip} mm of the part between its jaws, and the cut must stay above the jaws; this part is {t} mm thick in all."),
    // Drilled holes. `{thread}` is a thread such as `M6x1`.
    ("hole.at", "hole D{d} at {at}"),
    ("hole.at_tap", "hole D{d} (tap drill for {thread}) at {at}"),
    ("hole.deep.measure", "depth {ratio} x diameter"),
    ("hole.deep.what", "D{d} hole, {depth} mm deep"),
    ("hole.name", "D{d} hole"),
    ("hole.size.limit", "a common drill size"),
    ("hole.size.measure", "D{d} mm"),
    ("hole.slanted.limit", "square (0 degrees)"),
    ("hole.slanted.measure", "{angle} degrees off square"),
    ("hole.slanted.what", "D{d} hole meets face {face} at {angle} degrees to its axis"),
    ("hole.small.deep", "the hole is deeper than {ratio} x its diameter"),
    ("hole.small.limit", "D{d} mm or more"),
    ("hole.small.tough", "{material} work-hardens or is tough"),
    ("hole.small.why", "It is costly here because {reasons}."),
    ("hole.through", "The material under the floor is {floor} mm (less than {ratio} x the diameter), and a drill would come out square on an outside face (face {face}), so a through hole is one of the fixes."),
    // Limits that several rules use.
    ("limit.mm", "{limit} mm or more"),
    ("limit.ratio", "ratio {limit} or less"),
    // The end of a list: `1, 2 or 3`, `this and that`.
    ("list.and", "{list} and {last}"),
    ("list.none", "none"),
    ("list.or", "{list} or {last}"),
    // Features narrower than the smallest tool.
    ("narrow.limit", "{tool} mm or more (the smallest tool)"),
    ("narrow.measure", "width {width} mm"),
    ("narrow.what", "pocket, slot or engraving (floor face {face}) is {width} mm wide and {depth} mm deep"),
    ("narrow.why", "The smallest tool in the set is {tool} mm in diameter; this feature is {width} mm wide."),
    // Where a finding is. `{at}` is a point: `(18.0, 26.0, 2.0)`.
    ("place.near", "{thing} near {at}"),
    ("place.slot", "floor face {face} and walls {walls}"),
    ("place.two", "{a} and {b}"),
    ("place.wall", "face {face} (other side: face {other}) near {at}"),
    ("place.whole", "whole part, centre {at}"),
    // Deep narrow pockets and slots.
    ("pocket.measure", "depth {ratio} x width"),
    ("pocket.what", "pocket or slot floor (face {face}) is {depth} mm deep and {width} mm wide"),
    ("pocket.why", "A tool narrower than {width} mm must reach {depth} mm."),
    // Rounds on outside edges. `{radius}` is `R3.00` or `round.about`, `{inch}` a fraction (`1/8`).
    ("round.about", "about R{r}"),
    ("round.at_corner", "at a corner"),
    ("round.limit", "a stock corner-rounding radius: {list} in"),
    ("round.no_passes", "No pass count is given: the smallest tool radius (R{ball} mm) must be larger than the {scallop} mm scallop."),
    ("round.odd.measure", "{radius} mm round, not a stock corner-rounding radius"),
    ("round.odd.what", "{radius} mm round {place}, from the {side}: no stock corner-rounding cutter"),
    ("round.odd.why", "No stock corner-rounding end mill has this radius, so it is finished in 3D with a ball or bull-nose end mill in many stepover passes."),
    ("round.on_edge", "on an edge, {length} mm long"),
    ("round.passes", "About {n} passes along the edge with an R{ball} ball end (the smallest tool radius) for a {scallop} mm scallop: a step of {step} mm across the {arc} deg arc."),
    ("round.stock.measure", "{radius} mm round: {inch} in, a stock corner-rounding radius"),
    ("round.stock.what", "{radius} mm ({inch} in) round {place}, from the {side}"),
    ("round.stock.why", "Use a {inch} in corner-rounding end mill from the {side}, one pass per edge."),
    ("round.too_large", "It is larger than the largest stock cutter ({inch} in)."),
    ("round.turned_counted", "The part is turned for this side; the side is counted in the setups."),
    ("round.turned_extra", "The part is turned for this side; it is one setup more than the setups of the rest of the part."),
    // The setups of the part (`{setups}` is `2 setups: top, front`).
    ("setups.limit", "1 setup"),
    ("setups.measure", "{n} setups"),
    ("setups.what", "the part needs {setups}"),
    // Slots cut at full width.
    // Shop report: verdict, problems and setup descriptions arrive already worded.
    ("shop.coolant", "Coolant"),
    ("shop.face", "face {face}"),
    ("shop.material", "Material"),
    ("shop.mm", "{radius} mm"),
    ("shop.radius", "Smallest tool radius"),
    ("shop.setups", "Setups"),
    ("shop.title", "Machinability"),
    ("shop.verdict", "Score {score} of 100 ({verdict}): {problems}."),
    ("slot.limit", "{limit} x width or less"),
    ("slot.what", "slot is {width} mm wide and {depth} mm deep in {material}"),
    ("slot.why", "The width matches a common end mill; full-width engagement is assumed. A smaller tool cutting in side passes may be suitable. The 1 x steel limit is extended conservatively to stainless, cast iron and ISO S alloys; other materials use the general pocket ratio."),
    // Walls of tubes and round bosses.
    ("tube.tall.measure", "height {height} mm, wall {t} mm: ratio {ratio}"),
    ("tube.thin.measure", "wall {t} mm"),
    ("tube.what", "round wall of a bore D{d} is {t} mm thick and {height} mm high"),
    // Faces no tool reaches. `{kind}` is the kind of surface (`plane`, `cylinder`), `{directions}`
    // a list.
    ("undercut.measure", "{percent}% of the area unreachable"),
    ("undercut.none", "No allowed direction reaches it."),
    ("undercut.part", "Only {directions} reach part of it."),
    ("undercut.what", "{kind} face {face} ({area} mm2) is {percent}% unreachable"),
    // Thin flat walls.
    ("wall.high.what", "face {face} is {t} mm thick and {height} mm high"),
    ("wall.tall.measure", "height {height} mm, thickness {t} mm: ratio {ratio}"),
    ("wall.thin.measure", "thickness {t} mm"),
    ("wall.what", "face {face} is {t} mm thick"),
    // A part that is a small share of its stock block.
    ("waste.limit", "{percent}% or more"),
    ("waste.measure", "part {part} mm3 of a {block} mm3 block: {percent}%"),
    ("waste.what", "the part keeps {kept}% of its stock block; {chips}% becomes chips"),
    ("waste.why", "Most of the block becomes chips: {chips}% of it."),
    // The material between a hole and a side face or another hole.
    ("web.edge.limit", "{ratio} x D = {limit} mm or more"),
    ("web.edge.measure", "centre {centre} mm from the side ({ratio} x D)"),
    ("web.edge.why", "If a screw or pin carries load here, the edge can tear: the 1.5 x D edge distance is a strength rule for joints, not a cutting rule. A bearing or clearance bore may be fine."),
    ("web.measure", "web {web} mm"),
    ("web.pair.what", "holes D{a} at {at} and D{b} at {other} leave a web of {web} mm between them"),
    ("web.side.what", "hole D{d} at {at} leaves a web of {web} mm to side face {face}"),
];
