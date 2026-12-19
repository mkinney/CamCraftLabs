//! MOLD-SNAP (CamCraftLabs#615): measures a straight snap-fit arm from its picked faces.
//! Provenance: our own code and our own method (docs/decisions/615-snap-fit.md); what L, h and Y
//! mean is from Ticona TDM-1 p. 67, Fig. 9.01.

use crate::hit::face_list;
use machinability::brep::{Brep, Face};
use machinability::geom::{V, add, cross, dot, len, scale, unit};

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
    /// Y: how far the hook stands out past the arm, in the same direction, at its highest.
    pub overlap: f64,
    /// The middle of the arm's side outline (where a picture marks it).
    pub at: V,
    /// The middle of the root: half way across the thickness and the width, at the wall's face.
    pub root: V,
    /// From the root toward the hook.
    pub out: V,
    /// The direction the arm bends in (across its broad faces).
    pub across: V,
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
/// of those faces (Ticona Fig. 9.01 ends L at the hook, not at the free tip). Y is the height of
/// the highest picked point on the hook's side from that face to the tip (a bevel or a radius on
/// the crest leaves a short contact face, and the mating edge still passes the full height). Both broad
/// sides must be level from the root to the contact face: a root radius up to h and a ramp on
/// the hook do not change h, L or Y; a thick root, a step or a taper is refused. An outline that cannot be read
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
    // h: the thinnest gap between a broad face that faces down and one that faces up, over a
    // part of the length that both cover (a groove under the hook does not face the arm's top).
    let broad = faces_across(&faces, across);
    let (down, up): (Vec<&Face>, Vec<&Face>) = broad
        .iter()
        .partition(|f| dot(unit(f.normal), across) < 0.0);
    let body = down
        .iter()
        .flat_map(|d| {
            up.iter()
                .filter(|u| {
                    let a = extent(&finite_vertices(d), along);
                    let b = extent(&finite_vertices(u), along);
                    a.1.min(b.1) - a.0.max(b.0) > tol
                })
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
            "{picked}: no hook found; no picked face across the arm's length stands out past its thickness. The check takes the broadest picked flat faces as the faces the arm bends across, so the arm must be wider than it is thick, and its hook must be in the pick, with a contact face square to the arm"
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
    let way = if hooks[0].0 < root { -1.0 } else { 1.0 };
    let stretch = Stretch {
        across,
        along,
        root,
        way,
        length,
        thickness,
        tol,
    };
    if !(stretch.is_level(&down, below) && stretch.is_level(&up, above)) {
        return Err(format!(
            "{picked}: the arm's thickness is not one value from its root to its hook (a thick root, a step, a taper, or a root radius larger than h {thickness:.2} mm); the check measures a straight arm of constant section, with its two broad faces picked over the whole length"
        ));
    }
    let overlap = points
        .iter()
        .filter(|p| (dot(**p, along) - root) * way >= length - tol)
        .map(|p| dot(*p, across))
        .map(|z| {
            if hooks[0].2 > 0.0 {
                z - above
            } else {
                below - z
            }
        })
        .fold(0.0, f64::max);
    let sum = side
        .iter()
        .fold([0.0; 3], |s, p| [s[0] + p[0], s[1] + p[1], s[2] + p[2]]);
    let width = cross(along, across);
    let (near, far) = extent(&side, width);
    let root_middle = add(
        add(scale(along, root), scale(across, (below + above) / 2.0)),
        scale(width, (near + far) / 2.0),
    );
    Ok(Arm {
        length,
        thickness,
        overlap,
        at: scale(sum, 1.0 / side.len().max(1) as f64),
        root: root_middle,
        out: scale(along, way),
        across,
    })
}

/// The part of the arm from its root to the contact face of its hook.
struct Stretch {
    across: V,
    along: V,
    root: f64,
    /// From the root toward the hook along `along`: +1 or -1.
    way: f64,
    length: f64,
    thickness: f64,
    tol: f64,
}

impl Stretch {
    /// Whether one broad side of the arm (`faces`) is at `level` over the stretch: no point of a
    /// picked face of this side lies at another level there (a shallow taper is not level), and the faces at `level` cover it without a
    /// break. Up to h at each end may be uncovered (a root radius, a corner radius at the hook).
    fn is_level(&self, faces: &[&Face], level: f64) -> bool {
        let mut covered: Vec<(f64, f64)> = Vec::new();
        for f in faces {
            let (a, b) = extent(&finite_vertices(f), self.along);
            let (a, b) = ((a - self.root) * self.way, (b - self.root) * self.way);
            let (from, to) = (a.min(b), a.max(b));
            if to.min(self.length) - from.max(0.0) <= self.tol {
                continue;
            }
            let (low, high) = extent(&finite_vertices(f), self.across);
            if (low - level).abs() > self.tol || (high - level).abs() > self.tol {
                return false;
            }
            covered.push((from, to));
        }
        covered.sort_by(|a, b| a.0.total_cmp(&b.0));
        let Some(&(from, mut to)) = covered.first() else {
            return false;
        };
        if from > self.thickness + self.tol {
            return false;
        }
        for &(a, b) in &covered {
            if a <= to + self.tol {
                to = to.max(b);
            }
        }
        to >= self.length - self.thickness - self.tol
    }
}
