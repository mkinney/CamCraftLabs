//! Whether a corner's walls are wide enough for its fillet (CamCraftLabs#310, CamCraftLabs#461).
//! The width is measured at the corner, not over the whole face: SolidCraft merges walls that lie
//! in one plane, so the end wall of a T-slot is one T-shaped face, wide at the undercut and narrow
//! at the neck where the corners are.
//! Provenance: our own code; plane geometry (the tangent length of a circle of radius r between
//! two lines that meet at angle a is r / tan(a/2)).

use machinability::brep::{Brep, Edge};
use machinability::fix::Target;
use machinability::geom::{V, len, sub};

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

/// The wall `f` at the corner edge `e`: its width across from the edge, and the angle of the
/// inside corner at its other side when that one is sharp too (radians, in the void).
fn wall(brep: &Brep, e: &Edge, f: usize) -> Option<(f64, Option<f64>)> {
    let w = machinability::cornerwall::across(brep, e, f)?;
    Some((w.width, w.far.map(|(angle, _)| angle)))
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
