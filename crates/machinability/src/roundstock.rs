//! Round stock (CamCraftLabs#1084): the cylinder that is the outline of the whole part. Its round
//! face is a surface of the stock, like the flat stock faces of a block, so by default no setup of
//! the plan cuts it, and V jaws or a chuck can hold the part by it.
//! Provenance: our own geometry (docs/decisions/1084-hold-ways.md).

use crate::brep::{Brep, Face};
use crate::geom::{V, dot, len, scale, sub, unit};

/// Distances within this (mm) count as the same.
const TOL: f64 = 1e-3;
/// Axes within about 1 degree count as the same direction.
const ALIGN: f64 = 0.9998;

pub struct Round {
    pub axis: V,
    /// A point on the axis.
    pub origin: V,
    pub radius: f64,
    /// Its length along the axis.
    pub length: f64,
    /// The round face; a CAD program may write it as two halves.
    pub faces: Vec<usize>,
}

/// The round stock of the part: the whole part lies inside the cylinder, it goes round about 300
/// degrees or more (as `cyl` reads a hole), and it is at least `grip` long. A boss on a block is
/// none.
pub fn find(brep: &Brep, grip: f64) -> Option<Round> {
    let convex: Vec<&Face> = brep
        .faces
        .iter()
        .filter(|f| f.concave == Some(false) && !f.vertices.is_empty())
        .collect();
    convex.iter().find_map(|f| {
        let (axis, o, radius) = (unit(f.axis?), f.origin?, f.radius?);
        let off = |q: V| {
            let v = sub(q, o);
            len(sub(v, scale(axis, dot(v, axis))))
        };
        let mut all = brep.faces.iter().flat_map(|f| f.vertices.iter());
        if radius <= 0.0 || !all.all(|q| off(*q) <= radius + TOL) {
            return None;
        }
        let same: Vec<&&Face> = convex
            .iter()
            .filter(|g| {
                g.axis.is_some_and(|a| dot(unit(a), axis).abs() > ALIGN)
                    && g.radius.is_some_and(|r| (r - radius).abs() < TOL)
                    && g.origin.is_some_and(|q| off(q) < TOL)
            })
            .collect();
        let (lo, hi) = same
            .iter()
            .flat_map(|g| g.vertices.iter())
            .map(|q| dot(*q, axis))
            .fold((f64::MAX, f64::MIN), |(a, b), t| (a.min(t), b.max(t)));
        let length = hi - lo;
        let area: f64 = same.iter().map(|g| g.area).sum();
        (length >= grip - TOL && area >= 5.2 * radius * length).then(|| Round {
            axis,
            origin: o,
            radius,
            length,
            faces: same.iter().map(|g| g.id).collect(),
        })
    })
}
