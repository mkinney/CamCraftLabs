//! Casting-part display text. Provenance: our existing English wording (CamCraftLabs#711).
use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    ("cast_part.about", "about {value}"),
    ("cast_part.cite.page", "{cite}, p. {page}"),
    ("cast_part.cite.pages", "{cite}, pp. {page}"),
    ("cast_part.cite.raw", "{cite}, {page}"),
    ("cast_part.deg", "{value} deg"),
    ("cast_part.draft.cost", "The faces lean by the draft angle; a face that must stay square is machined after casting."),
    ("cast_part.draft.grip", "The casting shrinks onto an inside face as it cools and grips the mold there, so give it more draft than an outside face where you can (general range: 2 to 5 deg inside, 1 to 3 deg outside; eFunda, Permanent Mold Casting)."),
    ("cast_part.draft.limit", "at least {need} deg for a draw of {draw} mm"),
    ("cast_part.draft.sand", "1/8 in per foot of draw."),
    ("cast_part.draft.what", "{side} faces {faces} have {least} deg of draft along {pull}"),
    ("cast_part.draft.why", "For a draw of {draw} mm the table gives {need} deg, at least the 3 deg that ASM 15 calls workable; the larger figure is taken for inside and outside faces alike."),
    ("cast_part.hole.diameter", "diameter {d} mm"),
    ("cast_part.hole.draft", "the cored hole of {d} mm at faces {faces} has {angle} deg of draft"),
    ("cast_part.hole.drill", "Drill it after casting, or core it at 1/4 in and machine it to size."),
    ("cast_part.hole.limit", "at least {need} deg for a hole of {inches} in"),
    ("cast_part.hole.minimum", "at least {mm} mm ({inches} in)"),
    ("cast_part.hole.small", "the hole of {d} mm at faces {faces} is too small to core"),
    ("cast_part.inside", "inside (core)"),
    ("cast_part.no_source", "no source"),
    ("cast_part.outside", "outside (cavity)"),
    ("cast_part.under", "under {value}"),
    ("cast_part.wall.limit", "at least {limit} mm ({cite})"),
    ("cast_part.wall.measure", "wall {wall} mm"),
    ("cast_part.wall.unknown", "not known: no source gives the least wall of {material} for {process}{open}; the thinnest wall is {wall} mm, so a trial pour decides"),
    ("cast_part.wall.what", "faces {faces} are {wall} mm thick, under the {limit} mm that {material} needs for {process}"),
];
