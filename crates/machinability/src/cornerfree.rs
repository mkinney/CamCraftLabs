//! Whether a sharp inside corner is free along its whole line, from its middle out of the part: what an EDM
//! wire or an electrode needs (outlook.rs, CamCraftLabs#1644). A look beside the corner misses a ledge that is
//! thinner than the distance of the look; here each face is measured at the line itself, so the width of a
//! ledge does not matter.
//! Provenance: our own plane geometry; the clipping of a polygon by one half plane after the other is
//! Sutherland and Hodgman's published method (1974).

use crate::brep::{Brep, Edge, edge_dir, edge_len};
use crate::cornergeo;
use crate::geom::{Mesh, V, dot, scale, sub, unit};

/// Nearer to a wall than this, in mm, a face lies in the wall: the rounding of a file, far below any ledge.
const IN_WALL: f64 = 1e-6;
/// So far from both walls, in mm, the line has to be free of each face.
const ROOM: f64 = 0.05;
/// The mesh of a curved face may lie so far off the face, in mm: the coarser of the two readers
/// (machinability-web `step::DEFLECTION`).
const MESH: f64 = 0.1;

/// Whether the corner of `e` is proven free from its middle out of the part, along its direction (`b` on) and
/// against it: no face has a point in the open between the two walls, right at the line. False is "not proven".
pub(crate) fn free(brep: &Brep, mesh: &Mesh, e: &Edge) -> [bool; 2] {
    let Some(walls) = cornergeo::walls(brep, e) else {
        return [false; 2];
    };
    let d = edge_dir(e);
    // Square to the line, so that a point of a wall is at 0 however far along it lies.
    let [na, nb] = walls.map(|w| unit(sub(w.normal, scale(d, dot(w.normal, d)))));
    let mut free = [true; 2];
    for t in &mesh.tris {
        let kind = brep.faces.get(t.face).map_or("", |f| f.kind.as_str());
        let is_own = e.faces.contains(&t.face);
        // The line lies in its own walls. A flat or a round one goes on as it is at the line; any other one is
        // known only as far as the edge goes.
        if is_own && ["plane", "cylinder"].contains(&kind) {
            continue;
        }
        let from = if is_own { edge_len(e) / 2.0 } else { 0.0 } + IN_WALL;
        let room = if kind == "plane" { ROOM } else { ROOM + MESH };
        let at = [t.a, t.b, t.c].map(|p| {
            let p = sub(p, e.mid);
            [dot(p, na), dot(p, nb), dot(p, d)]
        });
        for (free, sign) in free.iter_mut().zip([1.0, -1.0]) {
            *free = *free && !is_in(at, room, from, sign);
        }
    }
    free
}

/// Whether a part of the triangle `at` (its distances from the two walls, and along the line from the middle)
/// is in the open beside the line: off both walls, within `room` of both, and past `from` on the side `sign`.
fn is_in(at: [V; 3], room: f64, from: f64, sign: f64) -> bool {
    let limits: [&dyn Fn(&V) -> f64; 5] = [
        &|p| p[0] - IN_WALL,
        &|p| p[1] - IN_WALL,
        &|p| room - p[0],
        &|p| room - p[1],
        &|p| sign * p[2] - from,
    ];
    // Most faces are far away.
    if limits.iter().any(|f| at.iter().all(|p| f(p) < 0.0)) {
        return false;
    }
    let mut left = at.to_vec();
    for f in limits {
        let mut next = Vec::with_capacity(left.len() + 1);
        for (i, p) in left.iter().enumerate() {
            let q = left[(i + 1) % left.len()];
            let (here, there) = (f(p), f(&q));
            if here >= 0.0 {
                next.push(*p);
            }
            if (here >= 0.0) != (there >= 0.0) {
                let k = here / (here - there);
                next.push([0, 1, 2].map(|j| p[j] + (q[j] - p[j]) * k));
            }
        }
        left = next;
    }
    !left.is_empty()
}
