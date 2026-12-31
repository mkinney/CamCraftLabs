//! Settings of an analysis, with documented defaults (docs/machinability.md).
//! Provenance: our own choices; the limits are rules of thumb, see data/machinability/rules.json.

pub use crate::directions::{
    Rotary, four_axis, label, parse_directions, setups_text, six_axes, top_only,
};
use crate::geom::V;
use crate::text::tr;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// Tool approach directions (unit vectors, pointing from the part towards the tool).
    pub directions: Vec<V>,
    /// Smallest tool radius in practical use, in mm. Smaller inside radii are flagged.
    pub tool_min_radius: f64,
    /// Largest depth to width ratio of a pocket or slot, and depth to diameter of an inside radius.
    pub max_depth_ratio: f64,
    /// Thinnest wall or floor in mm; below it the finding is raised.
    pub min_wall: f64,
    /// Largest wall height to thickness ratio.
    pub max_wall_ratio: f64,
    /// Largest hole depth to diameter ratio for a plain twist drill without pecking.
    pub max_hole_ratio: f64,
    /// Smallest practical drill diameter in mm (MACH-HOLE-SMALL, CamCraftLabs#637); 0 turns the
    /// rule off. The diameter of the smallest tool is the limit when it is smaller.
    #[serde(default = "default_min_drill")]
    pub min_drill: f64,
    /// A flat-bottomed blind hole is offered the fix "make it a through hole" only when the
    /// material under its floor is thinner than this many hole diameters (CamCraftLabs#274).
    #[serde(default = "default_through_floor_ratio")]
    pub max_through_floor_ratio: f64,
    /// Spacing of the surface sample points in mm (finer is slower).
    pub spacing: f64,
    /// When false (default) the faces of the stock block (planar, on the part's bounding box)
    /// need no tool access and do not count towards the setups.
    pub machine_stock_faces: bool,
    /// Stock size X, Y, Z in mm; the part must fit in some orientation.
    pub stock: Option<V>,
    /// Machine travel X, Y, Z in mm; the part must fit in some orientation.
    pub travel: Option<V>,
    /// The picked machine whose spec facts the rating uses (CamCraftLabs#572): an id that
    /// `specs::all` lists. Its travel is the travel, and the travel and spindle speed findings cite
    /// the manual page of each fact. None: the settings above alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    /// Work material, an id of data/machinability/materials.json (default aluminum-6061).
    #[serde(default = "default_material")]
    pub material: String,
    /// The coolant that the machine delivers (default flood); MACH-COOLANT compares it with the
    /// material's need (CamCraftLabs#290).
    #[serde(default)]
    pub coolant: crate::coolant::Coolant,
    /// Least depth of part that a vise must grip, in mm (MACH-THIN-PART, MACH-CLAMP).
    #[serde(default = "default_grip")]
    pub min_grip: f64,
    /// Width of the vise jaws in mm (CamCraftLabs#1084), the size a vise is sold by: the ways to
    /// hold a setup offer a vise only while the gripped faces are no farther apart than this. The
    /// default is 101.6 mm (4 in); a 6 in vise is 152.4 mm.
    #[serde(default = "default_vise_width")]
    pub vise_width: f64,
    /// Threads of the part. A STEP file has no thread data, so the user names them.
    #[serde(default)]
    pub threads: Vec<ThreadSpec>,
    /// The tap drill matches the user confirmed (CamCraftLabs#616), named as
    /// `tapdrills::thread_for` names them (`M5 x 0.8`, `1/4-20`): every hole of that tap drill is
    /// then checked as a thread. A match that is not here is only a proposal and costs nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tapped: Vec<String>,
    /// Threads that the design's hole features name (CamCraftLabs#616): a face of the hole and
    /// the designation. Such a hole is checked as that thread, with no proposal.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hole_threads: Vec<crate::tapped::NamedThread>,
    /// Wall face ids explicitly machined by boring, even at standard drill diameters.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bored_holes: Vec<usize>,
    /// Height of the vise or fixture under the part, in mm (MACH-NEAR-TRAVEL, Z room). None:
    /// the default for the machine's Z travel (`z_default`).
    #[serde(default)]
    pub workholding_height: Option<f64>,
    /// Length of the longest tool with its holder below the spindle, in mm (MACH-NEAR-TRAVEL).
    /// None: the default for the machine's Z travel (`z_default`).
    #[serde(default)]
    pub tool_length: Option<f64>,
    /// Required surface finish of the part, Ra in micrometres (MACH-FINISH, CamCraftLabs#292). A
    /// STEP file carries no finish callouts, so one value is for the whole part; the default is
    /// the standard machined finish, Ra 3.2 (`finish::STANDARD_UM`).
    #[serde(default = "default_finish")]
    pub finish_ra: f64,
    /// The draft angles, in degrees per side, of the stock tapered end mills (MACH-DRAFT,
    /// CamCraftLabs#426): a drafted wall at one of them is cut by that tool from the top.
    #[serde(default = "default_draft_angles")]
    pub draft_angles: Vec<f64>,
    /// How far, in degrees, a draft may be from a stock angle and still be cut by that tool.
    #[serde(default = "default_draft_tolerance")]
    pub draft_tolerance: f64,
    /// The part is hardened after machining (MACH-HARDEN, CamCraftLabs#617); steels only.
    #[serde(default)]
    pub hardened: bool,
    /// Something with square corners goes into the part's pockets (CamCraftLabs#1285): the
    /// advice for a sharp inside corner then has the corner relief first. `Some(false)`: nothing
    /// square does, so the round stays first (CamCraftLabs#1332). None: not told, and the check
    /// looks at the design itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub square_fit: Option<bool>,
    /// Face ids that seal (a gasket or an O-ring lies on them): no corner relief is cut there
    /// (CamCraftLabs#1285).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seal_faces: Vec<usize>,
    /// The machines and tools that are there (ids of `other_ways::OWN`): of the other ways to make
    /// the part (CamCraftLabs#1296), those that they can do come first. Empty: not told.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub own: Vec<String>,
    /// The part is a prototype with little load, so a print can come first (CamCraftLabs#1296).
    #[serde(default)]
    pub prototype: bool,
}

fn default_draft_angles() -> Vec<f64> {
    crate::drafts::STOCK_ANGLES.to_vec()
}

fn default_draft_tolerance() -> f64 {
    crate::drafts::TOLERANCE_DEG
}

fn default_finish() -> f64 {
    crate::finish::STANDARD_UM
}

/// Round planning values, not the size of any vise or tool: no book in the library prints a
/// typical one (docs/decisions/278-near-travel.md). The user sets their own.
pub const DEFAULT_WORKHOLDING: f64 = 100.0;
pub const DEFAULT_TOOL_LENGTH: f64 = 100.0;
/// On a short Z travel the default vise and the default tool each take at most this share of
/// it, so that the two defaults alone never use more than half of Z (a router with 150 mm of Z
/// has no room for a 100 mm vise and a 100 mm tool; decision 278).
pub const DEFAULT_Z_SHARE: f64 = 0.25;

/// The default vise height or tool length on a machine with `z_travel` mm of Z: `full`, but at
/// most `DEFAULT_Z_SHARE` of the travel.
pub fn z_default(full: f64, z_travel: f64) -> f64 {
    full.min(DEFAULT_Z_SHARE * z_travel)
}

/// A length setting in mm: a finite number from 0 up to 10 m.
pub fn length(what: &str, x: f64) -> Result<f64, String> {
    if x.is_finite() && (0.0..=10_000.0).contains(&x) {
        Ok(x)
    } else {
        Err(tr!("set.length", what = what))
    }
}

/// A box size X, Y, Z in mm (the stock or the machine travel): each a finite number above 0 and
/// at most 100 m. A zero or negative travel would make MACH-NEAR-TRAVEL divide by it (#278).
pub fn size(what: &str, v: V) -> Result<V, String> {
    if v.iter()
        .all(|x| x.is_finite() && *x > 0.0 && *x <= 100_000.0)
    {
        Ok(v)
    } else {
        Err(tr!("set.size", what = what))
    }
}

/// One tapped thread: its designation (`M6x1`, `1/4-20 UNC`, `1/8-27 NPT`, `M8x1 LH`), the
/// thread depth in mm and, for a blind hole, the depth of the drilled hole in mm.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThreadSpec {
    pub spec: String,
    pub depth: f64,
    #[serde(default)]
    pub hole_depth: Option<f64>,
}

/// Reads `SPEC:DEPTH` (a through hole) or `SPEC:DEPTH:HOLE_DEPTH` (a blind hole), depths in mm.
pub fn parse_thread(text: &str) -> Result<ThreadSpec, String> {
    let parts: Vec<&str> = text.split(':').map(str::trim).collect();
    let num = |number: &str, id: &'static str| -> Result<f64, String> {
        number
            .parse::<f64>()
            .ok()
            .filter(|x| x.is_finite() && *x > 0.0)
            .ok_or_else(|| tr!(id, text = text))
    };
    match parts.as_slice() {
        [spec, depth] if !spec.is_empty() => Ok(ThreadSpec {
            spec: spec.to_string(),
            depth: num(depth, "set.thread.depth")?,
            hole_depth: None,
        }),
        [spec, depth, hole] if !spec.is_empty() => Ok(ThreadSpec {
            spec: spec.to_string(),
            depth: num(depth, "set.thread.depth")?,
            hole_depth: Some(num(hole, "set.thread.hole_depth")?),
        }),
        _ => Err(tr!("set.thread.form", text = text)),
    }
}

fn default_material() -> String {
    crate::material::DEFAULT.to_string()
}

/// The default vise width in mm: a 4 in vise (docs/machinability.md, the ways to hold).
pub const DEFAULT_VISE_WIDTH: f64 = 101.6;

fn default_vise_width() -> f64 {
    DEFAULT_VISE_WIDTH
}

pub(crate) fn default_grip() -> f64 {
    // At least 1/8 inch (3.2 mm) in the jaws (MIT LEAP machining FAQ); a 3 mm clamping depth
    // (LANG Technik Makro-Grip). See rules.json, MACH-THIN-PART.
    3.0
}

fn default_through_floor_ratio() -> f64 {
    // The example limit of CamCraftLabs#274: a floor of less than 3 x the diameter.
    3.0
}

/// The default smallest practical drill in mm: our own limit (CamCraftLabs#1617), under the about
/// 3 mm of the source of MACH-HOLE-SMALL.
pub const DEFAULT_MIN_DRILL: f64 = 2.5;

fn default_min_drill() -> f64 {
    DEFAULT_MIN_DRILL
}

/// The default smallest tool radius in mm: a 6 mm end mill. Molds and dies use smaller tools;
/// lower the setting for them.
pub const DEFAULT_TOOL_MIN_RADIUS: f64 = 3.0;

impl Default for Settings {
    fn default() -> Self {
        Settings {
            // A 3-axis mill and one setup (CamCraftLabs#261): the tool comes from the top only.
            directions: top_only(),
            // A 6 mm (about 1/4") end mill (CamCraftLabs#261, owner comment 7600927259); was 1.0.
            tool_min_radius: DEFAULT_TOOL_MIN_RADIUS,
            max_depth_ratio: 4.0,
            min_wall: 1.0,
            max_wall_ratio: 12.0,
            // Bralla 2nd ed. pp. 4.47, 4.50 and Machinery's Handbook 29th ed. p. 1064 (CamCraftLabs#190).
            max_hole_ratio: 3.0,
            min_drill: DEFAULT_MIN_DRILL,
            max_through_floor_ratio: default_through_floor_ratio(),
            spacing: 1.0,
            machine_stock_faces: false,
            stock: None,
            travel: None,
            machine: None,
            material: default_material(),
            coolant: crate::coolant::Coolant::default(),
            min_grip: default_grip(),
            vise_width: default_vise_width(),
            threads: Vec::new(),
            tapped: Vec::new(),
            hole_threads: Vec::new(),
            bored_holes: Vec::new(),
            workholding_height: None,
            tool_length: None,
            finish_ra: default_finish(),
            draft_angles: default_draft_angles(),
            draft_tolerance: default_draft_tolerance(),
            hardened: false,
            square_fit: None,
            seal_faces: Vec::new(),
            own: Vec::new(),
            prototype: false,
        }
    }
}
