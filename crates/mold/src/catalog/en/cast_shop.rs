//! Texts of the casting checks of CamCraftLabs#1406: the floating core, the way of the feed and
//! the lug on a wall. Provenance: our own wording; the sources are named in the rules and in
//! docs/decisions/1406-casting-practice.md.
use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    // A sand core: a body of sand that forms a hollow in the casting. {held} is one of the three
    // cast_core.held texts and ends the sentence. {lift} is a weight in grams.
    ("cast_core.feeder", "Its free end lies below a feeder, where the metal stays liquid longest."),
    ("cast_core.held.both", "it is held at {n} openings"),
    ("cast_core.held.none", "it has no opening that could hold it or let the sand out"),
    ("cast_core.held.one", "it is held at one end only"),
    ("cast_core.limit", "held at both ends, or supported at the free end"),
    ("cast_core.measure", "lift about {lift} g"),
    ("cast_core.what", "the hollow inside needs a sand core of about {cm3} cm3; the metal lifts it with about {lift} g, and {held}"),
    ("cast_core.why", "The metal weighs about {metal} g/cm3 and rammed sand about {sand} g/cm3."),
    // Added to the reason of a T junction: a lug or a rib that stands on a wall.
    ("cast_junction.lug", "A lug or rib about as thick as its wall can leave a dimple on the other side of the wall. That comes from the part, not from the gating: in one founder's trial bigger feeders hardly helped (video by olfoundryman)."),
    // The way of the liquid metal from a feeder to a thick section. {feeder} and {at} are points.
    ("cast_path.narrow", "From the best place for a feeder, near {feeder}, the way through the metal narrows to about {thick} mm near {at}. That place freezes first and cuts the thick section off, so make the way thicker up to the feeder."),
    ("cast_path.open", "From the place for a feeder near {feeder} the metal never gets thinner on the way, so a feeder there can help if it is near enough."),
];
