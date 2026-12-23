//! Settings of an analysis, with documented defaults (docs/machinability.md).
//! Provenance: our own choices; the limits are rules of thumb, see data/machinability/rules.json.

use crate::geom::{V, unit};
use crate::text::{f2, one_or, t, tr};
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
    /// Width of the vise jaws in mm (CamCraftLabs#1084): the ways to hold a setup offer a vise
    /// only while the part spans no more than this along the jaws. The default is 101.6 mm
    /// (4 in); a 6 in vise is 152.4 mm. It is a setting because "fits the vise" depends on it.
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

fn default_grip() -> f64 {
    // At least 1/8 inch (3.2 mm) in the jaws (MIT LEAP machining FAQ); a 3 mm clamping depth
    // (LANG Technik Makro-Grip). See rules.json, MACH-THIN-PART.
    3.0
}

fn default_through_floor_ratio() -> f64 {
    // The example limit of CamCraftLabs#274: a floor of less than 3 x the diameter.
    3.0
}

/// The default smallest practical drill in mm, about 1/8 inch (rules.json, MACH-HOLE-SMALL).
pub const DEFAULT_MIN_DRILL: f64 = 3.0;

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
        }
    }
}

/// 3-axis, one setup: the tool comes from the top (+Z) only. The default.
pub fn top_only() -> Vec<V> {
    vec![[0.0, 0.0, 1.0]]
}

/// 3-axis with the part flipped in the vise: any of the 6 sides, one setup each.
pub fn six_axes() -> Vec<V> {
    vec![
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
    ]
}

/// The rotary axis of a 4-axis indexer: A turns the part around X, B around Y.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rotary {
    A,
    B,
}

/// 4-axis indexing: the directions square to the rotary axis at 45 degree steps, starting from
/// the top (+Z). With `reclamp` the two ends of the rotary axis are added (the part is
/// clamped again to reach them, one more setup each).
pub fn four_axis(axis: Rotary, reclamp: bool) -> Vec<V> {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    // (sin, cos) of 0, 45, ... 315 degrees, exact at the axes.
    let steps = [
        (0.0, 1.0),
        (h, h),
        (1.0, 0.0),
        (h, -h),
        (0.0, -1.0),
        (-h, -h),
        (-1.0, 0.0),
        (-h, h),
    ];
    // A around X turns +Z towards -Y (front); B around Y turns +Z towards +X (right).
    let mut v: Vec<V> = steps
        .iter()
        .map(|&(s, c)| match axis {
            Rotary::A => [0.0, -s, c],
            Rotary::B => [s, 0.0, c],
        })
        .collect();
    if reclamp {
        let k = if axis == Rotary::A { 0 } else { 1 };
        for sign in [1.0, -1.0] {
            let mut d = [0.0; 3];
            d[k] = sign;
            v.push(d);
        }
    }
    v
}

/// The most tool directions of one rating.
const MAX_DIRECTIONS: usize = 18;

/// Reads a choice of tool directions:
/// `top` (also `3axis`, the default: +Z only), `6` (also `flip`: the six sides, several setups),
/// `4axis` (also `4axis-a`; `4axis-b` for a B axis around Y; a `-reclamp` suffix adds the ends of
/// the rotary axis), `3+2` (the six sides and the twelve 45 degree directions between them),
/// or a list such as `+z,-x,+y`.
pub fn parse_directions(text: &str) -> Result<Vec<V>, String> {
    let choice = text.trim().to_ascii_lowercase();
    match choice.as_str() {
        "" | "default" | "top" | "3axis" | "3-axis" => return Ok(top_only()),
        "6" | "flip" | "6sides" => return Ok(six_axes()),
        "4axis" | "4axis-a" => return Ok(four_axis(Rotary::A, false)),
        "4axis-b" => return Ok(four_axis(Rotary::B, false)),
        "4axis-reclamp" | "4axis-a-reclamp" => return Ok(four_axis(Rotary::A, true)),
        "4axis-b-reclamp" => return Ok(four_axis(Rotary::B, true)),
        "3+2" => {
            let mut v = six_axes();
            for (a, b) in [(0, 1), (0, 2), (1, 2)] {
                for sa in [-1.0, 1.0] {
                    for sb in [-1.0, 1.0] {
                        let mut d = [0.0; 3];
                        d[a] = sa;
                        d[b] = sb;
                        v.push(unit(d));
                    }
                }
            }
            return Ok(v);
        }
        _ => {}
    }
    let mut out = Vec::new();
    for w in choice.split(',') {
        let w = w.trim();
        let (sign, axis) = match w.as_bytes() {
            [b'+', a] => (1.0, *a),
            [b'-', a] => (-1.0, *a),
            [a] => (1.0, *a),
            _ => return Err(tr!("set.direction.form", text = w)),
        };
        let k = match axis {
            b'x' => 0,
            b'y' => 1,
            b'z' => 2,
            _ => return Err(tr!("set.direction.axis", text = w)),
        };
        let mut d = [0.0; 3];
        d[k] = sign;
        if !out.contains(&d) {
            out.push(d);
        }
    }
    if out.is_empty() {
        return Err(t("set.direction.none").into());
    }
    if out.len() > MAX_DIRECTIONS {
        return Err(tr!("set.direction.too_many", n = MAX_DIRECTIONS));
    }
    Ok(out)
}

/// The side a direction comes from, in plain words: `top` (+Z), `bottom` (-Z), `front` (-Y),
/// `back` (+Y), `right` (+X), `left` (-X), as the views of the picture. A direction at 45 degrees
/// between two sides joins them (`top-front`); any other gives its three components.
pub fn label(d: V) -> String {
    // Checked in the order Z, Y, X, so that `top-front` reads as people say it.
    let sides = [
        (2, "side.top", "side.bottom"),
        (1, "side.back", "side.front"),
        (0, "side.right", "side.left"),
    ];
    let mut words = Vec::new();
    let mut size = None;
    for (k, plus, minus) in sides {
        if d[k].abs() < 1e-6 {
            continue;
        }
        if size.is_some_and(|m: f64| (m - d[k].abs()).abs() > 1e-6) {
            words.clear();
            break;
        }
        size = Some(d[k].abs());
        words.push(if d[k] > 0.0 { plus } else { minus });
    }
    match words.as_slice() {
        [one] => t(one).into(),
        [a, b] => tr!("side.between", a = t(a), b = t(b)),
        _ => format!("({}, {}, {})", f2(d[0]), f2(d[1]), f2(d[2])),
    }
}

/// The score line's setups text: `1 setup: top`, `2 setups: top, bottom`.
pub fn setups_text(names: &[String]) -> String {
    let n = names.len();
    let id = match n {
        0 => "setups.sides.none",
        _ => one_or(n, "setups.sides.one", "setups.sides.other"),
    };
    tr!(id, n = n, sides = names.join(", "))
}
