//! Whether a corner's walls are wide enough for its fillet (CamCraftLabs#310, CamCraftLabs#461).
//! The width is measured at the corner, not over the whole face: SolidCraft merges walls that lie
//! in one plane, so the end wall of a T-slot is one T-shaped face, wide at the undercut and narrow
//! at the neck where the corners are.
//! Provenance: our own code; plane geometry (the tangent length of a circle of radius r between
//! two lines that meet at angle a is r / tan(a/2)).

use machinability::brep::{Brep, Edge, edge_dir};
use machinability::fix::Target;
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};

/// A corner the fix cannot round, and why.
#[derive(Debug, Clone, PartialEq)]
pub struct Blocked {
    pub number: usize,
    pub at: V,
    pub why: String,
    /// The wall that is too narrow; `None` when SolidCraft's fillet refused the corner.
    pub wall: Option<Wall>,
}

/// A wall too narrow for the radius.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wall {
    /// Its width at the corner, mm.
    pub width: f64,
    /// The largest radius that fits it, mm.
    pub max_radius: f64,
}

/// A radius or width for a message, at most two decimals, rounded down so that it still fits.
pub fn down(x: f64) -> String {
    let t = format!("{:.2}", (x * 100.0 + 1e-4).floor() / 100.0);
    t.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The fix's radius for a message: at most three decimals (1.3 x 3 mm is 3.9000000000000004).
pub fn short(x: f64) -> String {
    let t = format!("{x:.3}");
    t.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Where along the corner edge the wall is measured; the narrowest place counts.
const PLACES: [f64; 5] = [0.02, 0.25, 0.5, 0.75, 0.98];

/// The wall `f` at the corner edge `e`: its width across from the edge, and the angle of the
/// inside corner at its other side when that one is sharp too (radians, in the void).
fn wall(brep: &Brep, e: &Edge, f: usize) -> Option<(f64, Option<f64>)> {
    let face = brep.faces.get(f).filter(|x| x.kind == "plane")?;
    let along = edge_dir(e);
    let across = unit(cross(face.normal, along));
    if !across.iter().all(|c| c.is_finite()) {
        return None;
    }
    let other = e.faces.iter().find(|o| **o != f);
    let other = other.and_then(|o| brep.faces.get(*o));
    // From an inside corner the wall runs to the side the other wall faces.
    let into = match other.map(|o| dot(o.normal, across)) {
        Some(d) if d > 1e-6 => across,
        Some(d) if d < -1e-6 => scale(across, -1.0),
        _ => return Some((brep.extent(face, across), None)),
    };
    let mut near: Option<(f64, &Edge)> = None;
    for place in PLACES {
        let p = add(e.a, scale(sub(e.b, e.a), place));
        // Only an edge parallel to the corner ends the wall: a sloped floor or top edge starts at
        // the corner and crosses the first or last place close to it.
        for g in brep.edges.iter().filter(|g| {
            g.line
                && g.faces.contains(&f)
                && !std::ptr::eq(*g, e)
                && dot(edge_dir(g), along).abs() > 0.999
        }) {
            let (a, b) = (sub(g.a, p), sub(g.b, p));
            let (wa, wb) = (dot(a, along), dot(b, along));
            if (wa < 0.0) == (wb < 0.0) {
                continue;
            }
            let t = wa / (wa - wb);
            let u = dot(a, into) * (1.0 - t) + dot(b, into) * t;
            if u > 1e-6 && near.is_none_or(|(w, _)| u < w) {
                near = Some((u, g));
            }
        }
    }
    let Some((width, g)) = near else {
        return Some((brep.extent(face, across), None));
    };
    let far = g
        .faces
        .iter()
        .find(|o| **o != f)
        .and_then(|o| brep.faces.get(*o))
        .filter(|o| o.kind == "plane")
        // An inside corner: the wall lies on the side the far face looks to.
        .filter(|o| dot(into, o.normal) < -1e-6)
        .map(|o| std::f64::consts::PI - dot(face.normal, o.normal).clamp(-1.0, 1.0).acos());
    Some((width, far))
}

/// The corners whose walls are too narrow for the radius. A fillet of radius `r` in a square
/// corner takes `r` of each of the corner's two walls, measured across the wall from the corner
/// edge (`r / tan(a/2)` at angle `a`). When the wall ends at another sharp inside corner, a fix of
/// several corners leaves room for a fillet there too; a corner chosen alone may use the whole
/// wall. A curved wall is left to SolidCraft.
pub fn room(brep: &Brep, targets: &[Target], r: f64) -> Vec<Blocked> {
    let mut out = Vec::new();
    for t in targets {
        let Some(edge) = brep.edges.iter().find(|e| {
            e.faces.len() == 2
                && t.faces.iter().all(|f| e.faces.contains(f))
                && len(sub(e.mid, t.at)) < 1e-3
        }) else {
            continue;
        };
        let mut tightest: Option<Blocked> = None;
        for &f in &t.faces {
            let Some((width, far)) = wall(brep, edge, f) else {
                continue;
            };
            let far = far.filter(|_| targets.len() > 1);
            let reach = |angle: f64| 1.0 / (angle / 2.0).tan();
            let per_mm = reach(t.angle) + far.map_or(0.0, reach);
            let need = r * per_mm;
            if width >= need - 1e-6 {
                continue;
            }
            let max_radius = width / per_mm;
            if tightest
                .as_ref()
                .and_then(|b| b.wall)
                .is_some_and(|w| w.max_radius <= max_radius)
            {
                continue;
            }
            let shown = short(r);
            let why = match far {
                None => "corner.wall",
                Some(_) => "corner.wall_two",
            };
            tightest = Some(Blocked {
                number: t.number,
                at: t.at,
                why: crate::text::tf(
                    why,
                    &[
                        ("width", &format!("{width:.2}")),
                        ("radius", &shown),
                        ("need", &format!("{need:.2}")),
                        ("max", &down(max_radius)),
                    ],
                ),
                wall: Some(Wall { width, max_radius }),
            });
        }
        out.extend(tightest);
    }
    out
}
