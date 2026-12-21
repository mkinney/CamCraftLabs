//! The English texts of the mold findings whose id starts with a letter from a to g (catalog/en.rs).
//! Provenance: our own wording; the sources that a text names are in data/mold/.

use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    // Bosses. `{boss}` is `boss.solid` or `boss.cored`.
    ("boss.cored", "D{d} boss with a D{hole} hole"),
    ("boss.joint.cost", "A thin rib and a strip of mold steel between boss and wall."),
    ("boss.joint.fix", "Stand the boss free of the wall and join the two with a rib about {t} mm thick ({ratio} x the wall, the MOLD-RIB thickness limit)."),
    ("boss.joint.limit", "at most {max} mm (nominal wall {nominal} mm / {ratio})"),
    ("boss.joint.measure", "joint section {section} mm"),
    ("boss.joint.what", "{boss} merges into faces {faces} as a section {section} mm across"),
    ("boss.joint.why", "The boss is joined to the wall or rib as one thick lump. The joint is our own measure: the thickest section within {reach} mm of the boss axis. The nominal wall of the part is {nominal} mm."),
    ("boss.solid", "solid D{d} boss"),
    ("boss.wall.limit", "at most {max} mm ({ratio} x the nominal wall {nominal} mm)"),
    ("boss.wall.measure", "boss wall {t} mm"),
    ("boss.wall.what", "{boss}, {height} mm high, has a {t} mm wall"),
    // The gap beside a boss. `{boss}` and `{other}` are `boss_gap.boss`.
    ("boss_gap.boss", "D{d} boss"),
    ("boss_gap.bosses.cost", "One larger boss needs a thin core and ribs to stay thin."),
    ("boss_gap.bosses.fix", "Join the two bosses into one cored boss, or move them apart to a gap of {min} mm or more."),
    ("boss_gap.bosses.limit", "at least {min} mm ({ratio} x the nominal wall {nominal} mm)"),
    ("boss_gap.bosses.measure", "boss to boss gap {gap} mm"),
    ("boss_gap.bosses.what", "{boss} and {other} stand {gap} mm apart"),
    ("boss_gap.bosses.why", "The gap is clear, from outside to outside. The blade of steel between the bosses is hard to cool and the plastic round it sinks. The nominal wall of the part is {nominal} mm."),
    ("boss_gap.wall.cost", "A rib adds a thin strip of steel and a little plastic."),
    ("boss_gap.wall.fix", "Join the boss to the wall with a rib about {t} mm thick ({ratio} x the wall), or move it out to a gap of {min} mm or more."),
    ("boss_gap.wall.limit", "at least {min} mm, or joined to the wall by a rib"),
    ("boss_gap.wall.measure", "boss to wall gap {gap} mm"),
    ("boss_gap.wall.what", "{boss} stands {gap} mm from the wall F{face}, without touching it"),
    ("boss_gap.wall.why", "The gap is clear, from the outside of the boss to the inside face of the wall (as both sources measure it). The steel between boss and wall is hard to cool. The nominal wall of the part is {nominal} mm."),
    // Why a part cannot be checked at all.
    ("cast_check.draft", "Draft offered by mold check for {file} (casting by {process}, pull {pull}, parting plane at {parting} mm). Run these steps on the part's design, or add them to the part's command script."),
    ("cast_check.material_choices", "material '{id}': process {process} takes {choices}"),
    ("cast_check.mesh", "{file}: the part has no surface mesh"),
    ("cast_check.no_material", "no material {id}"),
    ("cast_check.not_casting", "process '{process}' is not a casting process"),
    ("cast_check.not_metal", "material '{id}' is not a metal of materials.json"),
    ("cast_check.process_choices", "process '{process}': use injection or one of {choices}"),
    ("cast_check.pull", "the pull direction must not be zero"),
    ("cast_check.riser", "the thick section at faces {faces} ({section} mm across) freezes last and needs a feeder; mold make stands an open riser on it"),
    ("cast_check.spacing", "the sample spacing must be above 0"),
    ("cast_check.unfed", "the thick section at faces {faces} has no face that looks up the pull free of the part, so no open riser can stand on it"),
    ("cast_check.unfed_fix", "Feed it with a side or blind feeder placed by hand, or core the section out."),
    // Casting notes; preheat and melting entries are suffixes of the dry-mold note.
    ("cast_note.coat", "coat the mold before the pour: {numbers}"),
    ("cast_note.dry", "dry the mold, coating and tools and preheat them before the pour; pour temperature of {material}: {pour}"),
    ("cast_note.large", "the part's largest size, {largest} mm, is past the 24 in of the stock table; ask the foundry"),
    ("cast_note.machining", "a face to be machined after casting needs {inches} in ({mm} mm) of stock; the part's largest size is {largest} mm"),
    ("cast_note.melting", "; it melts over {value} ({source})"),
    ("cast_note.no_shrink", "not known: no shrinkage for {material} in materials.json, so the cavity is not scaled"),
    ("cast_note.no_source", "not known (no source in data/mold/materials.json)"),
    ("cast_note.place", "whole part, centre {at}"),
    ("cast_note.preheat", "; mold preheat: {preheat}"),
    ("cast_note.shrink", "the cavity is the part scaled by {percent} % for {material} ({source})"),
    ("cast_note.unknown", "not known ({question})"),
    ("cast_note.value", "{value} ({source})"),
    // Why a part cannot be checked for injection molding.
    ("check.no_mesh", "{file}: the part has no surface mesh"),
    ("check.no_pull", "the pull direction must not be zero"),
    ("check.no_spacing", "the sample spacing must be above 0"),
    // The command line of `mold check` and `mold render`. Commands, options, ids, file formats and the
    // words in capitals for a value (`MM`, `FILE`) are typed as they stand here, in every language.
    ("cli.argument", "unknown argument {argument}"),
    ("cli.check.usage", "usage:
  mold check <part.step|part.solidcraft|part.sc|part.json> [--pull +z|-x|..|X,Y,Z] [--parting MM]
             [--material pp|hdpe|ldpe|ps|abs|pom|pa66|pa66-gf|pa6|pa6-gf|pc|tpu]
             [--texture DEPTH_MM[:F1,F2,..]]
             [--side-action +y|-x|..|X,Y,Z ..] [--thread F1[,F2..]:PITCH ..] [--shutoff F1,F2,..]
             [--format text|json|markdown|report]
             [--draft-script FILE]
             [--gate X,Y,Z ...] [--cosmetic F1,F2,..] [--load F1,F2,..] [--snap F1,F2,.. ..]
             [--flow-leader F1,F2,..]
      Checks the part for injection molding along the pull (default +z) with a flat parting
      plane (default: at the lowest point of the part). --draft-script writes the offered draft
      as a SolidCraft command script of solid.draft steps. --side-action (repeatable, or
      +y;-x) names the way a slide leaves the part, across the pull: an undercut that it frees
      is the costed MOLD-SIDE-ACTION, sized as an angle-pin slide, not MOLD-UNDERCUT.
      --shutoff names the shut-off faces of a stepped parting line (where core and cavity
      steel meet across the step): each is checked for its angle to the pull
      (MOLD-DRAFT-SHUTOFF: under 3 deg costly, under 5 deg a note), not for draft.
      --snap (repeatable, or F3,F4;F9,F10) picks a straight snap-fit arm by its faces: MOLD-SNAP
      gives its length, thickness, hook overlap and bending strain against the plastic's limit.
      --thread (repeatable) marks a molded thread by the face of its cylinder and its pitch
      in mm (MOLD-THREAD).
      --flow-leader names the faces of an intended flow leader (a thicker channel from the
      gate), which is left out of the wall variation of MOLD-WALL-VAR.
      --format report prints a short Markdown report to send to a shop (part, settings,
      rating, each finding's faces and fix).
      After the findings come the hints, advice only: a suggested gate (thickest section, off
      the show faces), the weld lines where the fronts of a fill estimate meet (round holes,
      boss cores, between gates) and the last place to fill. --gate (once per gate) fills from
      your gates instead; --cosmetic names show faces, --load hinge, snap or loaded faces.
             [--glass-filled] [--threaded F1,F2,..]
      MOLD-HOLE-EDGE judges the web beside each hole: 1 x the hole diameter, 3 x for a hole
      whose wall --threaded names. It is costly with --glass-filled, a note otherwise.
             [--process gravity-permanent|zamak-gravity|gravity-sand|gravity-plaster --material METAL]
      With --process the part is checked for gravity casting in that metal (the CAST-* rules).
             [--process rotational [--material hdpe|ldpe]]
      Rotational molding of a hollow part (the ROTO-* rules, on the outside skin); mold make
      refuses it.
             [--process rubber [--hardness SHORE_A]]
      Molded rubber (the RUBBER-* rules: knife edge, hole, corner, parting-line edge, undercut
      as a cost with no limit, hardness note); mold make refuses it.
  mold mcp     MCP server on stdin and stdout (tool check_part)
  mold make     see below
  mold render   see below
"),
    ("cli.error", "mold: {error}"),
    ("cli.format.unknown", "unknown format {format}"),
    ("cli.hardness", "--hardness: Shore A as a number"),
    ("cli.hints", "{n} hint(s), advice only, from a fill estimate (not a flow simulation):"),
    ("cli.hints.heading", "Hints (advice only, from a fill estimate)"),
    ("cli.machine_and_process", "--machine draws the injection mold; it does not apply with --process"),
    ("cli.machine_no_page", "--machine and --shrink apply with --page (the mold is drawn on the page)"),
    // The command line of `mold make`. `{option}` is an option such as `--shrink`; the first line of a
    // result is `cli.make.summary`, with one of the `cli.make.mold` texts as `{mold}`. `{epoxy}`,
    // `{silicone}`, `{material}`, `{machine}` and `{process}` are ids that the user types.
    ("cli.make.cavities", "--cavities: 1, 2 or 4"),
    ("cli.make.cavities.error", "--cavities: {error}"),
    ("cli.make.cosmetic", "--cosmetic '{text}': faces are numbers, as F3,F7 or 3,7"),
    ("cli.make.crucible", "--crucible and --crucible-cm3 are for a gravity mold (--process)"),
    ("cli.make.gate", "--gate is for an injection mold (injection or epoxy-tooling)"),
    ("cli.make.gate_at", "--gate-at and --cosmetic are for an injection or epoxy mold"),
    // `{kind}` is the name of the layout in the code (`in-line` or `H`).
    ("cli.make.layout", "cavities: {n} ({kind}), sprue at ({x}, {y}), runner {runner} mm, flow to each gate {flow} mm"),
    ("cli.make.machine.gravity", "--machine is for an injection mold, not a gravity mold"),
    ("cli.make.machine.silicone", "--machine is for an injection mold, not a silicone mold"),
    ("cli.make.mold", "mold for the {machine} in {material}"),
    ("cli.make.mold.epoxy", "mold for the {machine} in {material}, cast in {epoxy}"),
    ("cli.make.mold.gravity", "mold for {process} casting in {material}"),
    ("cli.make.mold_material", "--mold-material is for an epoxy or silicone mold, not a gravity mold"),
    ("cli.make.no_body", "--part-body NAME is needed for a part that is not a STEP file"),
    ("cli.make.no_draft", "--add-draft: the part check offers no draft"),
    ("cli.make.no_machine", "--machine is needed: machines.json has no default machine (the owner's choice)"),
    ("cli.make.no_out", "--out MOLD.json is needed"),
    ("cli.make.no_solid", "{file}: no named solid; give --part-body"),
    ("cli.make.note", "note: {note}"),
    ("cli.make.number", "{option}: a number"),
    ("cli.make.part_body", "--part-body: a name"),
    // `{gravity}` and `{zamak}` are the two gravity processes, `{silicone}` a list of ids.
    ("cli.make.process", "--process {process}: use injection, epoxy-tooling, {silicone}, {gravity} or {zamak}"),
    ("cli.make.runner", "--runner and --runner-half are for an injection mold"),
    ("cli.make.script", "script: {out}; run: solidcraft-cli run {out} --in <part.step> --out halves.step"),
    ("cli.make.summary", "{file}: {mold}, shrinkage {percent} %, block {x} x {y} x {z} mm, parting plane at Z {height}, {cuts} cuts, {n} finding(s)"),
    ("cli.make.summary.silicone", "{file}: {process} mold for {material} in {silicone}, shrinkage {percent} %, silicone block {x} x {y} x {z} mm, parting plane at Z {height}, {keys} keys, {cuts} cuts, {n} finding(s)"),
    ("cli.make.three_plates", "three plates: sprue plate {sprue}, floating plate {floating}, moving half {moving} mm; open the parting plane {parting_stroke} mm, then the runner plane (Z {height}) {runner_stroke} mm"),
    ("cli.make.usage", "  mold make <part.step|part.solidcraft|part.sc|part.json> --machine morgan-g100t|tormach|pim-150a
             --out MOLD.json [--part-out PART.json] [--material pp|hdpe|ldpe|ps|abs]
             [--parting MM] [--pull +z] [--shrink PCT] [--add-draft] [--part-body NAME]
             [--process injection|epoxy-tooling] [--mold-material EPOXY] [--format text|json]
             [--gate edge|fan|tab|tunnel|pin] [--gate-at -x|+x|-y|+y|X,Y] [--cosmetic F1,F2]
             [--cavities 1|2|4] [--runner full-round|trapezoid|half-round]
             [--runner-half fixed|moving]
      Writes a two-plate injection mold with a flat parting plane as a SolidCraft command
      script: run it with solidcraft-cli run MOLD.json --in <part.step> --out halves.step.
      The gate goes where the part says: into the thickest wall at the parting line, at an
      end of the long axis, with the shortest flow path, never on a face named by --cosmetic;
      --gate-at puts it on a side or at a point of the outline. The plan says where and why.
      --runner trapezoid|half-round cuts the runner in one half only (--runner-half: fixed is
      the sprue side, moving the ejector side), sized for the flow of the full-round runner.
      --cavities 2 lays two cavities in line, 4 as an H, on a runner with the same length to
      each gate and the sprue in the middle (default 1); a layout whose shot, clamp or block
      does not fit the machine is refused.
      --part-out writes the part as the cavity takes it (draft and shrinkage only).
      --part-body is the part's body name in SolidCraft (default: the solid's name in a STEP).
      --process epoxy-tooling casts the mold in an epoxy (sika-ec415 by default, or
      --mold-material sika-ec433|sika-ec439|epoxacast655): the cavity takes the plastic's and
      the epoxy's cure shrinkage, and the epoxy's limits are findings (EPOXY-LIMITS).
      --gate picks the gate (CamCraftLabs#577): edge (the default), fan, tab or tunnel (submarine),
      each sized by its rule (MOLD-GATE, MOLD-GATE-FAN, -TAB, -TUNNEL), or pin (pinpoint):
      a three-plate mold (CamCraftLabs#608) with the runner between a sprue plate and a
      floating plate and a pin gate under each cavity (MOLD-GATE-PIN); --gate-at X,Y places
      it. The plan says how far each plane must open.
  mold make <part> --process resin-silicone|pewter-silicone --out MOLD.json
             [--material smooth-cast-300|pewter-low-melt|METAL] [--mold-material SILICONE]
             [--part-out PART.json] [--parting MM] [--shrink PCT] [--part-body NAME] [--format ...]
      Writes a silicone mold: a block with a 1/2 in wall (RESIN-BOX), split at the parting
      plane, keys, a pour spout down to a gate on the parting plane, and vents at the high points.
      A metal goes into silicone only below the silicone's rating: Zamak is refused.
  mold make <part> --process gravity-permanent|zamak-gravity --material METAL --out MOLD.json
             [--crucible no-20 | --crucible-cm3 N] [the injection options but --machine]
      Writes a permanent mold for gravity pouring: basin, tapered sprue, well, runner, ingates,
      runner extensions, risers and vents sized by the CAST-* rules and the metal's shrinkage,
      and checks the melt against the crucible (CAST-MELT)."),
    ("cli.needs_value", "{option} needs a value"),
    ("cli.no_draft", "no draft finding, so there is no draft script to write"),
    ("cli.parting", "--parting: a number of mm"),
    // Follows the usage of `mold check` and `mold make`.
    ("cli.render.usage", "  mold render <part> [--view iso|iso-back|top|bottom|front|back|left|right] [check options]
  mold render <part> --page [--machine morgan-g100t|tormach|pim-150a] [--shrink PCT] [check options]
      SVG picture of the part with the findings marked. --page writes one HTML page instead:
      the findings marked on the part, the pieces of the mold that mold make plans for the
      machine (with --machine), and the findings. The page has no script and makes no
      outside request. Check options: --pull, --parting, --material, --texture, --side-action, --snap,
      --thread, --flow-leader, --shutoff;
      --process with a gravity casting process and its metal as --material (no --machine)."),
    ("cli.shrink", "--shrink: a number"),
    ("cli.side_action", "--side-action: give a direction, such as +y"),
    ("cli.snap", "--snap: give the faces of the arm, such as F3,F4,F5"),
    // `{wall}` is `report.mm` or `report.wall.none`.
    ("cli.summary", "{file}: pull {pull}, parting plane at {height} mm, material {material}, nominal wall {wall}, {n} finding(s)"),
    ("cli.thread", "--thread: give the faces and the pitch, such as F3:1.5"),
    ("cli.view_and_page", "--view does not apply with --page (the page has its own views)"),
    // Long cores. `{size}` is `core_pin.under` or `core_pin.from`; a ratio is depth / diameter.
    ("core_pin.blind.limit", "at most {max} x for a blind hole of diameter {size}"),
    ("core_pin.blind.what", "blind hole D{d} x {depth} mm deep at faces {faces}: {ratio} x its diameter"),
    ("core_pin.blind.why", "A blind core of diameter {size} may be at most {max} x its diameter deep."),
    ("core_pin.from", "{d} mm or more"),
    ("core_pin.measure", "depth {ratio} x diameter"),
    ("core_pin.through.limit", "at most {max} x for a through hole of diameter {size}"),
    ("core_pin.through.note", "A through core under {d} mm is held at both ends; past {max} x its diameter (our own note level, twice the small blind limit) it may bend, past {through} x it costs."),
    ("core_pin.through.what", "through hole D{d} x {depth} mm deep at faces {faces}: {ratio} x its diameter"),
    ("core_pin.through.why", "A through core is held at both ends; up to {max} x its diameter."),
    ("core_pin.under", "under {d} mm"),
    // Inside corners, and the outside corner behind a rounded one (its section is the plastic
    // across the corner).
    ("corner.limit", "inside radius at least {min} mm"),
    ("corner.outside.limit", "section at most {max} mm ({ratio} x wall); outside radius R{outside} (inside R{inside} + wall)"),
    ("corner.outside.measure", "section across the corner {section} mm ({times} x wall {t} mm), outside radius {outside} mm"),
    ("corner.outside.place", "outside corners at faces {faces} near {at}"),
    ("corner.outside.what", "{n} thick outside corner(s) behind inside radius R{inside} at faces {faces}: {section} mm across the corner, {times} x the wall"),
    ("corner.outside.why", "The outside radius should be the inside radius plus the wall, so the wall stays {t} mm through the corner. The {ratio} x the wall that makes this a finding is our own choice: no cited page gives a limit."),
    ("corner.round.measure", "inside radius {r} mm"),
    ("corner.round.what", "inside radius R{r} at faces {faces}"),
    ("corner.sharp.measure", "inside radius 0 mm"),
    ("corner.sharp.place", "edges between faces {faces} near {at}"),
    ("corner.sharp.what", "{n} sharp inside edge(s) between faces {faces}"),
    // Draft. A core face is inside the part, a cavity face outside. `{pull}` is `+Z`, `-X` ...;
    // `{step}` is a SolidCraft command.
    ("draft.cavity.texture.why", "These are outside (cavity) faces with a texture {depth} mm deep: {base} deg plus {deg} deg for each {step} mm of texture."),
    ("draft.cavity.what", "outside (cavity) faces {faces} have {deg} deg of draft along {pull}"),
    ("draft.cavity.why", "These are outside (cavity) faces; the limit is {base} deg."),
    ("draft.core.texture.why", "These are inside (core) faces with a texture {depth} mm deep: {base} deg plus {deg} deg for each {step} mm of texture."),
    ("draft.core.what", "inside (core) faces {faces} have {deg} deg of draft along {pull}"),
    ("draft.core.why", "These are inside (core) faces; the limit is {base} deg."),
    ("draft.cost", "The faces lean by the draft angle; a face that must stay square to mate with another part needs a design change instead."),
    ("draft.fix", "Add draft to {deg} deg about the parting plane"),
    ("draft.limit", "at least {deg} deg"),
    ("draft.material", "{material} needs at least {deg} deg on every face along the pull ({source})."),
    ("draft.measure", "{deg} deg"),
    // Follows `draft.fix`, for a script or an agent: a person's report leaves it out.
    ("draft.step", "; SolidCraft step: {step}"),
    // Epoxy tooling: the injection mold of Make mold, cast in epoxy on a master of the part. `{epoxy}`
    // and `{material}` are names of materials, `{key}` the name of a value in materials.json, `{id}`
    // and `{process}` ids. `{step}` in `epoxy.cure` is a value of the data sheet (`demold 24 h`).
    // `{plastic}` is `epoxy.scale.plastic` or `epoxy.scale.plastic.none`. The `.what` texts here start
    // with a capital: they are sentences of a report. `epoxy.life.makers` follows `epoxy.life.what`.
    ("epoxy.cure", "EPOXY-LIMITS: {epoxy} {step} ({source})"),
    ("epoxy.frame.what", "Frame the {x} x {y} x {z} mm epoxy block in a metal frame. No source here gives the frame's wall, so the tool does not size it: the machine fit (MOLD-SIZE) checked the epoxy block alone, and the frame adds to it"),
    ("epoxy.life.makers", "The machine makers give epoxy cavities {n} parts or less"),
    ("epoxy.life.what", "No data sheet gives an injection pressure limit or a life in shots for cast epoxy (OPEN-EPOXY-LIFE, open for the owner)."),
    ("epoxy.melt.limit", "service temperature {service} C"),
    ("epoxy.melt.measure", "melt {low}-{high} C"),
    ("epoxy.melt.what", "The melt of {material} ({low}-{high} C) is above the {service} C that {epoxy} is rated to, at the cavity face. No data sheet gives how far above its service temperature cast epoxy holds, or for how many shots (OPEN-EPOXY-LIFE): melt at the low end, and try the tool"),
    ("epoxy.mold.limit", "below {service} C (service temperature)"),
    ("epoxy.mold.measure", "mold temperature {low}-{high} C"),
    ("epoxy.mold.softens.what", "{epoxy} is rated to {service} C, at or below even the coolest mold temperature of {material} ({low}-{high} C): the cavity softens. Choose an epoxy rated above {high} C"),
    ("epoxy.mold.what", "{epoxy} is rated to {service} C, inside the mold temperature range of {material} ({low}-{high} C): run the mold below {service} C, or choose an epoxy rated above {high} C"),
    ("epoxy.no_cure_shrink", "mold make: materials.json gives {id} no cure shrinkage in in/in"),
    ("epoxy.no_epoxy", "mold make: materials.json has no epoxy {id}"),
    ("epoxy.no_row", "mold make: no row {id}"),
    ("epoxy.no_rule", "mold make: EPOXY-LIMITS does not apply to the process"),
    ("epoxy.no_service", "mold make: materials.json gives {id} no service temperature from a source"),
    ("epoxy.no_shrink", "mold make: materials.json gives {material} no shrinkage"),
    ("epoxy.no_shrink_percent", "mold make: materials.json gives {material} no shrinkage in %"),
    ("epoxy.no_value", "mold make: materials.json gives {material} no {key} from a source"),
    ("epoxy.none", "mold make: processes.json gives epoxy-tooling no epoxy"),
    ("epoxy.not_celsius", "mold make: {key} is not in C"),
    ("epoxy.not_epoxy", "mold make: --mold-material is for epoxy-tooling and the silicone processes"),
    ("epoxy.rated", "EPOXY-LIMITS: {epoxy} is also rated {max} C ({source})"),
    ("epoxy.rated.when", "EPOXY-LIMITS: {epoxy} is also rated {max} C, {when} ({source})"),
    ("epoxy.scale.given.what", "The cavity is scaled by the {total} % given; the sources give {plastic} plus the cure shrinkage of {epoxy}, {cure} %"),
    ("epoxy.scale.measure", "{percent} %"),
    ("epoxy.scale.plastic", "{material} {percent} %"),
    ("epoxy.scale.plastic.none", "no shrinkage in % for {material}"),
    ("epoxy.scale.what", "The cavity is scaled by {total} %: {material} {percent} % (the middle of its range) plus the cure shrinkage of {epoxy}, {cure} %. The master that the epoxy is cast on is the part scaled by this (--part-out)"),
    ("epoxy.service_unit", "mold make: the service temperature of {id} is not in C or F"),
    ("epoxy.two_plate", "mold make: process '{process}' is not a two-plate mold (injection or epoxy-tooling)"),
    // The families of a plastic, as they stand in `wall_var.why`.
    ("family.amorphous", "an amorphous resin, which shrinks little"),
    ("family.filled", "a filled resin, which shrinks little"),
    ("family.semicrystalline", "an unfilled semicrystalline resin, which shrinks much"),
    // Gravity feed sizing (cast_feed.rs). Weight, rate and thinnest have three decimals;
    // height has two. The density, sprue diameters and diagnostic numbers use Display.
    ("feed_cast.choke", "Chastain's choke for {weight} lb poured at {rate} lb/s (thinnest section {thinnest} in) through {height} in of sprue, liquid density {density} lb/in3 ({source})"),
    ("feed_cast.invalid_choke", "mold make: the choke needs a weight, pour rate, density and sprue height above 0 (got {weight}, {rate}, {density}, {height})"),
    ("feed_cast.no_density", "mold make: no density for {material} in materials.json"),
    ("feed_cast.unknown_rate", "not known: no source gives a pour rate for {material}, so the choke is the {d} in sprue at the low end of Chastain's {d}-{max} in for small-foundry castings"),
    // The machine fit of an injection mold: shot, clamp, flow and size (fit.rs, fit_checks.rs). `{n}`
    // is the number of cavities; `{pull}` the direction in which the mold opens. `{note}` of
    // `fit.shot.mass` is empty or a comma and the machine table's own words. `fit.cite.*` name a source.
    ("fit.cavities", "mold fit: at least one cavity"),
    ("fit.cite.none", "no source"),
    ("fit.cite.page", "{cite}, p. {page}"),
    ("fit.cite.pages", "{cite}, pp. {page}"),
    ("fit.cite.web", "{cite}, {page}"),
    ("fit.clamp.area", "The projected area of {area} in2 is above the {machine}'s {max} in2"),
    ("fit.clamp.force", "{material} on {area} in2 needs up to {need} t of clamp; the {machine} gives {max} t"),
    ("fit.clamp.needed", "{lo}-{hi} t needed"),
    ("fit.clamp.no_tonnage", "mold fit: {material} has no clamp in t/in2"),
    ("fit.clamp.not_given", "not given"),
    ("fit.clamp.tonnage_number", "mold fit: the clamp tonnage has no number"),
    ("fit.clamp.unknown", "No source gives the clamp force of the {machine} ({how}); {material} on {area} in2 needs {lo}-{hi} t, so check that the clamp holds it"),
    ("fit.feed", "mold fit: the feed volume and area are numbers of zero or more"),
    ("fit.flow.above", "{path}, above the {lim}:1 that {material} reaches at production pressure (ratio at 1 mm wall)"),
    ("fit.flow.no_gate", "MOLD-FLOW: not run, no gate and wall given"),
    ("fit.flow.no_ratio", "MOLD-FLOW: {material} has no flow ratio from a source"),
    ("fit.flow.path", "The flow path is at least {len} mm (straight from the gate) on a {wall} mm wall, {ratio}:1"),
    ("fit.flow.ratio_text", "MOLD-FLOW: the flow ratio of {material} is a text with no number, so the path is not compared"),
    ("fit.flow.wall", "mold fit: the wall is a number above zero"),
    ("fit.flow.within", "{path}, within the production limit of {lim}:1; no source gives the ratio for the {machine} ({open}), so a fill test decides"),
    ("fit.in2", "{area} in2"),
    ("fit.no_injection", "mold fit: machines.json holds injection machines; process {process} has none (gravity uses CAST-MELT)"),
    ("fit.no_machine", "mold fit: no machine {id} in machines.json"),
    ("fit.no_material", "mold fit: no material {id} in materials.json"),
    ("fit.no_process", "mold fit: no process {id} in processes.json"),
    ("fit.no_volume", "mold fit: the mesh encloses no volume"),
    ("fit.not_machine", "mold fit: {id} is not a machine"),
    ("fit.process_material", "mold fit: process {process} does not take {material}"),
    ("fit.shot.above", "The shot of {shot} cm3 is {share} % of the {machine}'s {capacity} cm3, above the {lo}-{hi} % range"),
    ("fit.shot.below", "The shot of {shot} cm3 is {share} % of the {machine}'s {capacity} cm3, below the {lo}-{hi} % range"),
    ("fit.shot.fraction_number", "mold fit: the shot fraction has no number"),
    ("fit.shot.mass", "The {machine} gives its shot as a mass ({size}{note}); materials.json has no density for {material}, so the shot of {shot} cm3 is not compared with it"),
    ("fit.shot.measure", "{share} % of the shot capacity"),
    ("fit.shot.no_fraction", "mold fit: no shot fraction from a source in processes.json"),
    ("fit.shot.no_size", "MOLD-SHOT: the {machine} has no shot size from a source"),
    ("fit.size.box", "{a} x {b} x {c} mm"),
    ("fit.size.box_fits", "MOLD-SIZE: the source does not say which of the {machine}'s sizes lies along the pull; the block fits in at least one orientation"),
    ("fit.size.no_block", "MOLD-SIZE: no block given, so the part's own extents are checked (the steel of MOLD-BLOCK is not added)"),
    ("fit.size.no_box", "The block of {block} does not fit the {machine}'s {room} in any orientation"),
    ("fit.size.no_stack", "MOLD-SIZE: no source gives the {machine}'s height along the pull; only the plan is checked"),
    ("fit.size.plan", "The block's plan of {a} x {b} mm does not fit the {machine}'s {room_a} x {room_b} mm"),
    ("fit.size.plan.limit", "{a} x {b} mm plan"),
    ("fit.size.stack", "The block is {height} mm along the pull; the {machine} takes {max} mm"),
    ("fit.size.stack.limit", "{max} mm stack"),
    ("fit.size.unknown", "No source gives the {machine}'s mold size as numbers; check the block of {block} by hand"),
    ("fit.where.many", "{material} on the {machine}, {n} cavities, pull {pull}"),
    ("fit.where.one", "{material} on the {machine}, {n} cavity, pull {pull}"),
    // The floor of a blind hole. `{limit}` is one of the three `.limit` texts.
    ("floor.cost", "A through hole changes function; coring the other side changes its surface."),
    ("floor.diameter.limit", "at least {min} mm ({ratio} x diameter)"),
    ("floor.fix", "Make the hole shallower, use a through hole, or core the opposite face to leave a uniform floor."),
    ("floor.measure", "floor {t} mm ({percent}% of diameter)"),
    ("floor.nominal.limit", "nominal wall {nominal} mm; diameter minimum {min} mm"),
    ("floor.wall.limit", "at least {min} mm for {material}"),
    ("floor.what", "D{d} blind hole has a {t} mm floor; {limit}"),
    ("floor.why", "Thickness is sampled along the pull through the floor. The nominal-wall note is our screening choice. A thin floor may mark the opposite surface; keep a uniform wall and round the inside floor corner (MOLD-CORNER)."),
    // Where Make mold puts the edge gate. `{side}` is -X, +X, -Y or +Y; `--gate-at`, `--cosmetic` and
    // the values after them are typed by the user and stay as they are, as do `mold make` and
    // `rules.json`. `gate.reason.*` are joined with "; " into the one line that says why the gate is
    // there, after `gate.reason.place` and a colon, so they start with a small letter.
    ("gate.all_cosmetic", "mold make: every gate candidate is on a face marked cosmetic; unmark one or give --gate-at"),
    ("gate.bad_at", "--gate-at '{text}': use -x, +x, -y, +y or X,Y in mm"),
    ("gate.measure", "wall {t} mm; flow {ratio}:1"),
    ("gate.no_cosmetic_face", "--cosmetic F{face}: the part has no face {face}"),
    ("gate.no_rule", "mold make: rules.json has no MOLD-GATE"),
    ("gate.no_side", "mold make: the part has no side at the parting plane"),
    ("gate.no_thickness", "mold make: the part's wall is not above zero, so no gate can be placed"),
    ("gate.no_triangles", "mold make: the part has no triangles, so no gate can be placed"),
    ("gate.no_wall", "mold make: no side of the part at the parting plane has a wall to gate into"),
    ("gate.no_wall_behind", "--gate-at {at}: there is no wall of the part behind that point"),
    ("gate.no_wall_on_side", "--gate-at {side}: the part has no wall to gate into on that side"),
    ("gate.none", "mold make: no gate candidate"),
    ("gate.off_edge", "--gate-at {at}: the point is {d} mm off the outermost edge of a side at the parting plane; give a point on that edge, or a side (-x, +x, -y, +y)"),
    ("gate.place", "{side} side, {at} mm"),
    ("gate.reason.by_user", "placed where the user asked (--gate-at); wall {t} mm there, the thickest candidate has {max} mm"),
    ("gate.reason.cosmetic", "its face is marked cosmetic, so the gate mark stays on it"),
    ("gate.reason.flow", "longest flow path {flow} mm, {ratio}:1 on the {t} mm wall"),
    // `{flow}` is `gate.reason.flow`.
    ("gate.reason.flow.no_limit", "{flow}; no source gives the material's flow ratio"),
    ("gate.reason.flow.over", "{flow}, above the material's {max}:1 (see MOLD-FLOW)"),
    ("gate.reason.flow.within", "{flow}, within the material's {max}:1"),
    ("gate.reason.left_out", "{n} candidate(s) on faces marked cosmetic left out"),
    ("gate.reason.long_axis", "at an end of the part's long axis, so the melt fills one way along it"),
    ("gate.reason.place", "edge gate at the {side} side (F{face}), at {at} on the parting line"),
    ("gate.reason.place.no_face", "edge gate at the {side} side, at {at} on the parting line"),
    ("gate.reason.same_wall", "every candidate has about the same wall at the parting line, {t} mm"),
    ("gate.reason.splits", "the flow splits round {n} hole(s): weld-line risk behind each"),
    ("gate.reason.thicker_too_far", "wall {t} mm: the thicker candidates (up to {max} mm) have a flow path above the material's ratio"),
    ("gate.reason.thickest", "into the thickest wall at the parting line, {t} mm (the thinnest candidate has {min} mm)"),
    ("gate.weld.cost", "The gate mark and the flow path move."),
    ("gate.weld.fix", "Move the gate (mold make --gate-at) so that the line falls away from a load-bearing, hinge or cosmetic area."),
    ("gate.weld.place", "behind the hole at {hole} mm"),
    ("gate.weld.what", "Weld-line risk: the melt splits round the hole at {hole}, about {d} mm across, and meets again behind it from {from} to {to}; an estimate from straight flow paths, not a fill simulation"),
    ("gate.weld.why", "Where two flow fronts meet they bond less well than the melt elsewhere and can leave a visible line; each split of the flow adds one (Jones, The Mould Design Guide, pp. 355-364)."),
    ("gate.what", "Gate: {reason}"),
    // Gussets. `{braced}` is `gusset.boss` or `gusset.wall`, what the gusset holds up.
    ("gusset.boss", "boss"),
    ("gusset.place", "gusset faces {faces} on face F{base} near {at}"),
    ("gusset.sharp.cost", "A little more material in the corner."),
    ("gusset.sharp.fix", "Round the corner between the gusset and the {braced} with a radius of at least {min} mm."),
    ("gusset.sharp.limit", "inside radius at least {min} mm (the MOLD-CORNER limit)"),
    ("gusset.sharp.what", "sharp inside corner where it meets the {braced}: air is trapped there"),
    ("gusset.tall.cost", "The feature is braced over a little less of its height."),
    ("gusset.tall.fix", "Lower the gusset to at most {max} mm, under the top of the {braced} it braces."),
    ("gusset.tall.limit", "at most {max} mm ({percent} % of {height} mm)"),
    ("gusset.tall.measure", "height {height} mm ({percent} % of the {braced})"),
    ("gusset.tall.what", "{height} mm high, {percent} % of the {braced}"),
    ("gusset.thick.cost", "A thinner gusset braces less; add a gusset if it must."),
    ("gusset.thick.fix", "Thin the gusset to {min} to {max} mm ({low} to {high} x the wall)."),
    ("gusset.thick.limit", "at most {max} mm ({ratio} x the wall)"),
    ("gusset.thick.measure", "thickness {t} mm ({percent} % of the wall)"),
    ("gusset.thick.note.cost", "A thinner gusset braces less."),
    ("gusset.thick.note.fix", "Thin the gusset to {min} mm ({ratio} x the wall) where a sink must not show."),
    ("gusset.thick.note.limit", "{low} to {high} x the wall ({min} to {max} mm)"),
    ("gusset.thick.note.what", "{t} mm thick, {percent} % of the wall: a sink may show where it matters"),
    ("gusset.thick.what", "{t} mm thick, {percent} % of the wall"),
    ("gusset.wall", "wall or rib"),
    // `{problem}` is one of the `.what` texts above.
    ("gusset.what", "gusset {faces} (height ratio {h}, thickness ratio {t}): {problem}"),
    ("gusset.why", "The gusset is {height} mm high, {h_percent} % of the {braced_height} mm {braced} it braces (height ratio {h}), and {thick} mm thick, {t_percent} % of the nominal wall of {nominal} mm (thickness ratio {t}). Its base along the wall is {length} mm; about {typical} x the wall ({typical_mm} mm) is typical (a tip, not a limit)."),
];
