//! One explanatory sketch for each rule (CamCraftLabs#269): data/machinability/pictures/<rule>.svg,
//! built into the program so that the pages stay single files with no outside request.
//! Provenance: our own drawings, made from scratch for this project; no image of a book, web page
//! or vendor.

macro_rules! sketch_file {
    ($id:literal) => {
        (
            $id,
            include_str!(concat!(
                "../../../data/machinability/pictures/",
                $id,
                ".svg"
            )),
        )
    };
}

/// The sketch of each rule id of data/machinability/rules.json.
pub const SKETCHES: &[(&str, &str)] = &[
    sketch_file!("MACH-CLAMP"),
    sketch_file!("MACH-DEEP-NARROW"),
    sketch_file!("MACH-DEEP-RADIUS"),
    sketch_file!("MACH-HOLE-DEEP"),
    sketch_file!("MACH-HOLE-FLAT-BOTTOM"),
    sketch_file!("MACH-HOLE-SIZE"),
    sketch_file!("MACH-HOLE-SLANTED"),
    sketch_file!("MACH-MATERIAL"),
    sketch_file!("MACH-NEAR-TRAVEL"),
    sketch_file!("MACH-ODD-ANGLE"),
    sketch_file!("MACH-SETUPS"),
    sketch_file!("MACH-SHARP-CORNER"),
    sketch_file!("MACH-SMALL-FEATURE"),
    sketch_file!("MACH-SMALL-RADIUS"),
    sketch_file!("MACH-STOCK"),
    sketch_file!("MACH-THIN-CYL-WALL"),
    sketch_file!("MACH-THIN-PART"),
    sketch_file!("MACH-THIN-WALL"),
    sketch_file!("MACH-THREAD"),
    sketch_file!("MACH-TRAVEL"),
    sketch_file!("MACH-UNDERCUT"),
];

/// The SVG sketch of a rule, if it has one.
pub fn sketch(rule_id: &str) -> Option<&'static str> {
    SKETCHES
        .iter()
        .find(|(id, _)| *id == rule_id)
        .map(|(_, svg)| *svg)
}
