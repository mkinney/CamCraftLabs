//! The texts of the bubble estimate (bubbles.rs, bubbles_cli.rs; CamCraftLabs#961).
//! Provenance: our own wording.

use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    // `{liquid}` is the name of a material or `cli.bubbles.yours`, `{source}` its data sheet and
    // page or `cli.stretch.typed`, `{options}` a list of options (`--viscosity, --density`).
    ("cli.bubbles.gap", "An upright gap that starts at the surface of the liquid and is narrower than about {gap} mm is not run through down to that depth in this time by the weight of the liquid in it alone, with the air free to leave at the bottom. Take it as a rough guide and not as a limit. Liquid that stands over the gap pushes too, and a narrower gap fills. The liquid thickens, which asks for a wider gap. From a gap that is closed at the bottom the air must come back up through the liquid, and from a narrow one it may not."),
    ("cli.bubbles.gap_under", "With {over} mm of liquid over its top, a gap of {length} mm fills in this time when it is wider than about {gap} mm, by the same reckoning."),
    ("cli.bubbles.limits", "This is an estimate for slow, round bubbles, each alone and away from walls, in a liquid that stays as thin as when it was mixed. It thickens during the pot life, so larger bubbles stay too: if its viscosity doubles steadily in that time, both sizes are about a fifth larger. A bubble moves the liquid far more slowly than stirring does, so a silicone that gets thinner while it is stirred is thicker for the bubble than its data sheet says, and larger bubbles stay. Cold makes the liquid thicker and its pot life longer, and warmth does the opposite. Bubbles that cling to a surface are not covered: they make the small pits on a casting. Filled mixes (plaster, concrete, metal powder in resin) are not covered either: they can hold a bubble for good. Air that the shape traps is another check: mold air."),
    ("cli.bubbles.liquid", "{liquid}: {viscosity} cP, pot life {minutes} min, {density} g/cm3 ({source}), {depth} mm deep"),
    ("cli.bubbles.missing", "{liquid}: the estimate needs values that are not known. Give {options}"),
    ("cli.bubbles.number", "{option}: a number above 0"),
    ("cli.bubbles.over", "--over: less than --depth, which is the layer and the gap together"),
    ("cli.bubbles.pressed", "A pressure of {bar} bar above the atmosphere makes each bubble {share} times as wide, so these are the sizes of bubbles that are {small} mm and {large} mm in open air. A smaller bubble rises more slowly: pressure does not help bubbles out. It makes them small, and it lets their air dissolve in the liquid, which this estimate leaves out."),
    ("cli.bubbles.result", "From the bottom, a bubble smaller than about {small} mm does not get out before the pot life ends. One larger than about {large} mm can. Between the two it depends on how clean the bubble's surface is."),
    ("cli.bubbles.silicone", "--silicone {id}: not a silicone of materials.json (one of {list}); for another liquid give --viscosity, --pot-life and --density"),
    ("cli.bubbles.too_thin", "{liquid}: too thin, too deep, or too short a time, for this estimate: the bubbles rise too fast for the formula"),
    ("cli.bubbles.usage", "  mold bubbles --depth MM [--silicone ID] [--viscosity CP] [--pot-life MIN]
               [--density G/CM3] [--pressure BAR] [--over MM]
               [--vacuum MBAR --vacuum-time MIN] [--format text|json]
      Estimates which small bubbles rise out of a silicone or a casting resin before its pot life
      ends, and how narrow a gap it still fills. --depth is how deep the liquid stands. The values
      come from --silicone (such as mold-star-30) or from the data sheet of your own liquid; a
      value that you type goes before the one of the table. --pressure is above the atmosphere.
      --over is the layer of liquid over the top of a gap. --vacuum is the pressure that is left
      in the chamber before the pour, and --vacuum-time how long it is held."),
    ("cli.bubbles.vacuum", "In a vacuum of {mbar} mbar for {minutes} min before the pour, each bubble is {times} times as wide and rises faster: one that is larger than about {size} mm in open air gets out of {depth} mm of liquid in that time. The liquid rises in the cup while it does. Air that is stirred or poured in after that is not taken out."),
    ("cli.bubbles.vacuum.both", "--vacuum and --vacuum-time go together: the pressure that is left, in mbar, and the minutes it is held"),
    ("cli.bubbles.vacuum.wrong", "--vacuum: the pressure that is left in the chamber, above 0 and at most 1013 mbar; or the bubbles rise too fast for the formula"),
    ("cli.bubbles.yours", "your liquid"),
];
