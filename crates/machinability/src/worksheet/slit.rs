//! The slits of the Make it page (CamCraftLabs#1350): two flat upright walls that face each other
//! with nothing but air between them, above and below. Such a slit has no floor and no round corner,
//! so neither the pockets nor the corners say how thin the end mill must be.
//! Provenance: our own geometry with rays through the triangles.

use super::route::ALIGN;
use crate::brep::Brep;
use crate::geom::{Mesh, V, add, dot, scale};

/// A ray starts this far in front of its wall, mm.
const LIFT: f64 = 0.01;

/// How wide the slits along the tool `d` are, mm, the narrowest first. Both walls must be `own`
/// faces. A slit between two round walls is not found.
pub fn find(brep: &Brep, mesh: &Mesh, d: V, own: impl Fn(usize) -> bool) -> Vec<f64> {
    let wall = |id: usize| {
        let face = brep.faces.get(id)?;
        let upright = face.kind == "plane" && dot(face.normal, d).abs() < 1.0 - ALIGN;
        (upright && own(id)).then_some(face)
    };
    let mut out = Vec::new();
    for t in &mesh.tris {
        let Some(from) = wall(t.face) else {
            continue;
        };
        let n = from.normal;
        let middle = scale(add(t.a, add(t.b, t.c)), 1.0 / 3.0);
        let Some((gap, hit)) = mesh.hit(add(middle, scale(n, LIFT)), n) else {
            continue;
        };
        let other = mesh.tris.get(hit).and_then(|t| wall(t.face));
        if !other.is_some_and(|o| dot(o.normal, n) < -ALIGN) {
            continue;
        }
        let wide = gap + LIFT;
        let air = add(middle, scale(n, wide / 2.0));
        if !mesh.blocked(air, d) && !mesh.blocked(air, scale(d, -1.0)) {
            out.push(wide);
        }
    }
    out.sort_by(f64::total_cmp);
    out.dedup_by(|a, b| (*a - *b).abs() < LIFT);
    out
}
