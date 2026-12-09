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
