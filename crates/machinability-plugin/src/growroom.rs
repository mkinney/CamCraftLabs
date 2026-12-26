//! Whether the walls beside a small inside radius have room for the larger one (CamCraftLabs#1386):
//! the tab Fix offers no radius that does not fit in its slot. A round of radius r between two
//! walls that turn by the angle a takes r x tan(a / 2) of each wall, measured from the corner that
//! the walls would make; room.rs has the same rule for a corner that is still sharp.
//! Provenance: our own code; plane geometry (the tangent length of a circle between two lines).

use crate::room::{down, short};
use crate::text::tf;
use machinability::brep::{Brep, edge_dir};
use machinability::cyl::{self, CylGroup};
use machinability::geom::{V, cross, dot, unit};
use machinability::holefix::Round;

/// What a round of 1 mm takes of a wall beside the arc `g`.
fn per_mm(g: &CylGroup) -> f64 {
    let half = (g.angle / 2.0).min(std::f64::consts::FRAC_PI_2);
    half.tan()
}

/// Whether the arc `g` ends at the flat wall `f`, along a line of its axis.
fn beside(brep: &Brep, g: &CylGroup, f: usize) -> bool {
    brep.edges.iter().any(|e| {
        e.line
            && e.faces.contains(&f)
            && e.faces.iter().any(|x| g.faces.contains(x))
            && dot(edge_dir(e), g.axis).abs() > 0.999
    })
}

/// The width of the flat wall `f` across the axis.
fn width(brep: &Brep, f: usize, axis: V) -> Option<f64> {
    let face = brep.faces.get(f).filter(|x| x.kind == "plane")?;
    let side = unit(cross(face.normal, axis));
    let w = brep.extent(face, side);
    (side.iter().all(|c| c.is_finite()) && w.is_finite()).then_some(w)
}

/// Why the round `r` cannot grow to its new radius: the tightest wall beside it; `None` when it
/// fits. The fix grows every arc that has the finding's radius (one Fillet feature may round
/// them all), so a wall with such an arc at each end needs the room of both.
pub fn blocked(brep: &Brep, r: &Round) -> Option<String> {
    let arcs: Vec<CylGroup> = cyl::groups(brep)
        .into_iter()
        .filter(|g| !g.is_hole() && (g.radius - r.radius).abs() < 1e-3)
        .collect();
    let mut tightest: Option<(f64, String)> = None;
    for g in arcs
        .iter()
        .filter(|g| g.faces.iter().any(|f| r.faces.contains(f)))
    {
        for f in (0..brep.faces.len()).filter(|&f| beside(brep, g, f)) {
            let Some(flat) = width(brep, f, g.axis) else {
                continue;
            };
            let ends: Vec<&CylGroup> = arcs.iter().filter(|x| beside(brep, x, f)).collect();
            let takes: f64 = ends.iter().map(|x| per_mm(x)).sum();
            // The wall between the corners that its neighbours would make.
            let wall = flat + r.radius * takes;
            let need = r.new_radius * takes;
            let max = wall / takes;
            if wall >= need - 1e-3 || tightest.as_ref().is_some_and(|(m, _)| *m <= max) {
                continue;
            }
            let id = if ends.len() > 1 {
                "corner.wall_two"
            } else {
                "corner.wall"
            };
            let why = tf(
                id,
                &[
                    ("width", &format!("{wall:.2}")),
                    ("radius", &short(r.new_radius)),
                    ("need", &format!("{need:.2}")),
                    ("max", &down(max)),
                ],
            );
            tightest = Some((max, why));
        }
    }
    tightest.map(|(_, why)| why)
}
