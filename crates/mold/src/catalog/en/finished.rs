//! The texts of the look at a finished silicone mold (finished.rs, finished_scale.rs,
//! finished_cli.rs; CamCraftLabs#961). Provenance: our own wording.

use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    // `{cavity}`, `{other}`, `{place}` and the `{part}` of `cli.finished.insert` are `place.faces`;
    // `{along}` is `X 1.0200, Y 1.0200, Z 1.0200`; the `{part}` of `finished.scale.place` is a file.
    ("cli.finished.apart", "{file}: this silicone does not lie on the master, so its thickness is not measured"),
    ("cli.finished.insert", "{file}: {gap} mm from the part at its nearest place, from {place} to the master's {part}"),
    ("cli.finished.limits", "The bodies are measured as they are, in the coordinates of their files. No source gives a least thickness for a layer of silicone inside a mother mold, so none is applied. A distance to a round face can be off by up to {touch} mm. The thinnest silicone is the straight distance from the cavity to a face that does not meet the cavity. The silicone under an opening or a parting face is measured straight in from the cavity wall, at the middles of its mesh triangles, so a very small thin place can be missed. A thin lip where a cavity face itself meets the opening is not measured."),
    ("cli.finished.mesh_volume", "    a file gives no volume, so the mesh of a round body was measured: the scale by volume is good to {off} only"),
    ("cli.finished.no_wall", "{file}: behind the cavity there is no other face of the silicone, so its thickness is not measured"),
    ("cli.finished.open", "    it lies on {pct} % of the master's surface; the cavity runs out at {faces}. Each of these must be an opening, a parting face, a spout or a vent. Any other one is a hole in the mold"),
    ("cli.finished.pair", "--part and --shrink go together: the scale of the master needs both"),
    ("cli.finished.scale", "the master is {scale} times the size of the part by volume ({along}); a shrinkage of {pct} % asks for {asked}"),
    ("cli.finished.shrink", "--shrink: a number of per cent from -{most} to {most}; below 0 the material grows"),
    ("cli.finished.shut", "    it lies on {pct} % of the master's surface, and the cavity has no opening"),
    ("cli.finished.thinnest", "{file}: thinnest silicone {gap} mm, from the cavity at {cavity} to {other}"),
    ("cli.finished.to_opening", "    to an opening or parting face: {gap} mm of silicone, straight in from the cavity at {cavity} to {other}"),
    ("cli.finished.unchecked", "    no --silicone was given, so it is not checked whether silicone lies between them"),
    ("cli.finished.usage", "  mold finished --master FILE [--silicone FILE]... [--insert FILE]...
                [--part FILE --shrink PCT] [--format text|json]
      Measures the bodies of a finished silicone mold, each in a file of its own and all in the
      same coordinates: the thinnest silicone of each --silicone, how near each --insert comes to
      the part (RESIN-INSERT), and whether the master is as much larger than --part as the
      shrinkage asks for (RESIN-SCALE). --shrink is the shrinkage of the casting and the silicone
      together, in per cent; below 0 for a material that grows."),
    ("finished.insert.bare", "there is no silicone between this insert and the part"),
    ("finished.insert.limit", "silicone between the insert and the part, however thin"),
    ("finished.insert.master", "Nearest place on the master: {place}."),
    ("finished.insert.measure", "{gap} mm from the part"),
    ("finished.insert.none", "no distance: one body is inside the other"),
    ("finished.insert.touches", "this insert touches the part, cuts into it, or is within {touch} mm of it"),
    ("finished.insert.within", "this insert is inside the part, or the part is inside it"),
    ("finished.no_cavity", "mold finished: no face of the silicone lies on {file}. The mold was made from another master, or the files do not have the same coordinates"),
    ("finished.not_closed", "mold finished: the mesh of {file} is not one closed surface, so nothing can be measured on it. Repair the body and save it again"),
    ("finished.scale.lengths", "the lengths of the master do not fit the shrinkage ({along}); the volume of a round mesh cannot say whether its size is right"),
    ("finished.scale.limit", "{asked} times for a shrinkage of {pct} % of the casting's size, {other} times when it is counted from the mold's size"),
    ("finished.scale.measure", "{scale} times by volume; {along}"),
    ("finished.scale.mesh", "{scale} times by the volume of the meshes, good to {off}; {along}"),
    ("finished.scale.place", "beside {part}"),
    ("finished.scale.uneven", "by volume the master has the right size, but its lengths do not ({along}): it is turned, or scaled by different amounts"),
    ("finished.scale.what", "the master is {scale} times the size of the part, and the shrinkage asks for another scale"),
];
