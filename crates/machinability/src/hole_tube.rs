//! The bore of a tube, whose wall MACH-THIN-CYL-WALL tells, and the places where the wall beside it
//! is thinner than that finding says: the bore is off the middle, or a flat side is nearer
//! (MACH-HOLE-EDGE, CamCraftLabs#1618). Provenance: our own geometry (the difference of two radii).

use crate::brep::Brep;
use crate::geom::{len, unit};
use crate::hole_stack::Stack;
use crate::rules::Hit;
use crate::settings::Settings;
use crate::text::tr;

/// The round outside and the bore have one axis when they are this near (mm).
const ONE_AXIS: f64 = 1e-3;
/// The finding of the tube reads the wall from the mesh: it can be this much off (mm).
const READ: f64 = 0.02;

/// The wall that a finding of MACH-THIN-CYL-WALL with these faces tells for the hole: a wall under
/// this one is not told yet. `None` when the hole is in no such finding.
pub(crate) fn told(brep: &Brep, h: &Stack, tubes: &[Vec<usize>]) -> Option<f64> {
    let mine = tubes
        .iter()
        .filter(|t| t.iter().any(|f| h.faces.contains(f)));
    let walls = mine.map(|t| {
        let faces = t.iter().filter_map(|f| brep.faces.get(*f));
        let outside = faces.filter(|f| f.kind == "cylinder" && f.concave == Some(false));
        let wall = outside.filter_map(|f| {
            let level = f
                .axis
                .is_some_and(|a| len(crate::geom::cross(unit(a), h.axis)) < 1e-4);
            let one_axis = level && f.origin.is_some_and(|o| len(h.across(o)) < ONE_AXIS);
            let bore = h
                .groups
                .iter()
                .find(|g| t.iter().any(|x| g.faces.contains(x)))?;
            one_axis.then_some(f.radius? - bore.radius - READ)
        });
        // Off the middle it tells a middle value: each thin wall is news.
        wall.fold(f64::MAX, f64::min)
    });
    walls.reduce(f64::min)
}

/// A finding of a thin tube wall that a finding of a hole tells with the least value: the same bore
/// and the same round outside. One that says how tall the wall is stays.
pub(crate) fn told_better(tube: &Hit, edges: &[Hit], s: &Settings) -> bool {
    let thin = tr!("limit.mm", limit = s.min_wall);
    tube.finding.why.limit.as_deref() == Some(thin.as_str())
        && edges.iter().any(|e| {
            let shared = e.faces.iter().filter(|f| tube.faces.contains(f));
            e.faces.len() > 1 && shared.count() == e.faces.len()
        })
}
