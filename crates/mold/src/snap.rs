//! MOLD-SNAP (CamCraftLabs#615): the bending strain of a picked straight snap-fit arm as it goes
//! over its hook, `3 x Y x h / (2 x L^2)` (Ticona TDM-1 p. 67, Fig. 9.01), against the short-term
//! strain of its plastic for one assembly, and about 60 % of that for repeated use (Bayer, Part
//! and Mold Design p. 86, Table 4-1).
//! Provenance: our own code and our own measure of the arm from its faces; the formula, the
//! limits and their sources are in data/mold/rules.json; the method is in
//! docs/decisions/615-snap-fit.md.

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use findings::Severity;
use machinability::brep::{Brep, Face};
use machinability::geom::{V, dot, len, scale, unit};

const RULE: &str = "MOLD-SNAP";
/// Two plane normals within this cosine are one direction (about 0.8 degree).
const SAME: f64 = 0.9999;
/// A normal within this cosine of zero is across another (about 0.06 degree).
const ACROSS: f64 = 1e-3;

/// What the check measured on one arm, in mm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arm {
    /// L: the length from the root to where the hook starts (not to the free tip).
    pub length: f64,
    /// h: the thickness at the root, in the direction the arm bends.
    pub thickness: f64,
    /// Y: how far the hook stands out past the arm, in the same direction.
    pub overlap: f64,
    /// The middle of the arm's side outline (where a picture marks it).
    pub at: V,
}

impl Arm {
    /// The bending strain of a straight arm, in per cent.
    pub fn strain_pct(&self) -> f64 {
        100.0 * 3.0 * self.overlap * self.thickness / (2.0 * self.length * self.length)
    }
}

fn face(brep: &Brep, id: usize) -> Result<&Face, String> {
    brep.faces
        .iter()
        .find(|f| f.id == id)
        .ok_or(format!("snap arm: the part has no face F{id}"))
}

fn extent(points: &[V], d: V) -> (f64, f64) {
    points
        .iter()
        .map(|p| dot(*p, d))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
            (lo.min(x), hi.max(x))
        })
}

fn finite_vertices(f: &Face) -> Vec<V> {
    f.vertices
        .iter()
        .copied()
        .filter(|p| p.iter().all(|x| x.is_finite()))
        .collect()
}

/// The size of a (low, high) range, 0 when it is empty.
fn size((a, b): (f64, f64)) -> f64 {
    if a <= b { b - a } else { 0.0 }
}

/// Measures a straight arm from its picked faces. The arm bends across its broadest flat
/// sides: the direction of the plane faces with the most area (its two broad faces). Its length
/// runs along the other plane direction in which the faces reach furthest. L, h and Y are taken
/// from the side faces only (the plane faces across both of those directions), so that a broad
/// face that goes on into the wall does not make the arm longer. On the side outline: the root is
/// the end of the arm where it is thinner and h is its thickness there; the hook is where the
/// outline stands out past that thickness. L runs from the root to the first point of the hook
/// (the root edge of its contact face), not to the free tip (Ticona Fig. 9.01 ends L at the
/// hook); Y is how far the hook stands out.
pub fn measure(brep: &Brep, ids: &[usize]) -> Result<Arm, String> {
    let picked = format!("snap arm {}", face_list(ids));
    if ids.is_empty() {
        return Err("snap arm: pick the faces of the arm".into());
    }
    let faces = ids
        .iter()
        .map(|id| face(brep, *id))
        .collect::<Result<Vec<_>, _>>()?;
    // The plane directions of the picked faces, with their total area.
    let mut dirs: Vec<(V, f64)> = Vec::new();
    for f in faces.iter().filter(|f| f.kind == "plane") {
        if !(len(f.normal) > 1e-9 && f.area.is_finite() && f.area > 0.0) {
            continue;
        }
        let n = unit(f.normal);
        match dirs.iter_mut().find(|(d, _)| dot(*d, n).abs() > SAME) {
            Some((_, a)) => *a += f.area,
            None => dirs.push((n, f.area)),
        }
    }
    let across = dirs
        .iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(d, _)| *d)
        .ok_or(format!("{picked}: no flat side; pick the arm's flat faces"))?;
    let points: Vec<V> = faces.iter().flat_map(|f| finite_vertices(f)).collect();
    let along = dirs
        .iter()
        .map(|(d, _)| *d)
        .filter(|d| dot(*d, across).abs() < ACROSS)
        .map(|d| (d, extent(&points, d)))
        .max_by(|a, b| (a.1.1 - a.1.0).total_cmp(&(b.1.1 - b.1.0)));
    let Some((along, _)) = along else {
        return Err(format!(
            "{picked}: no flat face across the arm's sides; pick its sides, its end and its hook"
        ));
    };
    // The side outline: the plane faces that lie across both the bend and the length.
    let side: Vec<V> = faces
        .iter()
        .filter(|f| {
            f.kind == "plane"
                && len(f.normal) > 1e-9
                && dot(unit(f.normal), across).abs() < ACROSS
                && dot(unit(f.normal), along).abs() < ACROSS
        })
        .flat_map(|f| finite_vertices(f))
        .collect();
    if side.is_empty() {
        return Err(format!(
            "{picked}: no side face; pick the two faces on the sides of the arm (across its width). The check takes the broadest picked flat faces as the faces the arm bends across, so pick the arm's two broad faces too"
        ));
    }
    let (lo, hi) = extent(&side, along);
    let tol = 1e-6 + 1e-4 * (hi - lo);
    // The range across the arm at one end of its length.
    let at_end = |end: f64| -> (f64, f64) {
        let pts: Vec<V> = side
            .iter()
            .copied()
            .filter(|p| (dot(*p, along) - end).abs() <= tol)
            .collect();
        extent(&pts, across)
    };
    let (low_end, high_end) = (at_end(lo), at_end(hi));
    // The root is the end where the arm is thinner; the other end carries the hook.
    let (root, root_at, sign) = if size(low_end) <= size(high_end) {
        (low_end, lo, 1.0)
    } else {
        (high_end, hi, -1.0)
    };
    let thickness = size(root);
    let overlap = size(extent(&side, across)) - thickness;
    if !(hi - lo > 1e-6 && thickness > 1e-6) {
        return Err(format!(
            "{picked}: the faces do not span an arm (length {:.3} mm, thickness {thickness:.3} mm)",
            hi - lo
        ));
    }
    if overlap <= 1e-6 {
        return Err(format!(
            "{picked}: no hook found; the side faces are as thick at one end as at the other. The check takes the broadest picked flat faces as the faces the arm bends across, so the arm must be wider than it is thick, and its hook must be in the pick"
        ));
    }
    // L: from the root to the first point of the side outline that stands out past the root.
    let length = side
        .iter()
        .filter(|p| {
            let c = dot(**p, across);
            c > root.1 + tol || c < root.0 - tol
        })
        .map(|p| sign * (dot(*p, along) - root_at))
        .fold(f64::INFINITY, f64::min);
    if !(length.is_finite() && length > 1e-6) {
        return Err(format!(
            "{picked}: the hook starts at the root, so there is no arm length (L {length:.3} mm)"
        ));
    }
    let sum = side
        .iter()
        .fold([0.0; 3], |s, p| [s[0] + p[0], s[1] + p[1], s[2] + p[2]]);
    Ok(Arm {
        length,
        thickness,
        overlap,
        at: scale(sum, 1.0 / side.len().max(1) as f64),
    })
}

/// The strain limit of each plastic of data/mold/materials.json that has a row in Bayer Table
/// 4-1 (p. 86): (material id, key in rules.json, the table row used). The table has one `PA` row
/// (not PA6 against PA66) and one row for PA with 30 % glass; the glass share of the `-gf`
/// plastics is not in materials.json, so they take that row, dry (the conditioned value is
/// higher). PC/ABS has a row in the table and no plastic here yet.
pub const STRAIN_KEYS: [(&str, &str, &str); 6] = [
    ("abs", "strain_abs_pct", "ABS"),
    ("pc", "strain_pc_pct", "PC"),
    ("pa6", "strain_pa_dry_pct", "PA, dry"),
    ("pa66", "strain_pa_dry_pct", "PA, dry"),
    (
        "pa6-gf",
        "strain_pa_gf30_dry_pct",
        "PA with 30 % glass, dry",
    ),
    (
        "pa66-gf",
        "strain_pa_gf30_dry_pct",
        "PA with 30 % glass, dry",
    ),
];

/// The strain limits of a plastic in per cent: (one assembly, repeated use), or None when the
/// table has no cited limit for it.
pub fn limits(rules: &Rules, material: &str) -> Result<Option<(f64, f64)>, String> {
    let share = rules.limit(RULE, "repeated_share")?;
    let Some((_, key, _)) = STRAIN_KEYS.iter().find(|(m, _, _)| *m == material) else {
        return Ok(None);
    };
    let once = rules.limit(RULE, key)?;
    Ok(Some((once, once * share)))
}

/// The row of Bayer Table 4-1 that a plastic takes its limit from.
fn row_of(material: &str) -> Option<&'static str> {
    STRAIN_KEYS
        .iter()
        .find(|(m, _, _)| *m == material)
        .map(|(_, _, row)| *row)
}

/// The severity and the words of one arm's strain against the limits.
pub fn judge(strain: f64, lim: Option<(f64, f64)>) -> (Severity, &'static str) {
    match lim {
        None => (Severity::Note, "no strain limit is known for this plastic"),
        Some((once, _)) if strain > once + 1e-9 => {
            (Severity::WillFail, "breaks at the first assembly")
        }
        Some((_, many)) if strain > many + 1e-9 => (
            Severity::Note,
            "for one assembly only, not for repeated use",
        ),
        Some(_) => (Severity::Note, "for one assembly and for repeated use"),
    }
}

/// MOLD-SNAP for each picked arm (`arms`: the face ids of each arm) in `material`.
pub fn check(
    rules: &Rules,
    brep: &Brep,
    arms: &[Vec<usize>],
    material: &str,
) -> Result<Vec<Hit>, String> {
    let lim = limits(rules, material)?;
    let mut out = Vec::new();
    for ids in arms {
        let arm = measure(brep, ids)?;
        let strain = arm.strain_pct();
        if !strain.is_finite() {
            return Err(format!("snap arm {}: no strain", face_list(ids)));
        }
        let (severity, verdict) = judge(strain, lim);
        let sizes = format!(
            "L {:.1} mm, h {:.2} mm, Y {:.2} mm",
            arm.length, arm.thickness, arm.overlap
        );
        let row = row_of(material).unwrap_or(material);
        let limit = match lim {
            Some((once, many)) => format!(
                "at most {once} % for one assembly, {many:.2} % for repeated use ({material}, as {row})"
            ),
            None => format!("no cited limit for {material}"),
        };
        // The limit is in `what` too: the plugin panel shows `what`, not `why.limit`.
        let in_what = match lim {
            Some((once, many)) => format!(
                "; limit {once} % for one assembly, {many:.2} % for repeated use ({material}, as {row})"
            ),
            None => String::new(),
        };
        let extra = match lim {
            Some(_) => {
                format!("A straight arm ({sizes}) bends {strain:.2} % over its hook: {verdict}.")
            }
            None => format!(
                "A straight arm ({sizes}) bends {strain:.2} % over its hook; {verdict}, so the check does not guess one."
            ),
        };
        out.push(hit(
            rules,
            HitSpec {
                rule: RULE,
                severity: Some(severity),
                what: format!(
                    "arm at faces {}: strain {strain:.2} % ({sizes}{in_what}), {verdict}",
                    face_list(ids)
                ),
                detail: format!("faces {} near {}", face_list(ids), p3(arm.at)),
                measure: Some((format!("strain {strain:.2} % ({sizes})"), limit)),
                extra,
                first_fix: None,
                faces: ids.clone(),
                at: arm.at,
            },
        ));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "snap_tests.rs"]
mod tests;
