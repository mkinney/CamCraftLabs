//! The height of a boss (CamCraftLabs#1112): where it starts and ends along its axis. An end that
//! stands on a plane is the end of the cylinder there; a free end is the top, over a rounded or
//! chamfered edge. The two ends are judged alike, so neither the direction of the cylinder axis in
//! the file nor the order of the edges changes the height.
//! Provenance: our own geometry on the B-rep of machinability's reader.

use crate::bosses::G;
use crate::topo::pair;
use machinability::brep::{Brep, Face};
use machinability::geom::{V, dot, len, scale, sub, unit};

/// The reader's and the mesh's tolerance (mm): how far outside the radius a face that closes the
/// top may lie, and how far from the end of the cylinder the plane that it stands on.
const TOL: f64 = 1e-2;

/// The levels along the axis at which the boss starts and ends, the lower one first. `stands`:
/// the planes it stands on; `joined`: the walls it runs into. Where it stands, that is the end of
/// its cylinder: on a sloped floor the foot of its longer side.
pub(crate) fn span(brep: &Brep, g: &G, stands: &[usize], joined: &[usize]) -> (f64, f64) {
    let (low, high) = closed(brep, g, stands, joined);
    let on = |side: f64| {
        stands
            .iter()
            .filter_map(|id| brep.faces.get(*id))
            .any(|f| ends(g, f, side))
    };
    (
        if on(1.0) { g.t.0 } else { low },
        if on(-1.0) { g.t.1 } else { high },
    )
}

/// True when the plane `f` ends the cylinder at its lower end (`side` 1, the plane looks up the
/// axis) or its upper end (`side` -1). A pin that goes on past a plate does not end there.
fn ends(g: &G, f: &Face, side: f64) -> bool {
    let n = unit(f.normal);
    let lean = dot(n, g.axis);
    let Some(o) = f.origin.filter(|_| lean * side > 0.0) else {
        return false;
    };
    // Where the axis meets the plane, wherever on it the file puts its origin; a leaning plane
    // meets the cylinder up to `slope` below or above that.
    let level = dot(g.origin, g.axis) + dot(sub(o, g.origin), n) / lean;
    let slope = g.radius * (1.0 - lean * lean).max(0.0).sqrt() / lean.abs();
    let end = if side > 0.0 { g.t.0 } else { g.t.1 };
    (level - end).abs() <= slope + TOL
}

/// The extent along the axis of the cylinder and the faces that close it: from face to face over
/// the edges, only faces within the radius, so a wall next to the boss does not raise the top.
fn closed(brep: &Brep, g: &G, stands: &[usize], joined: &[usize]) -> (f64, f64) {
    let off_axis = |p: V| {
        let d = sub(p, g.origin);
        len(sub(d, scale(g.axis, dot(d, g.axis))))
    };
    let closes = |f: &Face| {
        matches!(f.kind.as_str(), "plane" | "torus" | "cone" | "sphere")
            && f.concave != Some(true)
            && !stands.contains(&f.id)
            && !joined.contains(&f.id)
            && f.vertices.iter().all(|v| off_axis(*v) <= g.radius + TOL)
    };
    let mut have = g.faces.clone();
    let mut grown = true;
    while grown {
        grown = false;
        for e in &brep.edges {
            let Some((x, y)) = pair(brep, e) else {
                continue;
            };
            for (cur, next) in [(x, y), (y, x)] {
                if have.contains(&cur.id) && !have.contains(&next.id) && closes(next) {
                    have.push(next.id);
                    grown = true;
                }
            }
        }
    }
    have.iter()
        .filter_map(|id| brep.faces.get(*id))
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, g.axis))
        .fold(g.t, |(lo, hi), t| (lo.min(t), hi.max(t)))
}
