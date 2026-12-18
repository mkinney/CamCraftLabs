//! MOLD-SNAP (CamCraftLabs#615): the bending strain of a picked straight snap-fit arm as it goes
//! over its hook, `3 x Y x h / (2 x L^2)` (Ticona TDM-1 p. 67), against the short-term strain
//! of its plastic for one assembly, and about 60 % of that for repeated use (Bayer, Part and
//! Mold Design p. 86).
//! Provenance: our own code and our own measure of the arm from its faces; the formula, the
//! limits and their sources are in data/mold/rules.json.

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
    /// Length from the root to the tip.
    pub length: f64,
    /// Thickness at the root, in the direction the arm bends.
    pub thickness: f64,
    /// Overlap of the hook: how far it stands out past the arm, in the same direction.
    pub overlap: f64,
    /// The middle of the arm (where a picture marks it).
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

/// Measures a straight arm from its picked faces. The arm bends across its broadest flat
/// sides: the direction of the plane faces with the most area. Its length runs along the other
/// plane direction in which the faces reach furthest. The half of the arm that stands out
/// further across is the hook end; the thickness is what the other half (the root) measures
/// across, and the overlap is the rest.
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
    let points: Vec<V> = faces
        .iter()
        .flat_map(|f| f.vertices.iter().copied())
        .filter(|p| p.iter().all(|x| x.is_finite()))
        .collect();
    let along = dirs
        .iter()
        .map(|(d, _)| *d)
        .filter(|d| dot(*d, across).abs() < ACROSS)
        .map(|d| (d, extent(&points, d)))
        .max_by(|a, b| (a.1.1 - a.1.0).total_cmp(&(b.1.1 - b.1.0)));
    let Some((along, (lo, hi))) = along else {
        return Err(format!(
            "{picked}: no flat face across the arm's sides; pick its sides, its end and its hook"
        ));
    };
    let length = hi - lo;
    let mid = 0.5 * (lo + hi);
    let half = |root_end: bool| -> Vec<V> {
        points
            .iter()
            .copied()
            .filter(|p| (dot(*p, along) <= mid) == root_end)
            .collect()
    };
    let size = |pts: &[V]| {
        let (a, b) = extent(pts, across);
        if a <= b { b - a } else { 0.0 }
    };
    let (low_half, high_half) = (half(true), half(false));
    let root = if size(&low_half) <= size(&high_half) {
        &low_half
    } else {
        &high_half
    };
    let thickness = size(root);
    let overlap = size(&points) - thickness;
    if !(length.is_finite() && length > 1e-6 && thickness > 1e-6) {
        return Err(format!(
            "{picked}: the faces do not span an arm (length {length:.3} mm, thickness {thickness:.3} mm)"
        ));
    }
    if overlap <= 1e-6 {
        return Err(format!(
            "{picked}: no hook; the arm is as thick at its tip as at its root"
        ));
    }
    let sum = points
        .iter()
        .fold([0.0; 3], |s, p| [s[0] + p[0], s[1] + p[1], s[2] + p[2]]);
    Ok(Arm {
        length,
        thickness,
        overlap,
        at: scale(sum, 1.0 / points.len().max(1) as f64),
    })
}

/// The material id of each strain limit of the table. Only `abs` is a plastic of the part check
/// today; the others are ready for when their rows are added to data/mold/materials.json.
pub const STRAIN_KEYS: [(&str, &str); 5] = [
    ("abs", "strain_abs_pct"),
    ("pc", "strain_pc_pct"),
    ("pc-abs", "strain_pc_abs_pct"),
    ("pa-dry", "strain_pa_dry_pct"),
    ("pa-gf30-dry", "strain_pa_gf30_dry_pct"),
];

/// The strain limits of a plastic in per cent: (one assembly, repeated use), or None when the
/// table has no cited limit for it.
pub fn limits(rules: &Rules, material: &str) -> Result<Option<(f64, f64)>, String> {
    let share = rules.limit(RULE, "repeated_share")?;
    let Some((_, key)) = STRAIN_KEYS.iter().find(|(m, _)| *m == material) else {
        return Ok(None);
    };
    let once = rules.limit(RULE, key)?;
    Ok(Some((once, once * share)))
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
        let limit = match lim {
            Some((once, many)) => format!(
                "at most {once} % for one assembly, {many:.2} % for repeated use ({material})"
            ),
            None => format!("no cited limit for {material}"),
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
                    "arm at faces {}: strain {strain:.2} % ({sizes}), {verdict}",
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
