//! Settings of an analysis, with documented defaults (docs/machinability.md).
//! Provenance: our own choices; the limits are rules of thumb, see data/machinability/rules.json.

use crate::geom::{V, unit};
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
    /// Spacing of the surface sample points in mm (finer is slower).
    pub spacing: f64,
    /// When false (default) the faces of the stock block (planar, on the part's bounding box)
    /// need no tool access and do not count towards the setups.
    pub machine_stock_faces: bool,
    /// Stock size X, Y, Z in mm; the part must fit in some orientation.
    pub stock: Option<V>,
    /// Machine travel X, Y, Z in mm; the part must fit in some orientation.
    pub travel: Option<V>,
    /// Work material, an id of data/machinability/materials.json (default aluminum-6061).
    #[serde(default = "default_material")]
    pub material: String,
    /// Least depth of part that a vise must grip, in mm (MACH-THIN-PART, MACH-CLAMP).
    #[serde(default = "default_grip")]
    pub min_grip: f64,
    /// Threads of the part. A STEP file has no thread data, so the user names them.
    #[serde(default)]
    pub threads: Vec<ThreadSpec>,
    /// Height of the vise or fixture under the part, in mm (MACH-NEAR-TRAVEL, Z room).
    #[serde(default = "default_workholding")]
    pub workholding_height: f64,
    /// Length of the longest tool with its holder below the spindle, in mm (MACH-NEAR-TRAVEL).
    #[serde(default = "default_tool_length")]
    pub tool_length: f64,
}

/// Round planning values, not the size of any vise or tool: no book in the library prints a
/// typical one (docs/decisions/278-near-travel.md). The user sets their own.
pub const DEFAULT_WORKHOLDING: f64 = 100.0;
pub const DEFAULT_TOOL_LENGTH: f64 = 100.0;

fn default_workholding() -> f64 {
    DEFAULT_WORKHOLDING
}

fn default_tool_length() -> f64 {
    DEFAULT_TOOL_LENGTH
}

/// A length setting in mm: a finite number from 0 up to 10 m.
pub fn length(what: &str, x: f64) -> Result<f64, String> {
    if x.is_finite() && (0.0..=10_000.0).contains(&x) {
        Ok(x)
    } else {
        Err(format!("{what}: give a number from 0 to 10000 mm"))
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
    let num = |t: &str, what: &str| -> Result<f64, String> {
        t.parse::<f64>()
            .ok()
            .filter(|x| x.is_finite() && *x > 0.0)
            .ok_or(format!("thread '{text}': {what} must be a number above 0"))
    };
    match parts.as_slice() {
        [spec, depth] if !spec.is_empty() => Ok(ThreadSpec {
            spec: spec.to_string(),
            depth: num(depth, "the thread depth")?,
            hole_depth: None,
        }),
        [spec, depth, hole] if !spec.is_empty() => Ok(ThreadSpec {
            spec: spec.to_string(),
            depth: num(depth, "the thread depth")?,
            hole_depth: Some(num(hole, "the hole depth")?),
        }),
        _ => Err(format!(
            "thread '{text}': give SPEC:DEPTH or SPEC:DEPTH:HOLE_DEPTH, for example M6x1:12:16"
        )),
    }
}

fn default_material() -> String {
    crate::material::DEFAULT.to_string()
}

fn default_grip() -> f64 {
    // At least 1/8 inch (3.2 mm) in the jaws (MIT LEAP machining FAQ); a 3 mm clamping depth
    // (LANG Technik Makro-Grip). See rules.json, MACH-THIN-PART.
    3.0
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            directions: six_axes(),
            tool_min_radius: 1.0,
            max_depth_ratio: 4.0,
            min_wall: 1.0,
            max_wall_ratio: 12.0,
            // Bralla 2nd ed. pp. 4.47, 4.50 and Machinery's Handbook 29th ed. p. 1064 (CamCraftLabs#190).
            max_hole_ratio: 3.0,
            spacing: 1.0,
            machine_stock_faces: false,
            stock: None,
            travel: None,
            material: default_material(),
            min_grip: default_grip(),
            threads: Vec::new(),
            workholding_height: DEFAULT_WORKHOLDING,
            tool_length: DEFAULT_TOOL_LENGTH,
        }
    }
}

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

/// Reads `6` (the six axis directions), `3axis` (+Z only), `3+2` (the six axes and the
/// twelve 45 degree directions between them) or a list such as `+z,-x,+y`.
pub fn parse_directions(text: &str) -> Result<Vec<V>, String> {
    let t = text.trim().to_ascii_lowercase();
    match t.as_str() {
        "" | "6" | "default" => return Ok(six_axes()),
        "3axis" | "3-axis" => return Ok(vec![[0.0, 0.0, 1.0]]),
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
    for w in t.split(',') {
        let w = w.trim();
        let (sign, axis) = match w.as_bytes() {
            [b'+', a] => (1.0, *a),
            [b'-', a] => (-1.0, *a),
            [a] => (1.0, *a),
            _ => return Err(format!("direction '{w}': use +x, -y, +z ...")),
        };
        let k = match axis {
            b'x' => 0,
            b'y' => 1,
            b'z' => 2,
            _ => return Err(format!("direction '{w}': axis must be x, y or z")),
        };
        let mut d = [0.0; 3];
        d[k] = sign;
        if !out.contains(&d) {
            out.push(d);
        }
    }
    if out.is_empty() {
        return Err("no directions given".into());
    }
    if out.len() > 18 {
        return Err("at most 18 directions".into());
    }
    Ok(out)
}

/// `+Z`, `-X` ... or the three components for a tilted direction.
pub fn label(d: V) -> String {
    for (k, name) in ["X", "Y", "Z"].iter().enumerate() {
        if d[k].abs() > 0.9999 {
            return format!("{}{name}", if d[k] > 0.0 { '+' } else { '-' });
        }
    }
    format!("({:.2}, {:.2}, {:.2})", d[0], d[1], d[2])
}
