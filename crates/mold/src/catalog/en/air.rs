//! The texts of the trapped-air check of silicone molds (air.rs, air_cli.rs; CamCraftLabs#961).
//! Provenance: our own wording.
use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    // `{up}` is a direction (`+Z`), `{volume}` and `{left}` are `air.volume`. The board is the flat
    // plate that the master (the part that is copied) stands on while the silicone is poured.
    ("air.at_bottom", "The air of this pocket gets out no higher than the master's lowest point. If the master stands on the board there, no silicone gets in at all: check again with the master on the board."),
    ("air.fill.what", "the mold filled with {up} up keeps {volume} of air, so the casting has a hole there"),
    ("air.limit", "none: air must be able to rise to the opening"),
    ("air.measure", "pocket {height} mm high, {volume}"),
    ("air.no_mesh", "mold air: the part has no surface mesh"),
    ("air.not_closed", "mold air: the part's mesh is not one closed surface, so it cannot be said where air gets out. Repair the part, or join its bodies into one"),
    ("air.pressed", "Under {bar} bar above the atmosphere the air shrinks to {left}. The pocket is still not vented, so the air stays. The weight of the liquid over the pocket is left out: about 0.01 bar for each 100 mm."),
    ("air.silicone.what", "silicone poured over the master with {up} up leaves {volume} of air, so the mold has a hole there"),
    ("air.thin", "The pocket is no wider than about {width} mm on a {step} mm grid, so its volume is not reliable: the grid can miss a thin rib, or read it a whole step wide."),
    ("air.vacuum", "Under a vacuum after the pour, with {mbar} mbar left, the air swells, spills past the rim of the pocket and rises out. When the air is let back in, about {left} stays (Boyle's law)."),
    ("air.volume", "{v} cm3"),
    ("air.volume.small", "less than 0.01 cm3"),
    ("air.why", "Degassing before the pour takes out bubbles, not this air."),
    ("cli.air.board", "note: the board closes {volume} under the master, so no silicone gets in there. That is no trapped air, but the mold does not form that part of the shape"),
    ("cli.air.closed.fill", "note: {volume} of the part is not joined to the mold's opening, so the filling cannot reach it"),
    ("cli.air.closed.silicone", "note: the part has {volume} of closed space inside that no silicone reaches"),
    ("cli.air.fill", "{file}: filling the mold, {up} up: {n} pocket(s), {volume} of trapped air"),
    // `{face}` is a face such as `F3`; `{n}` counts faces.
    ("cli.air.level.fill", "note: with {up} up, {area} cm2 of level roof lie below the opening, on {n} face(s), the first is {face}. Air does not run along a level roof, so bubbles can stay under it. Tilt the mold a little, or vent that face"),
    ("cli.air.level.silicone", "note: with {up} up, {area} cm2 of the master face straight down with silicone under them, on {n} face(s), the first is {face}. Air does not run along a level face, so bubbles can stay under it. Tilt the master a little, or stand that face on the board (--board)"),
    ("cli.air.limits", "The shape alone is checked, with the mold open at its highest point (and at each one up to 0.1 mm lower). Without --board the master is taken as clear of the board, with silicone under it. Small bubbles, viscosity and slow filling are not checked. A pocket's width is good to one step of the grid ({step} mm); a small pocket is measured again on lines up to 8 times closer. The volume of a rib or slot thinner than two steps can still be well off, and one thinner than a step can read far too small: such a pocket says so in its own finding."),
    ("cli.air.pressure", "--pressure: a number of bar above the atmosphere, 0 or more"),
    ("cli.air.silicone", "{file}: silicone over the master, {up} up: {n} pocket(s), {volume} of trapped air"),
    ("cli.air.small", "note: with {up} up, {n} more high point(s) with a pocket under 0.1 mm high or narrower than the grid ({step} mm), the first near {at}"),
    ("cli.air.usage", "  mold air <part.step|part.solidcraft|part.sc|part.json> [--silicone-up +z|-x|..|X,Y,Z]
           [--fill-up -z|..|X,Y,Z] [--board] [--pressure BAR] [--vacuum MBAR]
           [--format text|json]
      Finds the air that a silicone mold traps, for both pours: the silicone over the master
      (up: --silicone-up, default +z) and the resin or metal into the mold (up: --fill-up,
      default the other way: the mold is turned over). Each pocket has its faces, height and
      volume (RESIN-AIR). --board: the master stands on a board at its lowest point, so no
      silicone comes from under it. --pressure (bar above the atmosphere) adds the size of the
      trapped air when the material sets under pressure. --vacuum (the mbar that are left)
      adds what stays of it after a vacuum over the poured liquid."),
    ("cli.air.vacuum", "--vacuum: the pressure that is left, in mbar: above 0 and no more than 1013.25"),
];
