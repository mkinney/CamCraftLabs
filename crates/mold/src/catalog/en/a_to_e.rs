//! The English texts of the mold findings whose id starts with a letter from a to e (catalog/en.rs).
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
    ("cast_check.material_choices", "{name}: {process} does not take it; it takes {choices}."),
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
    ("cast_junction.contact.cost", "The mold of mold make places it on the thick section or at the part's -X side; another place is cut by hand."),
    ("cast_junction.contact.fix", "Move the {name} to the end or edge of a section, so that it extends the section and makes no T."),
    ("cast_junction.contact.place", "{name} near {at}"),
    ("cast_junction.contact.what", "the {name} ({width} mm) stands on a wall of {wall} mm that runs past it on both sides, a T junction that holds a circle of {circle} mm"),
    ("cast_junction.contact.why", "A feeder or a gate planted on a wall makes a hot spot of its own."),
    ("cast_junction.cost", "Each T is a smaller hot spot than the X, but still one: thin the wall that joins there too."),
    ("cast_junction.fix", "Stagger the crossing walls so that they meet as two T junctions, or core a hole through the crossing."),
    ("cast_junction.kind.l", "an L junction"),
    ("cast_junction.kind.t", "a T junction"),
    ("cast_junction.kind.x", "an X junction"),
    ("cast_junction.limit", "at most {max} mm ({ratio} x the wall)"),
    ("cast_junction.measure", "circle {d} mm ({ratio} x wall {wall} mm)"),
    ("cast_junction.place", "inside corners at faces {faces} near {at}"),
    ("cast_junction.what", "{kind} holds a circle of {d} mm, {ratio} x the thickest wall that meets there ({wall} mm)"),
    ("cast_junction.why", "The walls that meet there are {walls} mm. The {ratio} x is our own choice, after CAST-RISER's modulus ratio."),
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
    // Check orchestration: rejected settings, material note and offered draft script.
    ("check.bend", " {material}: {text} ({source})."),
    ("check.draft", "Draft offered by mold check for {file} (pull {pull}, parting plane at {parting} mm). Run these steps on the part's design, or add them to the part's command script."),
    ("check.hinge", "hinge marks are for injection molding; {part} has no living hinge"),
    ("check.no_mesh", "{file}: the part has no surface mesh"),
    ("check.no_pull", "the pull direction must not be zero"),
    ("check.no_spacing", "the sample spacing must be above 0"),
    ("check.part.casting", "a casting"),
    ("check.part.rotational", "a rotational part"),
    ("check.part.rubber", "a rubber part"),
    ("check.part.silicone", "a part for a silicone mold"),
    ("check.parting.leaning", "The parting plane stands at {to} mm, raised from the part's lowest point at {from} mm: the part is wider at {to} mm than below it, and a plane at the lowest point would hold it in the mold ({faces} faces)."),
    ("check.parting.raised", "The parting plane stands at {to} mm, raised from the part's lowest point at {from} mm: the part stands on an edge rounding or chamfer ({faces} faces) that would hold it in the mold there, so the plane goes to the top of the rounding."),
    ("check.process", "process '{process}': mold check runs injection, {casting}, {rotational}, {rubber} and {silicone}"),
    ("check.shutoff", "shut-off faces are checked for injection molding only"),
    ("check.threads", "threads: MOLD-THREAD checks injection molding only"),
    // The command line of `mold check` and `mold render`. Commands, options, ids, file formats and the
    // words in capitals for a value (`MM`, `FILE`) are typed as they stand here, in every language.
    ("cli.argument", "unknown argument {argument}"),
    ("cli.check.silicone_only", "--silicone, --backing and --all-directions are for a silicone mold (--process resin-silicone), not for {process}"),
    ("cli.check.usage", "usage:
  mold check <part.step|part.solidcraft|part.sc|part.json> [--pull +z|-x|..|X,Y,Z] [--parting MM]
             [--material pp|hdpe|ldpe|ps|abs|pom|pa66|pa66-gf|pa6|pa6-gf|pc|tpu]
             [--texture DEPTH_MM[:F1,F2,..]]
             [--side-action +y|-x|..|X,Y,Z ..] [--thread F1[,F2..]:PITCH ..] [--shutoff F1,F2,..]
             [--format text|json|markdown|report]
             [--draft-script FILE]
             [--gate X,Y,Z ...] [--cosmetic F1,F2,..] [--load F1,F2,..] [--snap F1,F2,.. ..]
             [--flow-leader F1,F2,..] [--machine ID]
      Checks the part for injection molding along the pull (default +z) with a flat parting
      plane (default: at the lowest point of the part, or at the top of a rounded or
      chamfered lower edge; the check says when). --draft-script writes the offered draft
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
      --machine (an injection press of data/mold/machines/, such as buster-beagle-mk2) adds
      MOLD-SHOT, MOLD-CLAMP and MOLD-SIZE for one cavity of the part, without sprue and
      runner; a limit that no source gives is said, not guessed.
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
             [--process resin-silicone --material RESIN [--silicone ID] [--backing ID]
              [--fill-up turned|same|+z|..|X,Y,Z] [--all-directions]]
      A silicone mold and what is cast in it (RESIN-AIR, RESIN-STRETCH). --silicone is the
      silicone on the master and --backing the softer one behind a face coat. --fill-up is the
      way up while the mold is filled (default turned: turned over after the silicone pour).
      --all-directions gives the trapped air with each of the six axes up.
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
    ("cli.make.open_mold.process", "--open-mold is for a silicone mold (resin-silicone or pewter-silicone)"),
    ("cli.make.part_body", "--part-body: a name"),
    // `{gravity}` and `{zamak}` are the two gravity processes, `{silicone}` a list of ids.
    ("cli.make.process", "--process {process}: use injection, epoxy-tooling, {silicone}, {gravity} or {zamak}"),
    ("cli.make.runner", "--runner and --runner-half are for an injection mold"),
    ("cli.make.script", "script: {out}; run: solidcraft-cli run {out} --in <part.step> --out halves.step"),
    ("cli.make.summary", "{file}: {mold}, shrinkage {percent} %, block {x} x {y} x {z} mm, parting plane at Z {height}, {cuts} cuts, {n} finding(s)"),
    ("cli.make.summary.silicone", "{file}: {process} mold for {material} in {silicone}, shrinkage {percent} %, silicone block {x} x {y} x {z} mm, parting plane at Z {height}, {keys} keys, {cuts} cuts, {n} finding(s)"),
    ("cli.make.summary.silicone.open", "{file}: {process} open mold for {material} in {silicone}, shrinkage {percent} %, silicone cylinder {d} mm across x {h} mm high, one piece, open at Z {z}, {n} finding(s)"),
    ("cli.make.three_plates", "three plates: sprue plate {sprue}, floating plate {floating}, moving half {moving} mm; open the parting plane {parting_stroke} mm, then the runner plane (Z {height}) {runner_stroke} mm"),
    ("cli.make.usage", "  mold make <part.step|part.solidcraft|part.sc|part.json> --machine morgan-g100t|tormach|pim-150a
             --out MOLD.json [--part-out PART.json] [--material pp|hdpe|ldpe|ps|abs]
             [--parting MM] [--pull +z] [--shrink PCT] [--add-draft] [--part-body NAME]
             [--process injection|epoxy-tooling] [--mold-material EPOXY] [--format text|json]
             [--gate edge|fan|tab|tunnel|pin] [--gate-at -x|+x|-y|+y|X,Y] [--cosmetic F1,F2]
             [--cavities 1|2|4] [--runner full-round|trapezoid|half-round]
             [--runner-half fixed|moving] [--measured-ratio N]
      Writes a two-plate injection mold with a flat parting plane as a SolidCraft command
      script: run it with solidcraft-cli run MOLD.json --in <part.step> --out halves.step.
      The gate goes where the part says: into the thickest wall at the parting line, at an
      end of the long axis, with the shortest flow path, never on a face named by --cosmetic;
      --gate-at puts it on a side or at a point of the outline. The plan says where and why.
      --measured-ratio is the flow length over the wall that a test shot reached on your own
      press and plastic; MOLD-FLOW then compares with it, not with the production limit.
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
             [--open-mold]
      Writes a silicone mold: a block with a 1/2 in wall (RESIN-BOX), split at the parting
      plane, keys, a pour spout down to a gate on the parting plane, and vents at the high points.
      A metal goes into silicone only below the silicone's rating: Zamak is refused.
      A cavity that meets the parting plane is refused: the split would cut the silicone in the
      cavity off from the mold, and the core would stand loose (CamCraftLabs#966).
      --open-mold writes a one-piece mold instead: a cylinder of silicone open at the part's flat
      base, with the core joined past the other end, and no split, spout, gate, vents or keys. It
      takes no --parting, and the part must have a flat face at its lowest or highest point.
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
    // Value-table and silicone-pour diagnostics (data.rs); temperatures use whole degrees.
    ("data.default", "{name}: unknown default {d}"),
    ("data.default_question", "{name}: unknown open question {q}"),
    ("data.empty", "{at}: no number, text or open question"),
    ("data.held", "{at}: a value held by an open question cannot be checked"),
    ("data.highest", "the highest is {name} at {temperature} C"),
    ("data.kind", "{name} {id}: unknown kind {kind}"),
    ("data.machines", "mold machines"),
    ("data.melt", "{metal}: melts up to {melt} C, not below the rating of {mold} ({rating} C)"),
    ("data.no_pour", "{name}: no pour temperature from a source"),
    ("data.no_rating", "{name}: no rated temperature from a source"),
    ("data.no_silicone", "{process} has no silicone mold material"),
    ("data.no_silicone_rating", "none has a rating from a source"),
    ("data.page", "{at}: no page"),
    ("data.parse", "mold {name}: {e}"),
    ("data.pour", "{metal}: pour {pour} C is not below the rating of {mold} ({rating} C)"),
    ("data.process", "{id}: unknown process {process}"),
    ("data.question", "{at}: unknown open question {q}"),
    ("data.range", "{at}: min {lo} above max {hi}"),
    ("data.refused", "{metal} into silicone is refused: {why}"),
    ("data.refused_melt", "{metal} into silicone is refused: it melts up to {melt} C and no silicone in materials.json is rated above that ({best}); a silicone rated above {melt} C must be cited first{question}"),
    ("data.rule", "{name} {id}: unknown rule {r}"),
    ("data.source_missing", "{at}: no source"),
    ("data.source_unknown", "{at}: unknown source {src}"),
    ("data.unchecked", "{at}: source {src} is not checked"),
    ("data.unit", "{at}: a number without a unit"),
    ("data.values", "{name} {id}: no values"),
    ("data.web", "{at}: a web page needs its section and the date it was read"),
    ("data.zamak_question", " (OPEN-ZAMAK-GRAVITY)"),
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
];
