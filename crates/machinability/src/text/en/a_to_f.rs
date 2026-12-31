//! The English texts whose ids start with a to f. The notes on ids and placeholders are in
//! en.rs. Provenance: our own wording.

use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    // Hints about a part that is clamped again (CamCraftLabs#1294), as `hints.*`; `{side}` is a side
    // of the part (`top`).
    ("again.mark_corner", "This part also fits in the wrong way round in the {side} setup, and most of it then looks right. Mark the zero corner before you take the part out."),
    ("again.one_line", "Two bores on one line ({faces}) are cut from two sides, so they can end up out of line."),
    ("again.one_line_design", "If they must line up, change the part so that both are bored from one side: nothing between them, and the wider one towards the tool."),
    ("again.one_line_same", "Bore both in the {side} setup."),
    // Faces and hole axes at an odd angle to the part's axes (`{axis}` is `+Z`, `-X` ...).
    ("angle.compound.what", "{thing} at a compound angle, {deg} deg from {axis}"),
    ("angle.compound.why", "It needs a compound sine plate, a tilting rotary table, or a 3+2 or 5-axis machine."),
    ("angle.face.why", "It needs a sine plate or sine vise, an angle plate, a tilting table or a 4th axis, or a 3D finishing path with a ball end mill."),
    ("angle.hole.why", "It needs a sine plate or sine vise, an angle plate, a tilting table or a 4th axis."),
    ("angle.hole_axis", "hole axis (faces {faces})"),
    ("angle.limit", "square to an axis, or 30, 45 or 60 deg about one axis (a standard angle cutter)"),
    ("angle.measure", "{deg} deg from {axis}"),
    ("angle.tilted.what", "{thing} at {deg} deg from {axis} (tilted about {about})"),
    // The bends of a sheet-metal part. `{k}` and `{k_along}` are factors of the thickness; the
    // sentences of the source that follow `bend.why.*` come from materials.json.
    ("bend.at", "bend faces {faces} near {at}"),
    ("bend.limit", "{r} mm or more ({k} x {t} mm)"),
    ("bend.measure", "inside radius {r} mm"),
    ("bend.none.what", "the {t} mm sheet is bent with no inside radius"),
    ("bend.unchecked.material", "The bend radius is not checked: {material} is not in the table of least bend radii."),
    ("bend.unchecked.thickness", "The bend radius is not checked: the table of least bend radii has no value for {material} at {t} mm."),
    ("bend.what", "the {t} mm sheet is bent to an inside radius of {r} mm"),
    ("bend.why.given", "{material} {t} mm thick takes an inside radius of {r} mm or more ({k} x the thickness) with the bend across the rolling grain; along the grain the limit is {along} mm ({k_along} x)."),
    ("bend.why.no_along", "{material} {t} mm thick takes an inside radius of {r} mm or more ({k} x the thickness) with the bend across the rolling grain; along the grain the limit is higher, and the table gives no number for it."),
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
    // The finding card in Markdown and on the static page; the reports use some of its labels too. The
    // ids without a placeholder are labels in bold before their text.
    ("card.fix", "Fix:"),
    ("card.measure", "{measured}; limit {limit}"),
    ("card.measured", "Measured:"),
    ("card.no_fix", "no safe fix: {reason}"),
    ("card.none", "No findings."),
    ("card.sources", "Sources ({n}):"),
    ("card.trade_off", "Trade-off: {text}"),
    ("card.where", "Where:"),
    ("card.why", "Why it matters:"),
    // Counterbores. `{screw}` is a cap screw (`M6`, `1/4`).
    ("cbore.at", "counterbore at {at}"),
    ("cbore.diameter.limit", "D{d} mm +/- {tolerance} for {screw}"),
    ("cbore.diameter.what", "D{d} counterbore over a D{hole} clearance hole"),
    ("cbore.diameter.why", "If this is for a cap screw ({screw}): its counterbore is D{d}, and a stock counterbore tool will not cut D{found}."),
    ("cbore.screw_inch", "{size}-inch"),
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
    // A thinner plate would do (CamCraftLabs#1294), as `hints.*`; `{thin}` and `{thick}` are `25 mm` or `1-1/8 in`.
    ("cheaper.plate", "This part is {high} mm thick."),
    ("cheaper.plate_check", "This counts with the two outer faces left as the plate comes. Dealers stock different sizes, so ask yours."),
    ("cheaper.plate_step", "At {most} mm or less, {thin} plate is enough; now it takes {thick} plate."),
    // A part that no vise can hold.
    ("clamp.limit", "two opposite flat faces that overlap by {grip} x {grip} mm or more"),
    ("clamp.measure", "no parallel pair"),
    ("clamp.what", "no two parallel faces to hold the finished part in a vise"),
    // The command line. Words that start with `--`, the commands, the ids and the choices between `|` are
    // typed by the user and stay as they are; words in capitals (MM, WORDS) stand for a value.
    ("cli.argument", "unknown argument {argument}"),
    ("cli.bored_hole", "bored-hole: give nonnegative wall face ids"),
    ("cli.error", "machinability: {error}"),
    ("cli.finding", "'{text}': a finding number"),
    ("cli.finding_and_like", "--finding and --like do not go together"),
    ("cli.fix.out", "--out is needed: the file for the changed STEP"),
    ("cli.fix.rule", "--rule is needed ({rule})"),
    ("cli.fix.wrote", "wrote {file}"),
    ("cli.fix.wrote_two", "wrote {file} and {design}"),
    ("cli.format.finishes", "finishes takes only --format text|json"),
    ("cli.format.unknown", "unknown format {format}"),
    ("cli.like", "--like: a finding number"),
    ("cli.machine.none", "no machine matches '{query}'"),
    ("cli.machine.specs", "[specs]"),
    ("cli.material.none", "no material matches '{query}'"),
    ("cli.needs_value", "{option} needs a value"),
    ("cli.number", "{option}: a number"),
    ("cli.number_mm", "{option}: a number in mm"),
    ("cli.travel_twice", "give --machine or --travel once, not both"),
    ("cli.triple", "'{text}': give X,Y,Z"),
    ("cli.usage", "usage:
  machinability analyze <part.step|part.solidcraft|part.json> [--format text|json|markdown|report]
                        [--directions top|6|4axis|4axis-b|4axis-reclamp|3+2|+z,-x,..]
                        [--tool-min-radius MM] [--stock X,Y,Z] [--travel X,Y,Z | --machine ID]
                        [--workholding-height MM] [--tool-length MM] (Z room; default each 100 or a quarter of Z travel, the less)
                        [--min-drill MM] (smallest practical drill, default 2.5; 0: no small hole check)
                        [--vise-width MM] (vise jaw width, default 101.6 (4 in); a 6 in vise is 152.4)
                        [--bored-hole FACE_ID[,FACE_ID]..] [--material ID (machinability materials)] [--thread SPEC:DEPTH[:HOLE_DEPTH]]..
                        [--coolant flood|mist|air|none]  the machine's coolant (default flood)
                        [--finish standard|6.3|3.2|1.6|0.8|0.4|0.2|RAum|RAuin] (required finish Ra, default
                        standard = 3.2 um / 125 uin; `machinability finishes` says what each means)
                        [--hardened] (a steel part hardened after machining: MACH-HARDEN)
                        [--own lathe,vise,..] (the machines you have, of mill|lathe|press|vise|saw|waterjet|laser|printer:
                        another way to make the part that they can do comes first)
                        [--prototype] (a first try with little load: a 3D print can come first) [--all] [--sources]
                        [--square-fit] (something square goes into the pockets: the corner relief is offered first)
                        [--seal-face FACE_ID[,FACE_ID]..] (faces that seal: no corner relief there)
                        text and markdown: the score table, then one card per problem; --all lists
                        every place of a problem, --sources prints the sources [n] in full; colour
                        on a terminal only (not when piped or with NO_COLOR); json: everything;
                        report: a short Markdown report to send to a shop (part, settings, score,
                        each finding's faces and fix)
  machinability finishes [--format text|json]
                        the Ra choices of --finish in plain words, with their uin values and sources
  machinability render <part> [--view iso|iso-back|top|bottom|front|back|left|right] [--page] [analyze options]
                        SVG picture with the findings marked; --page writes the whole HTML page
  machinability fix <part.step|part.sc|part.solidcraft> --rule MACH-SHARP-CORNER --out fixed.step [--save fixed.sc]
                        [--radius MM] [--finding N[,N..]].. [--like N] [--format text|json] [analyze options]
                        rounds the flagged inside corners with SolidCraft headless, checks the part again
                        and writes it; findings are numbered from 1 as analyze lists them (default: all of
                        the rule; --like N: all in the group of finding N); the radius defaults to 1.3 x
                        --tool-min-radius; a design input also gets the changed design (default fixed.sc)
                        [--shape round|diagonal|side] [--wall short|long|FACE_ID]
                        diagonal and side relieve the corners instead, so that a square part fits: a
                        round cut through the corner point, on the diagonal or into one wall
  machinability machines [WORDS..] [--format text|json]
                        the machines that --machine takes, with their X, Y, Z travel; WORDS filter them
                        (\"770\" lists the Tormach 770s); --machine takes an id or words that match one machine
                        a machine marked [specs] has its limits from its operator manual: the travel and
                        spindle speed findings cite the manual page
  machinability materials [WORDS..] [--format text|json]
                        the materials that --material takes, by group, each group from the easiest to
                        the hardest to cut; WORDS filter them (\"crs\" finds cold-rolled 1018, \"delrin\" acetal);
                        no match is an error in text, and [] with exit 0 in json (for scripts)
  machinability mcp         MCP server on stdin and stdout (tools analyze_part, render_findings, apply_fix,
                        list_machines, list_materials)"),
    ("cli.view_and_page", "--view does not apply with --page (the page has two views)"),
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
    // Inside corners: sharp, with a small radius, and with a radius that is deep for its tool.
    ("corner.deep.measure", "depth {ratio} x tool diameter"),
    ("corner.deep.what", "inside radius R{r} is {depth} mm deep"),
    ("corner.deep.why", "The tool is {d} mm in diameter and must reach {depth} mm."),
    ("corner.floor.ball", "A ball end mill of this radius is {d} mm in diameter and must reach {depth} mm."),
    ("corner.floor.deep", "rounded floor edge, R{r}, {depth} mm deep"),
    ("corner.floor.room", "The thickest tool that has room here is {d} mm in diameter and must reach {depth} mm."),
    ("corner.floor.thicker", "A thicker bull-nose end mill with the same corner also has room here, and it is stiffer."),
    ("corner.floor.tool", "bull-nose or ball end mill with an R{r} corner: rounded floor edge, faces {faces}"),
    ("corner.floor.what", "rounded floor edge, R{r}"),
    ("corner.floor.why", "The round lies along the floor: a bull-nose or ball end mill with an R{r} corner cuts it."),
    ("corner.sharp.at", "edge between face {a} and face {b} at {at}"),
    ("corner.sharp.deep", "The pocket is {depth} mm deep, more than {ratio} x the smallest tool ({d} mm), so its corners need a larger cutter. Take the round when nothing square has to fit: the corner stays strong and one cutter makes it. Take the corner relief when a square part goes in."),
    ("corner.sharp.fit_body", "A body of this design, or the same body moved, fits here with a square corner: on a rounded corner it would stand on the round, so the corner relief comes first."),
    ("corner.sharp.fit_intent", "Something square goes in here, as the settings or the design's intent say: on a rounded corner it would stand on the round, so the corner relief comes first."),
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
    // A data file of the program that does not read. `{error}` is the reader's own, in English.
    ("data.brep", "B-rep json: {error}"),
    ("data.counterbores", "machinability counterbores.json: {error}"),
    ("data.counterbores_unit", "machinability counterbores.json: {series}: unknown unit {unit}"),
    ("data.file", "{table}: {id}.json: {error}"),
    ("data.finish", "machinability finish.json: {error}"),
    ("data.freeform", "machinability freeform.json: {error}"),
    ("data.holdways", "machinability hold-ways.json: {error}"),
    ("data.machine_file", "machine file {id}: {error}"),
    ("data.machines", "machinability machines.json: {error}"),
    ("data.machines_json", "machines json: {error}"),
    ("data.materials", "machinability materials.json: {error}"),
    ("data.other_ways", "machinability other-ways.json: {error}"),
    ("data.own_file", "{table}: {id} belongs in its own file"),
    ("data.plates", "machinability plate-stock.json: {error}"),
    ("data.rule", "{rule}.json: {error}"),
    ("data.rules", "machinability rules"),
    ("data.rules_json", "machinability rules.json: {error}"),
    ("data.threads", "machinability threads.json: {error}"),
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
    // A thread too short to hold in its material. `{thread}` is a designation (`M6x1`).
    ("engage.allowed.measure", "{length} mm of thread the hole allows"),
    ("engage.allowed.what", "{thread} in {material} needs about {needed} mm of thread; the hole allows {length} mm"),
    ("engage.given.measure", "{length} mm of thread"),
    ("engage.given.what", "{thread} in {material} needs about {needed} mm of thread; {length} mm is given"),
    ("engage.limit.hard", "{needed} mm (1 x D in a hard material)"),
    ("engage.limit.light", "{needed} mm (1.5 x D + 1.6 mm in a light alloy)"),
    ("engage.limit.steel", "{needed} mm (1.5 x D in steel or iron)"),
    ("engage.why", "This holds if the screw carries load; a cover or set screw can be shorter."),
    // The faces of a finding, inside other texts.
    ("faces.one", "face {faces}"),
    ("faces.other", "faces {faces}"),
    // The required surface finish. `{like}`, `{used}`, `{ra}`, `{process}` and the sources come from
    // finish.json. `{faces}` is a `finish.kind.*` text, and the count (`finish.bores.*` ...) in `.at`.
    // `standard`, `63uin` and `--finish` are typed by the user; `finish.mcp.*` is read by an agent.
    ("finish.bores.one", "{n} bore"),
    ("finish.bores.other", "{n} bores"),
    ("finish.care.at", "whole part (the required finish setting)"),
    ("finish.care.what", "{label} needs more than the standard milled finish"),
    ("finish.flats.one", "{n} flat face"),
    ("finish.flats.other", "{n} flat faces"),
    ("finish.help.grade", "{um} µm ({uin} µin): {like}. Typical use: {used}."),
    ("finish.help.head", "Required finish (--finish), Ra. {ra} ({source})"),
    ("finish.help.source", "Source of the descriptions: {source}"),
    ("finish.help.standard", "{um} µm ({uin} µin), standard (the default): {like}. Typical use: {used}."),
    ("finish.kind.bore", "bores"),
    ("finish.kind.flat", "flat faces"),
    ("finish.kind.shaped", "3D faces (outside rounds, fillets, freeform)"),
    ("finish.label", "Ra {um} µm ({uin} µin)"),
    ("finish.left_out", "Left out: {list}."),
    ("finish.limit", "Ra {um} µm (125 µin) or rougher for the standard milled finish"),
    ("finish.mcp.choice", "{um} µm ({uin} µin): {like}"),
    ("finish.mcp.full", "Required surface finish of the whole part, Ra (a STEP file carries no finish callouts): \"standard\" (the default, Ra 3.2 µm / 125 µin), a number in µm such as 1.6, or a string such as \"63uin\". {ra} Choices: {choices}."),
    ("finish.mcp.short", "Required surface finish Ra: \"standard\" (Ra 3.2 µm) or an Ra in µm"),
    ("finish.none.what", "{label} on {faces}: no listed second process fits this material"),
    ("finish.none.why", "No second process of the table fits {faces} in {material} at this finish: relax the finish on them where the function allows, or ask a finishing shop."),
    ("finish.out_of_reach", "{process} reaches only about Ra {um} µm ({uin} µin) in this material ({source})"),
    ("finish.parse", "finish '{text}': give \"standard\", an Ra in micrometres such as 1.6, or 63uin"),
    ("finish.range", "finish '{text}': give an Ra from {low} to {high} um (0.4 to 2000 uin)"),
    ("finish.required.known", "The required finish is {label} ({like}; typical use: {used})."),
    ("finish.required.other", "The required finish is {label}."),
    ("finish.second.at", "{faces} (the required finish setting)"),
    ("finish.second.what", "{label} on {faces}: needs {processes} after milling"),
    ("finish.second.why", "For {faces} in {material}: {list}."),
    ("finish.shaped.one", "{n} 3D face"),
    ("finish.shaped.other", "{n} 3D faces"),
    ("finish.too_rough", "finish '{text}': Ra {x} um is rougher than any milled face; for microinches write {x}uin"),
    // "Apply fix". `{n}` is the number of a finding in the list, `{rule}` a rule's id, `{feature}` the
    // name of a feature in the design. Fillet and Chamfer with a capital are SolidCraft's features.
    // `fix.action.*` are button texts. `{nothing}` is `fix.nothing_written` or the plugin's own words.
    ("fix.action.chamfer", "Chamfer instead of the round"),
    ("fix.action.grow", "Grow the radius to the tool"),
    ("fix.action.larger", "Larger common drill"),
    ("fix.action.relieve_diagonal", "Relieve the corners"),
    ("fix.action.relieve_side", "Relieve to one side"),
    ("fix.action.shorten", "Shorten the hole"),
    ("fix.action.smaller", "Smaller common drill"),
    ("fix.action.through", "Make it a through hole"),
    ("fix.action.widen", "Widen to a common cutter"),
    ("fix.bad_file", "{path}: the fix changes a STEP file or a SolidCraft design (.step, .stp, .sc, .solidcraft)"),
    ("fix.bad_radius", "the radius must be above 0 and at most 100 mm"),
    ("fix.chamfer.by_feature", "a round is made a chamfer by redefining its Fillet feature; see chamferfix::bevel"),
    ("fix.chamfer.corner", "finding {n}: the round turns a corner (a torus or sphere face); only a straight round edge is made a chamfer here"),
    ("fix.chamfer.done", "{what} (Fillet feature {feature} made a Chamfer)"),
    ("fix.chamfer.no_direction", "finding {n}: the round's direction cannot be found"),
    ("fix.chamfer.no_tool", "finding {n}: no tool direction meets the chamfer at a stock chamfer-tool angle"),
    ("fix.chamfer.not_square", "finding {n}: its faces meet at {deg} deg, not 90; a 45 degree chamfer of the round's width fits a square edge only"),
    ("fix.chamfer.offer", "{what}, in the Fillet feature that made it"),
    ("fix.chamfer.what", "R{r} round made a 45 deg chamfer, {r} mm each way: one pass of a {deg} deg chamfer mill from the {side}"),
    ("fix.corners_left", "after the fix the check still finds sharp corners at finding(s) {list}; {nothing}"),
    ("fix.done", "{n} corner(s) rounded with R{r}: score {before} -> {after} ({verdict}), volume +{grown} mm^3 (fillets {want})"),
    ("fix.hole.closed", "finding {n}: the hole is closed at both ends"),
    ("fix.hole.drill_point", "finding {n}: the hole has a drill-point bottom, not a flat one"),
    ("fix.hole.no_bottom", "finding {n}: the hole goes through; it has no bottom"),
    ("fix.hole.not_round", "finding {n} is not a round hole"),
    ("fix.list.gone", "gone ({n}):"),
    ("fix.list.kept", "still there ({n}):"),
    ("fix.list.new", "new ({n}):"),
    ("fix.no_edge", "finding {n}: its corner edge is not in the part"),
    ("fix.no_faces", "a finding without faces"),
    ("fix.no_finding", "finding {n}: the part has findings 1 to {last}"),
    ("fix.no_fix", "{rule}: no Apply fix for this rule; only {only} has one"),
    ("fix.no_mark", "a finding without a mark"),
    ("fix.no_round", "finding {n}: its round faces are not in the part"),
    ("fix.none", "the part has no {rule} finding to fix"),
    ("fix.nothing_written", "nothing was written"),
    ("fix.other_rule", "finding {n} is {found}, not {rule}"),
    ("fix.radius.by_feature", "a radius is grown by editing its Fillet feature; see holefix::round"),
    ("fix.radius.done", "inside radius R{r} grown to R{tool} (Fillet feature {feature})"),
    ("fix.radius.not_small", "finding {n}: R{r} is not below the tool radius R{tool}"),
    ("fix.radius.offer", "inside radius R{r} grown to R{tool} by the Fillet feature that made it"),
    ("fix.relief.above", "finding {n}: material stands over the relief, so the cutter does not get there"),
    ("fix.relief.angle", "finding {n}: the walls meet at {deg} deg; a corner relief is for two flat walls at about 90 deg"),
    ("fix.relief.bad_shape", "the shape is round, diagonal or side"),
    ("fix.relief.bad_wall", "the wall is short, long or the number of a face, and goes with the shape side only"),
    ("fix.relief.cost", "a square part then fits; the relief can be seen, and it weakens a thin corner under load"),
    ("fix.relief.diagonal", "corner relief R{r} through the corner point, {depth} mm deep"),
    ("fix.relief.done", "{n} corner(s) relieved with R{r}: score {before} -> {after} ({verdict}), volume {grown} mm^3 (reliefs {want})"),
    ("fix.relief.floor", "finding {n}: the corner does not end on a flat floor square to it"),
    ("fix.relief.left", "left as they are ({n}):"),
    ("fix.relief.narrow", "finding {n}: face {face} is {width} mm wide at the corner, reliefs with R{r} take {need} mm of it and {land} mm must stay; R{max} or less fits"),
    ("fix.relief.new", "after the relief the check finds new problems ({list}); {nothing}"),
    ("fix.relief.no_body", "finding {n}: SolidCraft does not name the body of this corner"),
    ("fix.relief.no_face", "seal_faces: the part has no face {face}"),
    ("fix.relief.none", "no corner can be relieved: {why}"),
    ("fix.relief.note", "machinability Apply fix (CamCraftLabs#1285): {n} sharp inside corner(s) relieved"),
    ("fix.relief.opens", "finding {n}: the relief R{r} would open the pocket to the outside, a hole or another pocket"),
    ("fix.relief.opposite", "finding {n}: the relief R{r} would cut into another wall of the pocket"),
    ("fix.relief.seal", "finding {n}: face {face} seals, and a relief would lead past the seal"),
    ("fix.relief.side", "corner relief R{r} in face {wall}, {depth} mm deep; face {whole} stays whole"),
    ("fix.relief.thin", "finding {n}: the relief R{r} would leave {left} mm of wall, below the thin-wall limits ({wall} mm, height at most {ratio} x the thickness)"),
    ("fix.relief.volume", "the volume of the changed part changed by {grown} mm^3, not the {want} mm^3 of the reliefs; {nothing}"),
    ("fix.relief.wall", "finding {n}: face {face} is not a wall of this corner"),
    ("fix.script", "fix script: {error}"),
    ("fix.script_note", "machinability Apply fix (CamCraftLabs#264): {n} sharp inside corner(s) rounded with R{r}"),
    ("fix.shorten.done", "D{d} hole shortened from {from} to {to} mm ({ratio} x D)"),
    ("fix.shorten.not_deep", "finding {n}: the hole is not deeper than {ratio} x D"),
    ("fix.size.done", "D{d} hole made D{to} (a common drill size)"),
    ("fix.size.drill_point", "finding {n}: the hole has a drill-point bottom; change its diameter in the feature that made it"),
    ("fix.size.no_wall", "finding {n}: no point found on the hole's wall"),
    ("fix.size.none_above", "finding {n}: no common drill size above D{d}"),
    ("fix.size.none_below", "finding {n}: no common drill size below D{d}"),
    ("fix.still_found", "after the fix the check still finds {rule} at finding {n}; nothing was changed"),
    ("fix.through.bore", "a through hole does not shorten the bored wall and requires a verified square exit on an outside face"),
    ("fix.through.done", "D{d} hole made a through hole ({floor} mm of floor cut away)"),
    ("fix.through.far", "finding {n}: the floor is {floor} mm from the other side; a through hole is offered within {limit} mm"),
    ("fix.through.nothing_below", "finding {n}: nothing found below the floor"),
    ("fix.unreadable", "the changed part does not read back: {error}"),
    ("fix.volume_changed", "the changed part's volume changed by {grown} mm^3, not the {want} mm^3 of the fix; nothing was changed"),
    ("fix.volume_grew", "the changed part's volume grew by {grown} mm^3, not the {want} mm^3 of the fillets; {nothing}"),
    ("fix.widen.done", "slot {width} mm wide made {to} mm wide for a {cutter} end mill, {depth} mm deep: {ratio} x the cutter"),
    ("fix.widen.inch", "{size} in"),
    ("fix.widen.no_cutter", "finding {n}: no common cutter up to 25 mm (1 in) reaches {depth} mm within {ratio} x its diameter"),
    ("fix.widen.no_face", "finding {n}: face {face} is not in the part"),
    ("fix.widen.no_floor", "finding {n}: its floor is not in the part"),
    ("fix.widen.no_mesh", "finding {n}: face {face} has no mesh"),
    ("fix.widen.no_room", "finding {n}: no room to widen: the wall behind face {face} is {t} mm thick, and widening the slot to {cutter} ({d} mm) leaves {left} mm, below the thin-wall limits ({wall} mm, height at most {ratio} x the thickness)"),
    ("fix.widen.no_walls", "finding {n}: no wall found on both sides of the floor"),
    ("fix.widen.not_wall", "finding {n}: face {face} beside the floor is not an upright wall or a round end ({kind}); widen the slot where it was made"),
    ("fix.widen.nothing_behind", "finding {n}: no material found behind face {face}"),
    ("fix.widen.walls_apart", "finding {n}: the walls across the slot are not beside its floor; widen it where it was made"),
    ("fix.wrong_rule", "finding {n} is {found}; this fix is for {rules} only"),
    // The inside of a hem: a narrow gap between two walls, closed on one side by the fold.
    ("fold.at", "fold face {face} near {at}"),
    ("fold.limit", "{tool} mm or more (the smallest tool), or open on both sides"),
    ("fold.measure", "gap {gap} mm, {depth} mm deep"),
    ("fold.what", "the gap between faces {a} and {b} is {gap} mm wide and {depth} mm deep, closed by the fold (face {fold})"),
    ("fold.why", "The smallest tool in the set is {tool} mm in diameter; a tool narrow enough for this {gap} mm gap would have to reach {reach} mm, more than {ratio} times its width."),
    // 3D finishing with a ball end mill in many passes. In `.feed.small` and `.time`, `{material}` and
    // the sources come from freeform.json. `Rz` and `Ra` are measures of the surface finish.
    ("freeform.feed.none", "The feed table has no ball end mill feed for {material}, so no time is given."),
    ("freeform.feed.small", "The catalogue lists no {material} feed for a ball as small as {d} mm, so no time is given."),
    ("freeform.limit", "flat floors, walls along a tool direction, and rounds or fillets that a stock tool cuts in one pass"),
    ("freeform.measure", "{area} mm² of sloped or freeform faces, about {passes} passes"),
    ("freeform.odd_angle", "Finished in 3D instead of tilted: about {passes} passes over {area} mm² with an R{ball} ball for a {scallop} µm scallop, about {path} mm of cut (MACH-FREEFORM-FINISH's estimate)."),
    ("freeform.scallop", "The scallop is the Rz of the required finish, about {ratio} times its Ra of {ra} µm ({source})."),
    ("freeform.time", "At the catalogue's starting feed for a {d} mm ball in {material} ({rpm} rpm, {feed} mm/min; {source}) that is about {minutes} min of cutting, without the moves between passes; a slower spindle takes longer in the same proportion."),
    ("freeform.what", "about {passes} passes over {area} mm² of 3D faces, {ratio} times a facing pass"),
    ("freeform.why", "Here {area} mm² of faces over {height} mm of height need about {passes} passes with an R{ball} ball (the smallest tool radius) for a {scallop} µm scallop, {step} mm apart along the face: about {path} mm of cut, {ratio} times one facing pass over the whole part with the same tool ({plan} mm² at one tool diameter a pass)."),
];
