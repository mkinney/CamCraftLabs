//! The English texts of the mold findings: the catalog that every other language falls back to
//! (catalog.rs; CamCraftLabs#711). One line for each text, sorted by id. `{name}` is replaced by a
//! value and must stay in a translation; it may move. `F3` is a face of the part, `D8` a diameter
//! and `R3` a radius, in mm. Names in capitals (`MOLD-THICK`) are rules and stay as they are.
//!
//! The ids end alike: `.what` is the problem (it follows the rule's title and a colon, so it starts
//! with a small letter), `.measure` the measured value, `.limit` what it is compared with, `.why` a
//! sentence after the rule's reason, `.fix` what to do and `.cost` what that fix costs.
//!
//! Rust fragments in en/ are collected by the build and sorted at compile time. The original
//! s-to-w entries remain here; each new migration adds its own fragment without a registry line.
//! Provenance: our own wording; the sources that a text names are in data/mold/.

use findings::catalog::{Entries, count, join};

include!(concat!(env!("OUT_DIR"), "/catalog_parts.rs"));
static ALL: [(&str, &str); count(PARTS)] = super::order::sorted(join(PARTS));
pub const ENTRIES: Entries = &ALL;

#[rustfmt::skip]
const S_TO_W: Entries = &[
    // The score of a check. The two with a number end with the verdict.
    ("score.bad_file", "mold score.json: {error}"),
    ("score.costly", "Score {score} of 100: costly."),
    ("score.none", "No score: cannot be made as designed."),
    ("score.ready", "Score {score} of 100: ready."),
    // What is wrong with a setting. `{text}` is what the user typed; axes, options and face ids stay
    // as they are. `{error}` is another of these texts.
    ("settings.direction", "pull '{text}': use +z, -x, y or x,y,z"),
    ("settings.direction.zero", "pull '{text}': give three numbers that are not all zero"),
    ("settings.faces", "faces '{text}': face ids are numbers, as F3,F7 or 3,7"),
    ("settings.metal", "process {process}: give the metal with --material (one of {list})"),
    ("settings.point", "point '{text}': give X,Y,Z in mm"),
    ("settings.point.three", "point '{text}': give three numbers X,Y,Z in mm"),
    ("settings.side_action", "side action: {error}"),
    ("settings.snap_arm", "snap arm: {error}"),
    ("settings.texture.depth", "texture '{text}': the depth must be a number of mm above 0"),
    ("settings.texture.faces", "texture '{text}': faces are numbers, as F3,F7 or 3,7"),
    ("settings.texture.steep", "texture {depth} mm deep: it would need {deg} deg of draft, which no wall can have; give the depth in mm, at most {most} for this material"),
    // Shut-offs: where core and cavity steel meet across a step of the parting line.
    ("shutoff.drag.why", "The steel drags on a shut-off under {least} deg. The two design notes give {wear} deg as the floor and about {design} deg as the angle to design to."),
    ("shutoff.limit", "at least {deg} deg"),
    ("shutoff.measure", "{deg} deg"),
    ("shutoff.no_face", "shut-off face F{face} is not a face of the part"),
    ("shutoff.no_surface", "shut-off face F{face} has no surface to measure"),
    ("shutoff.place", "face F{face} near {at}"),
    ("shutoff.wear.why", "It molds, but from {least} to {wear} deg the shut-off wears and starts to flash; the two design notes give {wear} deg as the floor and about {design} deg as the angle to design to. That this is a note and not costly is our own choice."),
    ("shutoff.what", "shut-off face F{face} is at {deg} deg to the pull {pull}"),
    // A slide that moves across the pull. `{way}` is a direction (`+X`); `{held}` is
    // `undercut.measure` or `undercut.no_way`.
    ("side.along_pull", "side action {way}: it runs along the pull {pull}; a side action moves across it"),
    ("side.limit", "slide travel at least {travel} mm (depth + {clearance} mm clearance)"),
    ("side.measure", "{depth} mm deep along {way}"),
    ("side.what", "faces {faces} are formed by a side action that leaves along {way}"),
    ("side.why", "An angle pin at {angle} deg needs {pin} mm of working length along the pin (travel / sin {angle} deg); the heel block at {heel} deg locks the slide. Along the pull alone: {held}."),
    ("side.zero", "a side action must be a direction, not zero"),
    // Silicone molds: a block of silicone poured round a master (the part, scaled for shrinkage), for
    // a casting resin or a low-melting metal. `{silicone}` and `{material}` are names of materials,
    // `{process}`, `{id}` and `{list}` ids that the user types. `{gate}` in `silicone.box.what` is one
    // of the two texts `silicone.box.gate_...`. The `.what` texts here start with a capital: they are
    // sentences of a report.
    ("silicone.box.gate_above", "the gate is {d} mm above the lowest point of the cavity"),
    ("silicone.box.gate_low", "the fill starts at the low point of the cavity"),
    ("silicone.box.what", "Silicone {wall} mm round the part on every side, above and below; split at the parting plane (Z {z}). The pour spout in the -X wall runs down to a gate at the parting plane, so {gate}; {vents} vent(s) rise from the high points of the cavity to the top; {keys} keys on the lower half's parting face, at three corners, so the halves close one way only"),
    ("silicone.core.loose", "mold make: the part's cavity meets the parting plane at Z {z} (near X {x}, Y {y}): the split would cut the silicone in the cavity off from the mold, and the core would stand loose between the halves. Choose another --parting, or --open-mold for a part that can be cast through a flat base"),
    ("silicone.core.unresolved", "mold make: the part's mesh is not closed at Z {z}, so a loose core in the mold cannot be ruled out. Repair the part, or choose another --parting"),
    ("silicone.covered", "A high point of the cavity at {at} has part above it, so no vent rises from it: air can be trapped there. Vent it by hand, or turn the part"),
    ("silicone.degas.metal.what", "Degas the {silicone} before the pour"),
    ("silicone.degas.resin.what", "Degas the {silicone} before the pour, and cure the resin under pressure"),
    ("silicone.dry.what", "Post-cure {silicone} to drive out moisture, and dry the mold and the tools, before the metal is poured"),
    ("silicone.inhibit.what", "Keep the master, the box and the clay free of what stops {silicone} from curing, and work warm and dry"),
    ("silicone.key_meets", "mold make: a key at ({x}, {y}) meets the cavity, the spout or a vent"),
    ("silicone.kind", "mold make: a silicone mold takes a casting resin or a metal; {id} is a {kind}"),
    ("silicone.margin", "The pour of {material} is {gap} C below the rating of {silicone}. No source gives a safe margin between them (OPEN-PEWTER-MARGIN): the tool adds none"),
    ("silicone.no_draft", "mold make: --add-draft is for a rigid mold; silicone flexes"),
    ("silicone.no_machine", "mold make: --machine is for an injection mold, not a silicone mold"),
    ("silicone.no_material", "mold make: no material {id} in materials.json"),
    ("silicone.no_row", "mold make: materials.json has no silicone {id}"),
    ("silicone.no_shrink", "mold make: materials.json gives no shrinkage for {id}; give --shrink PCT"),
    ("silicone.no_silicone", "mold make: {process} has no silicone in processes.json"),
    ("silicone.no_surface", "mold make: the part has no surface at the parting plane; move --parting"),
    ("silicone.no_vertices", "mold make: the part has no vertices"),
    ("silicone.not_silicone", "mold make: {process} is not a silicone process"),
    ("silicone.open.loose", "mold make: --open-mold: at each flat end of the part a cavity opens whose silicone would stand loose in the block. Use a split mold, with --parting between the cavities"),
    ("silicone.open.no_base", "mold make: --open-mold needs a flat face at the part's lowest or highest point: the block opens at the part's flat base"),
    ("silicone.open.parting", "mold make: --open-mold opens at the part's flat base, so it takes no --parting"),
    ("silicone.open.what", "Silicone {wall} mm round the part and past its other end; one piece, open at the part's flat base (Z {z}): no split, no pour spout, no gate, no vents, no keys. The silicone past the other end joins the core of a cavity to the block. Pour with the opening up, and pull the casting out through it"),
    ("silicone.parting_outside", "mold make: the parting plane at Z {z} is outside the part (Z {low} to {high})"),
    // The cuts of the mold, also the names of their steps in SolidCraft (as `silicone.step.*` and `make.step.*`).
    ("silicone.piece.gate", "Gate"),
    ("silicone.piece.spout", "Pour spout"),
    ("silicone.piece.vent", "Vent {n}"),
    ("silicone.place", "{material} in {silicone}"),
    ("silicone.rated", "{silicone} is rated to {c} C ({source})"),
    ("silicone.scale.given.what", "The cavity is scaled by the {percent} % given, about the middle of the part's footprint on the parting plane. The master is the part scaled by this (--part-out)"),
    ("silicone.scale.what", "The cavity is scaled by {percent} %: the shrinkage of {material} plus that of {silicone} (the middle of each range), about the middle of the part's footprint on the parting plane. The master is the part scaled by this (--part-out)"),
    // The note at the top of a SolidCraft command script; `{body}`, `{upper}` and `{lower}` are names
    // of bodies in SolidCraft, and the `solidcraft-cli` command stays as it is.
    ("silicone.script.mold", "CamCraftLabs#236 silicone mold for {part} ({material} in {silicone}, {process}, shrinkage {percent} %, silicone wall {wall} mm, parting plane at Z {z}). Written by mold make; run it on the part: solidcraft-cli run <this file> --in <part.step> --out <halves.step>. The part's body must be named '{body}' in SolidCraft. The upper half is '{upper}', the lower half with the keys '{lower}'."),
    ("silicone.script.mold.open", "CamCraftLabs#966 silicone open mold for {part} ({material} in {silicone}, {process}, shrinkage {percent} %, silicone wall {wall} mm). One piece, open at the part's flat base at Z {z}: no split, no pour spout, no gate, no vents, no keys; the core is joined to the block. Written by mold make; run it on the part: solidcraft-cli run <this file> --in <part.step> --out halves.step. The part's body must be named '{body}' in SolidCraft."),
    ("silicone.script.part", "CamCraftLabs#236: the part {part} scaled as the cavity of the silicone mold takes it (the master; the void check compares the halves with it)."),
    ("silicone.sizes", "Our own sizes, which no source gives: pour spout {spout} mm, gate {gate} mm, vents {vent} mm (a vent at a peak or dome starts {sink} mm below its top, so that it meets the cavity), keys of {key} % of the wall in radius. Change them by hand if the casting needs it"),
    ("silicone.step.block", "Silicone block"),
    ("silicone.step.key", "Key {n}"),
    ("silicone.step.seat", "Key {n} seat"),
    ("silicone.takes_none", "mold make: {process} takes no material"),
    // Snap-fit arms. `L`, `h` and `Y` are the length, the thickness and the overlap of the hook, as
    // in the source's figure. `{sizes}` is `snap.sizes`, `{verdict}` one of `snap.verdict`, and
    // `{row}` the row of the source's table that the plastic takes its limit from.
    ("snap.arm.empty", "snap arm: pick the faces of the arm"),
    ("snap.arm.hook_middle", "snap arm {faces}: the hook is in the middle of the outline, so the root end is not clear"),
    ("snap.arm.no_across", "snap arm {faces}: no flat face across the arm's sides; pick its sides, its end and its hook"),
    ("snap.arm.no_face", "snap arm: the part has no face F{face}"),
    ("snap.arm.no_flat", "snap arm {faces}: no flat side; pick the arm's flat faces"),
    ("snap.arm.no_hook", "snap arm {faces}: no hook found; no picked face across the arm's length stands out past its thickness. The check takes the broadest picked flat faces as the faces the arm bends across, so the arm must be wider than it is thick, and its hook must be in the pick, with a contact face square to the arm"),
    ("snap.arm.no_length", "snap arm {faces}: the hook starts at the root, so there is no arm length (L {l} mm)"),
    ("snap.arm.no_pair", "snap arm {faces}: no pair of broad faces that face away from each other, so no arm thickness; pick the arm's two broad faces (with outward normals)"),
    ("snap.arm.no_side", "snap arm {faces}: no side face; pick the two faces on the sides of the arm (across its width). The check takes the broadest picked flat faces as the faces the arm bends across, so pick the arm's two broad faces too"),
    ("snap.arm.no_span", "snap arm {faces}: the faces do not span an arm (length {l} mm, thickness {h} mm)"),
    ("snap.arm.two_hooks", "snap arm {faces}: hooks stand out on both sides of the arm; pick one arm with one hook"),
    ("snap.arm.uneven", "snap arm {faces}: the arm's thickness is not one value from its root to its hook (a thick root, a step, a taper, or a root radius larger than h {h} mm); the check measures a straight arm of constant section, with its two broad faces picked over the whole length"),
    ("snap.limit", "at most {once} % for one assembly, {many} % for repeated use ({material}, as {row})"),
    ("snap.measure", "strain {strain} % ({sizes})"),
    ("snap.no_strain", "snap arm {faces}: no strain"),
    ("snap.row.abs", "ABS"),
    ("snap.row.pa", "PA, dry"),
    ("snap.row.pa_glass", "PA with 30 % glass, dry"),
    ("snap.row.pc", "PC"),
    ("snap.sizes", "L {l} mm, h {h} mm, Y {y} mm"),
    ("snap.unknown.limit", "no cited limit for {material}"),
    ("snap.unknown.what", "arm at faces {faces}: strain {strain} % ({sizes}), {verdict}"),
    ("snap.unknown.why", "A straight arm ({sizes}) bends {strain} % over its hook; {verdict}, so the check does not guess one."),
    ("snap.verdict.breaks", "breaks at the first assembly"),
    ("snap.verdict.many", "for one assembly and for repeated use"),
    ("snap.verdict.once", "for one assembly only, not for repeated use"),
    ("snap.verdict.unknown", "no strain limit is known for this plastic"),
    ("snap.what", "arm at faces {faces}: strain {strain} % ({sizes}; limit {once} % for one assembly, {many} % for repeated use ({material}, as {row})), {verdict}"),
    ("snap.why", "A straight arm ({sizes}) bends {strain} % over its hook: {verdict}."),
    // The root of a snap-fit arm. `{problem}` is one of the other `.what` texts.
    ("snap_root.corner.limit", "inside radius at least {min} mm"),
    ("snap_root.corner.measure", "inside radius {r} mm at the root"),
    ("snap_root.corner.why", "The arm bends most at its root, and the strain of MOLD-SNAP does not count the extra stress of a tight corner there. MOLD-CORNER reports the corner too, with its larger limit, and the score counts it there."),
    ("snap_root.measure", "thickness {h} mm ({ratio} x the wall of {wall} mm)"),
    ("snap_root.place", "root of the arm at faces {faces} near {at}"),
    ("snap_root.sharp.what", "the inside corner at its root is sharp; it needs a radius of at least {min} mm"),
    ("snap_root.sink.limit", "{min} to {max} mm (1/2 to 2/3 of the wall)"),
    ("snap_root.sink.what", "{h} mm thick on a wall of {wall} mm ({ratio} x): a sink may show on the other side"),
    ("snap_root.thick.limit", "at most {max} mm (2/3 of the wall)"),
    ("snap_root.thick.rib", "MOLD-RIB reports the same arm as too thick, so this is a note and the score counts it once."),
    ("snap_root.thick.what", "{h} mm thick on a wall of {wall} mm ({ratio} x), more than 2/3 of it"),
    ("snap_root.tight.what", "the inside corner at its root has a radius of {r} mm; it needs at least {min} mm"),
    ("snap_root.what", "arm at faces {faces}: {problem}"),
    // Stands where a source would, when a material has none.
    ("source.none", "no source"),
    // Molded lettering, raised from a face or sunk into it. `{broken}` is a list of `text.fine`,
    // `.high`, `.narrow` and `.steep`; `{counted}` is `3 MOLD-DRAFT`, or two such with `text.and`;
    // `{each}` is a list of other findings.
    ("text.and", "{a} and {b}"),
    ("text.fine", "stroke {stroke} mm, under {min} mm"),
    ("text.folded", "It stands for {counted} finding(s) on these faces, worst {worst}: {each}."),
    ("text.high", "{height} mm high, over {max} mm"),
    ("text.limit", "at most {max} mm; stroke at least {ratio} x the height and at least {stroke} mm; side walls at least {deg} deg"),
    ("text.narrow", "stroke {stroke} mm, under {ratio} x the height ({min} mm)"),
    ("text.raised.measure", "{height} mm high, stroke {stroke} mm, side walls {deg} deg"),
    ("text.raised.what", "raised lettering of {n} strokes on face F{base}: {broken}"),
    ("text.steep", "side walls {deg} deg, steeper than {min} deg of draft"),
    ("text.sunk.measure", "{height} mm deep, stroke {stroke} mm, side walls {deg} deg"),
    ("text.sunk.what", "sunk lettering of {n} strokes on face F{base}: {broken}"),
    ("text.why", "This note stands for the lettering's side walls and inside corners: {draft} and {corner} do not list its faces again, and the score still counts them."),
    // Thick sections.
    ("thick.limit", "at most {max} mm (nominal wall {nominal} mm / {ratio})"),
    ("thick.measure", "section {section} mm"),
    ("thick.what", "the section at faces {faces} is {section} mm across"),
    ("thick.why", "The nominal wall of the part is {nominal} mm."),
    // Molded threads that the user marks. `{mark}` is what was typed (`F3:1.5`).
    ("thread.bad_mark", "thread '{mark}': give the faces and the pitch in mm, as F3:1.5"),
    ("thread.internal.cost", "The mating part must be that screw."),
    ("thread.internal.fix", "Consider a thread-forming screw into a plain boss instead of a molded thread."),
    ("thread.internal.what", "internal thread at faces {faces} needs an unscrewing or collapsible core"),
    ("thread.no_face", "thread {faces}: the part has no face F{face}"),
    ("thread.no_make", "mold make draws no slide or unscrewing core: a mold for a thread that needs one (MOLD-THREAD) is not planned"),
    ("thread.no_mesh", "thread {faces}: the faces have no mesh"),
    ("thread.no_pitch", "thread {faces}: the pitch must be above 0 mm"),
    ("thread.not_one", "thread {faces}: mark faces of one cylinder only (the same radius and side, joined); give each thread its own mark"),
    ("thread.pitch.cost", "The mating thread changes too."),
    ("thread.pitch.fix", "Use a coarser thread with rounded crests and roots, or an Acme or buttress form."),
    ("thread.pitch.limit", "at least {min} mm (32 threads per inch)"),
    ("thread.pitch.measure", "pitch {pitch} mm"),
    ("thread.pitch.what", "thread at faces {faces} has a pitch of {pitch} mm"),
    ("thread.slides.across.why", "Here its axis does not lie across the pull {pull}."),
    ("thread.slides.cost", "The parting line mark runs along the thread."),
    ("thread.slides.fix", "Move the thread to the parting line: put its axis in the parting plane."),
    ("thread.slides.height.why", "Here its axis is at height {height} mm, the parting plane at {parting} mm."),
    ("thread.slides.what", "external thread at faces {faces} is off the parting line and needs slides"),
    ("thread.stop.cost", "The thread engages over a shorter length."),
    ("thread.stop.fix", "Stop the thread short of the end: leave a plain length of cylinder, and mark the threaded length only."),
    ("thread.stop.what", "thread at faces {faces} runs into flat faces {ends} with no plain stop"),
    ("thread.stop.why", "A marked face is taken as threaded over its whole length."),
    ("thread.twice", "thread {faces}: a face is in two threads"),
    // Undercuts. To strip is to force the part off the mold over the undercut; `{percent}` is
    // (A - B) / B, the larger and the smaller size.
    ("undercut.held.what", "faces {faces} cannot leave the mold along the pull"),
    ("undercut.held.why", "This is more than {material} can be stripped over ({percent} %)."),
    ("undercut.limit", "under {percent} % for {material} to strip off"),
    ("undercut.measure", "{percent} % undercut"),
    ("undercut.no_limit", "no strippable undercut known for {material} ({source})"),
    ("undercut.no_source.why", "No checked source gives a strippable undercut for {material} ({source}), so the check strips nothing."),
    ("undercut.no_way", "no sideways move frees it"),
    ("undercut.strip.what", "faces {faces} hold the part by {held}"),
    ("undercut.strip.why", "{material} takes up to {percent} % (A - B) / B."),
    // A step in the wall.
    ("uniform.limit", "taper over at least {min} mm ({ratio} x the change)"),
    ("uniform.measure", "change {change} mm within {d} mm"),
    ("uniform.repeat.every", "The same step is found at {n} places, every {gap} degrees around the pull axis."),
    ("uniform.repeat.like", "A like step of {lo} to {hi} mm is found at {n} places, every {gap} degrees around the pull axis."),
    ("uniform.repeat.like.some", "A like step of {lo} to {hi} mm is found at {n} places around the pull axis."),
    ("uniform.repeat.some", "The same step is found at {n} places around the pull axis."),
    ("uniform.what", "the wall goes from {thick} to {thin} mm within {d} mm"),
    // The wall against the material's range. The nominal wall is the usual wall of the part.
    ("wall.faces.measure", "wall {t} mm"),
    ("wall.faces.what", "faces {faces} are {t} mm thick, thinner than {material} fills"),
    ("wall.limit", "{min} to {max} mm for {material}"),
    ("wall.no_face", "flow-leader face F{face} measures no wall; mark a flat face of the thicker channel"),
    ("wall.nominal.measure", "nominal wall {t} mm"),
    ("wall.thick.what", "the nominal wall is {t} mm, thicker than {material} takes"),
    ("wall.thin.what", "the nominal wall is {t} mm, thinner than {material} fills"),
    ("wall.unknown.limit", "not known for {material} ({source})"),
    ("wall.unknown.what", "the wall is not checked: no wall range is known for {material}"),
    ("wall.unknown.why", "No checked source gives a wall range for {material} ({source}); check the wall with the resin maker's data."),
    ("wall.why", "The range for {material} is {min} to {max} mm."),
    // How much the main walls vary. A flow leader is a thicker channel from the gate.
    ("wall_var.crystalline", "Such a resin takes about half the variation of a low-shrink one (Bayer p. 21)."),
    ("wall_var.gate", "{gate}, near {at}, is in the thinner wall ({t} mm): fill from the thick wall to the thin one, not the other way."),
    ("wall_var.gate_set", "Gate {n} as set"),
    ("wall_var.gate_suggested", "The suggested gate"),
    ("wall_var.leader.limit", "at most {max} mm (nominal wall {nominal} mm + {percent} %)"),
    ("wall_var.leader.measure", "flow leader {t} mm"),
    ("wall_var.leader.what", "the flow leader on F{face} is {t} mm, {percent} % thicker than the nominal wall"),
    ("wall_var.leader.why", "The source gives this limit for low-shrink resins; {material} shrinks more, so keep the leader thinner still."),
    ("wall_var.limit", "at most {percent} % for {material}"),
    ("wall_var.measure", "variation {percent} % ({thin} to {thick} mm, nominal wall {nominal} mm)"),
    ("wall_var.no_family", "material '{material}': no resin family"),
    ("wall_var.place.thicker", "the thicker walls, faces {faces} near {at}"),
    ("wall_var.place.thinner", "the thinner walls, faces {faces} near {at}"),
    ("wall_var.what", "the main walls go from {thin} to {thick} mm, {percent} % of the nominal wall"),
    ("wall_var.why", "{material} is {family}. The main walls are measured without ribs, bosses, thick sections, marked flow leaders and regions under {percent} % of the wall area (our own choice), except the end of a wall behind a taper. The taper that the required draft gives a wall along the pull does not count."),
    // Warp of a glass-filled resin. `{glass}` and `{share}` are the resin's own notes in
    // data/mold/materials.json. `s` and `f` are symbols and stay as they are.
    ("warp.factors", "The cavity takes (1 + s) across the flow and (1 + f s) along it: s is the shrinkage across the flow, f is {share} ({source}). Confirm s and f with the resin maker or a trial."),
    ("warp.gate.what", "{material} shrinks less along the flow than across it, and with this gate place the flow is not one direction: check the warp with a fill study"),
    ("warp.limit", "warp risk above {min} mm"),
    ("warp.measure", "flow {flow} mm"),
    ("warp.no_source", "No checked source gives a shrinkage in per cent for each direction (OPEN-RESIN-SHRINK)."),
    ("warp.one_way.what", "one scale factor cannot fit {material}: it shrinks less along the flow than across it, and the flow runs about {flow} mm one way, so expect warp"),
    ("warp.place", "far end of the flow, F{face}"),
    ("warp.shape.what", "{material} shrinks less along the flow than across it, and this is not a thin flat or box-like part, so the flow may not be one direction: check the warp with a fill study"),
    ("warp.suggested", "No gate is set: the suggested gate (MOLD-GATE) is used."),
    ("warp.why", "{material}: {glass} ({source})."),
];
