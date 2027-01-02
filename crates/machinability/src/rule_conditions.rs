//! The conditions that a fix of the rule table may wait for (rules.rs).
//! Provenance: our own words; each is set by the check that its comment names.

/// The conditions a fix may wait for, and the check that sets each.
/// `through_hole`: holes.rs, a flat-bottomed blind hole whose floor is thin and comes out
/// square on an outside face (CamCraftLabs#274); tapstyle.rs, the same for a tapped blind hole
/// (CamCraftLabs#1288).
/// `hard_edge`, `hard_blind`, `hard_section`: harden.rs, the cause of a MACH-HARDEN finding
/// (CamCraftLabs#617).
/// `sheet_...`: sheet_holes.rs, which of the problems of MACH-SHEET-HOLE the finding is
/// (CamCraftLabs#641).
/// `flat_chamfer`: chamfers.rs, a chamfer that is no countersink (CamCraftLabs#1619).
/// `square_part`: corners.rs, something square goes into the pocket (CamCraftLabs#1285).
pub const CONDITIONS: &[&str] = &[
    THROUGH_HOLE,
    HARD_EDGE,
    HARD_BLIND,
    HARD_SECTION,
    SHEET_SMALL,
    SHEET_SMALL_2T,
    SHEET_CLOSE,
    SHEET_BEND,
    SHEET_TAB,
    SHEET_CORNER,
    SQUARE_PART,
    FLAT_CHAMFER,
];
pub const THROUGH_HOLE: &str = "through_hole";
pub const HARD_EDGE: &str = "hard_edge";
pub const HARD_BLIND: &str = "hard_blind";
pub const HARD_SECTION: &str = "hard_section";
/// A hole smaller than the sheet is thick; `_2t`: than 2 t, in a material whose `pierce_k` is 2.
pub const SHEET_SMALL: &str = "sheet_small_hole";
pub const SHEET_SMALL_2T: &str = "sheet_small_hole_2t";
/// A hole too close to another hole or to a cut edge.
pub const SHEET_CLOSE: &str = "sheet_close_hole";
/// A hole too close to a bend.
pub const SHEET_BEND: &str = "sheet_hole_at_bend";
/// A tab or web that is too narrow.
pub const SHEET_TAB: &str = "sheet_narrow_tab";
/// A corner of the blank with too small a radius.
pub const SHEET_CORNER: &str = "sheet_sharp_corner";
/// A square part goes into the pocket, or may (squarefit.rs).
pub const SQUARE_PART: &str = "square_part";
/// A chamfer along an edge, which lies flat to the tool when the part is tilted.
pub const FLAT_CHAMFER: &str = "flat_chamfer";
