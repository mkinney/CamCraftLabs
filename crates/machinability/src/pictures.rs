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
    sketch_file!("MACH-CBORE"),
    sketch_file!("MACH-CLAMP"),
    sketch_file!("MACH-CLOSED-FOLD"),
    sketch_file!("MACH-COOLANT"),
    sketch_file!("MACH-DEEP-NARROW"),
    sketch_file!("MACH-SLOT-DEPTH"),
    sketch_file!("MACH-DEEP-RADIUS"),
    sketch_file!("MACH-DRAFT"),
    sketch_file!("MACH-EDGE-CHAMFER"),
    sketch_file!("MACH-EDGE-ROUND"),
    sketch_file!("MACH-FINISH"),
    sketch_file!("MACH-FREEFORM-FINISH"),
    sketch_file!("MACH-HARDEN"),
    sketch_file!("MACH-HOLD"),
    sketch_file!("MACH-HOLE-BORE"),
    sketch_file!("MACH-HOLE-CROSS"),
    sketch_file!("MACH-HOLE-DEEP"),
    sketch_file!("MACH-HOLE-EDGE"),
    sketch_file!("MACH-HOLE-FLAT-BOTTOM"),
    sketch_file!("MACH-HOLE-SIZE"),
    sketch_file!("MACH-HOLE-SLANTED"),
    sketch_file!("MACH-HOLE-SMALL"),
    sketch_file!("MACH-MATERIAL"),
    sketch_file!("MACH-NEAR-TRAVEL"),
    sketch_file!("MACH-ODD-ANGLE"),
    sketch_file!("MACH-SETUPS"),
    sketch_file!("MACH-SHARP-CORNER"),
    sketch_file!("MACH-SHEET-BEND"),
    sketch_file!("MACH-SHEET-HOLE"),
    sketch_file!("MACH-SHEET-PART"),
    sketch_file!("MACH-SMALL-FEATURE"),
    sketch_file!("MACH-SMALL-RADIUS"),
    sketch_file!("MACH-SPINDLE-SPEED"),
    sketch_file!("MACH-STOCK"),
    sketch_file!("MACH-THIN-CYL-WALL"),
    sketch_file!("MACH-THIN-PART"),
    sketch_file!("MACH-THIN-WALL"),
    sketch_file!("MACH-THREAD"),
    sketch_file!("MACH-THREAD-ENGAGE"),
    sketch_file!("MACH-TRAVEL"),
    sketch_file!("MACH-UNDERCUT"),
    sketch_file!("MACH-WASTE"),
];

/// The SVG sketch of a rule, if it has one.
pub fn sketch(rule_id: &str) -> Option<&'static str> {
    SKETCHES
        .iter()
        .find(|(id, _)| *id == rule_id)
        .map(|(_, svg)| *svg)
}

/// One colour of the sketches and the close-up paper, and how it follows the theme
/// (CamCraftLabs#270): the colour as drawn, the CSS variable that replaces it, and its light and
/// dark values. The light value is the drawn one, except where a label drawn in it would fall
/// below 4.5:1 on the white paper (the vermillion #d55e00 is 3.9:1; #b34e00 is 5.2:1).
pub struct PictureColour {
    pub drawn: &'static str,
    pub var: &'static str,
    pub light: &'static str,
    pub dark: &'static str,
}

const fn pc(
    drawn: &'static str,
    var: &'static str,
    light: &'static str,
    dark: &'static str,
) -> PictureColour {
    PictureColour {
        drawn,
        var,
        light,
        dark,
    }
}

/// Every colour that the sketches and the close-up paper use. The dark set swaps light fills for
/// dark ones and dark ink for light ink, so that each label keeps 4.5:1 on the paper in both sets.
pub const PICTURE_COLOURS: &[PictureColour] = &[
    pc("#ffffff", "pic-bg", "#ffffff", "#1f1f1f"),
    pc("#222222", "pic-ink", "#222222", "#e6e6e6"),
    pc("#555555", "pic-line", "#555555", "#aaaaaa"),
    pc("#c8ccd2", "pic-material", "#c8ccd2", "#4a4f57"),
    pc("#8a8f96", "pic-fixture", "#8a8f96", "#6b7078"),
    pc("#e5e7ea", "pic-pale", "#e5e7ea", "#3a3e44"),
    pc("#9cb8de", "pic-tool", "#9cb8de", "#2f4f7f"),
    pc("#2f4f7f", "pic-tool-line", "#2f4f7f", "#9cb8de"),
    pc("#d55e00", "pic-mark", "#b34e00", "#ff9a4d"),
];

/// The variable set of the picture colours, light (`dark` false) or dark: `--pic-bg:#ffffff;...`.
pub fn picture_vars(dark: bool) -> String {
    PICTURE_COLOURS
        .iter()
        .map(|c| format!("--{}:{};", c.var, if dark { c.dark } else { c.light }))
        .collect()
}

/// The rules that map each drawn colour of the pictures under `scope` (a CSS selector of the
/// `<svg>`) to its variable, for fill and stroke. CSS wins over SVG presentation attributes.
pub fn picture_rules(scope: &str) -> String {
    let mut s = String::new();
    for c in PICTURE_COLOURS {
        for attr in ["fill", "stroke"] {
            s.push_str(&format!(
                "{scope} [{attr}=\"{}\"]{{{attr}:var(--{})}}",
                c.drawn, c.var
            ));
        }
    }
    s
}
