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

/// The plane faces of the pick that lie across one direction (their normal is along it).
fn faces_across<'a>(faces: &[&'a Face], d: V) -> Vec<&'a Face> {
    faces
        .iter()
        .copied()
        .filter(|f| {
            f.kind == "plane" && len(f.normal) > 1e-9 && dot(unit(f.normal), d).abs() > SAME
        })
        .collect()
}

/// Which way the outward normal of a plane face points along a direction: +1 or -1.
fn face_way(f: &Face, d: V) -> f64 {
    if dot(f.normal, d) < 0.0 { -1.0 } else { 1.0 }
}

/// The position of a plane face along a direction (the mean of its vertices).
fn offset(f: &Face, d: V) -> f64 {
    let v = finite_vertices(f);
    v.iter().map(|p| dot(*p, d)).sum::<f64>() / v.len().max(1) as f64
}

/// Measures a straight arm from its picked faces. The arm bends across its broadest flat
/// sides: the direction of the plane faces with the most area (its two broad faces). Its length
/// runs along the other plane direction in which the faces reach furthest. The outline is the
/// plane faces across both of those directions (the side faces), so that a broad face that goes
/// on into the wall does not make the arm longer.
///
/// h is the gap between a pair of broad faces that face away from each other (the thinnest
/// pair: the arm, not the hook's top). The hook is a picked face across the length whose range
/// across the arm lies fully outside the arm (the contact face, a step): its height is Y. The
/// root is the end of the outline that is further from the hook; L runs from there to the nearest
/// of those faces (Ticona Fig. 9.01 ends L at the hook, not at the free tip). A root fillet, a
/// ramp on the hook or a thicker root do not change h, L or Y. An outline that cannot be read
/// this way (no pair, no hook, hooks on both sides, a hook in the middle of the outline) is
/// refused with its reason.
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
    // h: the thinnest gap between a broad face that faces down and one that faces up.
    let broad = faces_across(&faces, across);
    let (down, up): (Vec<&Face>, Vec<&Face>) = broad
        .iter()
        .partition(|f| dot(unit(f.normal), across) < 0.0);
    let body = down
        .iter()
        .flat_map(|d| {
            up.iter()
                .map(move |u| (offset(d, across), offset(u, across)))
        })
        .filter(|(a, b)| b - a > 1e-6)
        .min_by(|x, y| (x.1 - x.0).total_cmp(&(y.1 - y.0)));
    let Some((below, above)) = body else {
        return Err(format!(
            "{picked}: no pair of broad faces that face away from each other, so no arm thickness; pick the arm's two broad faces (with outward normals)"
        ));
    };
    let thickness = above - below;
    if hi - lo <= 1e-6 {
        return Err(format!(
            "{picked}: the faces do not span an arm (length {:.3} mm, thickness {thickness:.3} mm)",
            hi - lo
        ));
    }
    // The hook: picked faces across the length that stand fully outside the arm's thickness.
    // Each is (position along the length, how far it stands out, side: +1 up, -1 down, which
    // way its outward normal points along the length: +1 or -1).
    let mut hooks: Vec<(f64, f64, f64, f64)> = Vec::new();
    for f in faces_across(&faces, along) {
        let (c0, c1) = extent(&finite_vertices(f), across);
        if c0 >= above - tol && c1 - above > tol {
            hooks.push((offset(f, along), c1 - above, 1.0, face_way(f, along)));
        } else if c1 <= below + tol && below - c0 > tol {
            hooks.push((offset(f, along), below - c0, -1.0, face_way(f, along)));
        }
    }
    if hooks.is_empty() {
        return Err(format!(
            "{picked}: no hook found; no picked face across the arm's length stands out past its thickness. The check takes the broadest picked flat faces as the faces the arm bends across, so the arm must be wider than it is thick, and its hook must be in the pick"
        ));
    }
    if hooks.iter().any(|h| h.2 != hooks[0].2) {
        return Err(format!(
            "{picked}: hooks stand out on both sides of the arm; pick one arm with one hook"
        ));
    }
    // The contact face looks toward the root (the catch faces the wall), so the root is the end
    // of the outline that the hook faces. If its faces look both ways (a bump), the root is the
    // end that is further from them.
    let root = if hooks.iter().all(|h| h.3 == hooks[0].3) {
        if hooks[0].3 < 0.0 { lo } else { hi }
    } else {
        let mean = hooks.iter().map(|h| h.0).sum::<f64>() / hooks.len() as f64;
        let gap = (mean - lo) - (hi - mean);
        if gap > tol {
            lo
        } else if gap < -tol {
            hi
        } else {
            return Err(format!(
                "{picked}: the hook is in the middle of the outline, so the root end is not clear"
            ));
        }
    };
    let length = hooks
        .iter()
        .map(|h| (h.0 - root).abs())
        .fold(f64::INFINITY, f64::min);
    if !(length.is_finite() && length > 1e-6) {
        return Err(format!(
            "{picked}: the hook starts at the root, so there is no arm length (L {length:.3} mm)"
        ));
    }
    let overlap = hooks.iter().map(|h| h.1).fold(0.0, f64::max);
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
