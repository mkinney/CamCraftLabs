//! The texts of the trapped-air check of silicone molds (air.rs, air_cli.rs; CamCraftLabs#961).
//! Provenance: our own wording.
use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    // `{up}` is a direction (`+Z`), `{volume}` and `{left}` are `air.volume`.
    ("air.fill.what", "the mold filled with {up} up keeps {volume} of air, so the casting has a hole there"),
    ("air.limit", "none: air must be able to rise to the opening"),
    ("air.measure", "pocket {height} mm high, {volume}"),
    ("air.no_mesh", "mold air: the part has no surface mesh"),
    ("air.not_closed", "mold air: the part's mesh is not one closed surface, so it cannot be said where air gets out. Repair the part, or join its bodies into one"),
    ("air.pressed", "Under {bar} bar above the atmosphere the air shrinks to {left}, but it does not leave."),
    ("air.silicone.what", "silicone poured over the master with {up} up leaves {volume} of air, so the mold has a hole there"),
    ("air.thin", "The pocket is no wider than about {width} mm on a {step} mm grid, so its volume is not reliable: the grid can miss a thin rib, or read it a whole step wide."),
    ("air.thin.unknown", "The pocket is no wider than the grid ({step} mm), so its volume is not reliable: the grid can miss a thin rib, or read it a whole step wide."),
    ("air.volume", "{v} cm3"),
    ("air.volume.small", "less than 0.01 cm3"),
    ("air.why", "Degassing before the pour takes out bubbles, not this air."),
    ("cli.air.closed.fill", "note: {volume} of the part is not joined to the mold's opening, so the filling cannot reach it"),
    ("cli.air.closed.silicone", "note: the part has {volume} of closed space inside that no silicone reaches"),
    ("cli.air.fill", "{file}: filling the mold, {up} up: {n} pocket(s), {volume} of trapped air"),
    ("cli.air.limits", "The shape alone is checked, with the mold open at its highest point (and at each one up to 0.1 mm lower) and the master clear of the board. Small bubbles, viscosity and slow filling are not. A pocket that lies flat on the board gets no silicone at all. A pocket's width is good to one step of the grid ({step} mm), so the volume of a thin rib or slot can be well off, and one thinner than a step can read far too small. A pocket that is no wider than the grid says so in its own finding."),
    ("cli.air.pressure", "--pressure: a number of bar above the atmosphere, 0 or more"),
    ("cli.air.silicone", "{file}: silicone over the master, {up} up: {n} pocket(s), {volume} of trapped air"),
    ("cli.air.small", "note: with {up} up, {n} more high point(s) with a pocket under 0.1 mm high or narrower than the grid ({step} mm), the first near {at}"),
    ("cli.air.usage", "  mold air <part.step|part.solidcraft|part.sc|part.json> [--silicone-up +z|-x|..|X,Y,Z]
           [--fill-up -z|..|X,Y,Z] [--pressure BAR] [--format text|json]
      Finds the air that a silicone mold traps, for both pours: the silicone over the master
      (up: --silicone-up, default +z) and the resin or metal into the mold (up: --fill-up,
      default the other way: the mold is turned over). Each pocket has its faces, height and
      volume (RESIN-AIR). --pressure (bar above the atmosphere) adds the size of the trapped
      air when the material sets under pressure."),
];
