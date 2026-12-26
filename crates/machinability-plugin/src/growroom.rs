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

/// How far from a half turn an arc still counts as one, about 1 degree (radians).
const HALF_TURN_SLACK: f64 = 0.02;

/// Whether the arc `g` turns by half a circle or more: the full round end of a slot. Its two walls
/// are parallel and make no corner, so the tangent rule has no answer there (CamCraftLabs#1397).
fn half_turn(g: &CylGroup) -> bool {
    g.angle >= std::f64::consts::PI - HALF_TURN_SLACK
}

/// What a round of 1 mm takes of a wall beside the arc `g`, which is no [`half_turn`].
fn per_mm(g: &CylGroup) -> f64 {
    (g.angle / 2.0).tan()
}

/// Why the full round end of a slot cannot grow: such a slot is twice its radius wide, so the slot
/// itself must be wider.
fn round_end(r: &Round) -> String {
    tf(
        "corner.round_end",
        &[
            ("width", &format!("{:.2}", 2.0 * r.radius)),
            ("radius", &short(r.new_radius)),
            ("need", &format!("{:.2}", 2.0 * r.new_radius)),
        ],
    )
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
/// them all), so a wall with such an arc at each end needs the room of both. The full round end of
/// a slot never has room: the slot must be wider.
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
            // No other wall is tighter: this one has no room for any larger radius.
            if ends.iter().any(|x| half_turn(x)) {
                return Some(round_end(r));
            }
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
