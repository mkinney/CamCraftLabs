//! Drafted walls (CamCraftLabs#426): a plane wall tilted a few degrees from a tool direction, about
//! one axis, so that it faces that tool. A draft at the angle of a stock tapered end mill is cut by
//! the side of that tool from that direction in the same setup (MACH-DRAFT, a note); any other
//! draft has no such tool and stays MACH-ODD-ANGLE (3D finishing with a ball end mill). The walls of
//! one draft angle and one tool direction are one finding, whatever side they face.
//! Provenance: our own geometry on the B-rep normals (`angles::tilt`); the stock angles are a
//! setting (`Settings::draft_angles`), see docs/decisions/426-drafted-walls.md.

use crate::angles::tilt;
use crate::brep::Brep;
use crate::geom::{V, add, dot, scale};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::{Settings, label};
use findings::Severity;

/// The default angles per side, in degrees, of the stock tapered end mills (`draft_angles`).
pub const STOCK_ANGLES: [f64; 6] = [0.5, 1.0, 1.5, 2.0, 3.0, 5.0];
/// The default tolerance of a match with a stock angle (`draft_tolerance`), in degrees.
pub const TOLERANCE_DEG: f64 = 0.05;
/// The largest draft: a wall tilted further from the tool direction is a sloped face, not a
/// drafted wall (our own bound; the stock list ends at 5 degrees and molded-part drafts are a
/// few degrees). A tilt past it stays MACH-ODD-ANGLE.
pub const MAX_DEG: f64 = 15.0;
/// Two drafts within this many degrees are the same value (the findings print one decimal).
pub const SAME_DEG: f64 = 0.05;

/// The draft of a plane face with unit normal `n`: its angle in degrees from the tool direction
/// it faces, and that direction, when it is one of `directions`. The angle is measured from that
/// tool axis, not from the nearest axis (`Tilt::deg`): a wall also turned a little in plan, less
/// than a compound tilt, has a larger tilt than its draft, and the taper must match the draft.
/// None for a face square to an axis, a compound tilt, a draft past [`MAX_DEG`], or a wall that
/// faces no allowed direction.
pub fn draft_of(n: V, directions: &[V]) -> Option<(f64, V)> {
    if tilt(n)?.compound {
        return None;
    }
    // The axis the normal is nearest (the wall's side) and the one it leans towards (the tool).
    let k = (0..3).max_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs()))?;
    let l = (0..3)
        .filter(|i| *i != k)
        .max_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs()))?;
    let mut d = [0.0; 3];
    d[l] = n[l].signum();
    let deg = dot(n, d).clamp(-1.0, 1.0).asin().to_degrees();
    let allowed = directions.iter().any(|x| dot(*x, d) > 1.0 - 1e-9);
    (allowed && deg <= MAX_DEG).then_some((deg, d))
}

/// The stock angle that a draft of `deg` degrees matches within `tol`, if any.
pub fn stock_angle(deg: f64, angles: &[f64], tol: f64) -> Option<f64> {
    angles
        .iter()
        .copied()
        .filter(|a| a.is_finite())
        .find(|a| (deg - a).abs() <= tol)
}

/// One drafted face: its id, outward normal, centre, draft angle and tool direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    pub id: usize,
    pub normal: V,
    pub centre: V,
    pub deg: f64,
    pub toward: V,
}

/// The drafted walls of one angle and one tool direction: one finding.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub deg: f64,
    /// The stock angle that every face of the group matches, None when none of them matches one.
    pub stock: Option<f64>,
    pub toward: V,
    pub faces: Vec<usize>,
    /// The distinct outward normals: the sides of the part the walls face.
    pub sides: Vec<V>,
    pub at: V,
}

fn same(a: V, b: V) -> bool {
    (0..3).all(|k| (a[k] - b[k]).abs() < 1e-3)
}

/// The drafted faces as groups: the faces of one tool direction that match the same stock angle of
/// `s` (or all match none) and whose angles are within [`SAME_DEG`] of the group's first face are
/// one group, in the order of their first face (CamCraftLabs#426: one finding for the drafted walls
/// of one feature, not one for each side). Each face is matched on its own, before the merge, so
/// a wall past the tolerance never joins a stock tool's group, whatever the face order.
pub fn group(faces: &[Face], s: &Settings) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    let mut sums: Vec<(V, f64)> = Vec::new();
    for f in faces {
        let stock = stock_angle(f.deg, &s.draft_angles, s.draft_tolerance);
        let i = match out.iter().position(|g| {
            same(g.toward, f.toward) && g.stock == stock && (g.deg - f.deg).abs() <= SAME_DEG
        }) {
            Some(i) => i,
            None => {
                out.push(Group {
                    deg: f.deg,
                    stock,
                    toward: f.toward,
                    faces: Vec::new(),
                    sides: Vec::new(),
                    at: f.centre,
                });
                sums.push(([0.0; 3], 0.0));
                out.len() - 1
            }
        };
        if let (Some(g), Some(sum)) = (out.get_mut(i), sums.get_mut(i)) {
            g.faces.push(f.id);
            if !g.sides.iter().any(|n| same(*n, f.normal)) {
                g.sides.push(f.normal);
            }
            *sum = (add(sum.0, f.centre), sum.1 + 1.0);
            g.at = scale(sum.0, 1.0 / sum.1);
        }
    }
    out
}

/// The drafted plane faces of `brep` under the tool directions of `s`.
pub fn faces(brep: &Brep, s: &Settings) -> Vec<Face> {
    brep.faces
        .iter()
        .filter(|f| f.kind == "plane")
        .filter_map(|f| {
            draft_of(f.normal, &s.directions).map(|(deg, toward)| Face {
                id: f.id,
                normal: f.normal,
                centre: brep.centre(f),
                deg,
                toward,
            })
        })
        .collect()
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The stock angles as text: `0.5, 1, 1.5, 2, 3 or 5`.
pub fn angles_text(angles: &[f64]) -> String {
    let t: Vec<String> = angles.iter().map(|a| format!("{a}")).collect();
    match t.split_last() {
        None => "none".into(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} or {last}", rest.join(", ")),
    }
}

/// The finding of one group: MACH-DRAFT at a stock angle, else MACH-ODD-ANGLE.
pub fn finding(rules: &Rules, g: Group, s: &Settings) -> Hit {
    let side = label(g.toward);
    let ids = g
        .faces
        .iter()
        .map(|f| format!("F{f}"))
        .collect::<Vec<_>>()
        .join(", ");
    let count = format!(
        "{}, {}",
        plural(g.sides.len(), "side", "sides"),
        plural(g.faces.len(), "face", "faces")
    );
    let list = angles_text(&s.draft_angles);
    let measured = format!("{:.1} deg per side from the {side} tool axis", g.deg);
    let detail = format!("faces {ids} near {}", p3(g.at));
    let spec = match g.stock {
        Some(a) => HitSpec {
            rule: "MACH-DRAFT",
            severity: Some(Severity::Note),
            what: format!(
                "{:.1} deg, {count}: a tapered end mill of {a} deg per side from the {side}",
                g.deg
            ),
            detail,
            measure: Some((
                measured,
                format!(
                    "a stock tapered end mill: {list} deg per side (within {} deg)",
                    s.draft_tolerance
                ),
            )),
            extra: format!(
                "These walls take a tapered end mill of {a} deg per side, from the {side}, in the setup that cuts the rest of that side."
            ),
            faces: g.faces,
            at: g.at,
        },
        None => HitSpec {
            rule: "MACH-ODD-ANGLE",
            severity: Some(Severity::Note),
            what: format!(
                "drafted walls at {:.1} deg, {count}: no stock tapered end mill has this angle",
                g.deg
            ),
            detail,
            measure: Some((
                measured,
                format!(
                    "square to an axis, or a stock tapered end mill angle: {list} deg per side"
                ),
            )),
            extra: format!(
                "No stock tapered end mill cuts this draft: finish the walls in 3D with a ball end mill from the {side}, or change the draft to a stock taper ({list} deg per side)."
            ),
            faces: g.faces,
            at: g.at,
        },
    };
    hit(rules, spec)
}

/// The drafted walls of `brep` as findings, one for each angle and tool direction.
pub fn check(rules: &Rules, brep: &Brep, s: &Settings) -> Vec<Hit> {
    group(&faces(brep, s), s)
        .into_iter()
        .map(|g| finding(rules, g, s))
        .collect()
}

#[cfg(test)]
#[path = "drafts_tests.rs"]
mod tests;
