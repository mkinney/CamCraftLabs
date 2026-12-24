//! The exact surface of a rounded end that is tangent to an outside cylinder (CamCraftLabs#1169).
//!
//! The mesh of such a rounding leans against the way out along the rim by its chord, by up to about
//! 17 degrees, and the mesh alone does not tell that from a small real hook. The surface does: when
//! the rounding is a torus tangent to the cylinder all along a circle round the cylinder's axis,
//! that circle, the cylinder and the radius of the tube give the whole torus, and so its true
//! normal at every triangle, which [`crate::release`] asks for the lean along the pull at hand.
//!
//! Tangency is tested, not assumed: the reader's exact normals of the two faces on their shared
//! edge must both point straight away from the axis ([`Edge::normals`]). A bead that stands out
//! past the cylinder meets it at an angle, and a file without those normals proves nothing; both
//! are left to the mesh tests.
//! Provenance: our own geometry; a torus as in ISO 10303-42 (toroidal_surface).

use crate::undercut::ALONG;
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{Tri, V, add, cross, dot, len, scale, sub, unit};

/// Two points or lengths this close or closer are the same (mm; the scale of the points in a file).
const SAME: f64 = 1e-4;

/// The torus of a rounding, from the circle where it touches its cylinder.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Round {
    /// The cylinder's axis, and the point of it at the height of the touching circle.
    axis: V,
    centre: V,
    /// The radius of the circle that the middle of the tube runs on.
    ring: f64,
}

/// `p` seen from `centre`: how far along `axis`, and the part square to it.
fn split(p: V, centre: V, axis: V) -> (f64, V) {
    let d = sub(p, centre);
    let along = dot(d, axis);
    (along, sub(d, scale(axis, along)))
}

impl Round {
    /// The torus `g`, when it is a convex round tangent to the outside cylinder `f` along their
    /// shared edge `e`; `normals` are the outward normals of `f` and `g` at the middle of `e`.
    fn of(f: &Face, g: &Face, e: &Edge, normals: [V; 2]) -> Option<Round> {
        let outside = |f: &Face, kind: &str| f.kind == kind && f.concave == Some(false);
        if !outside(f, "cylinder") || !outside(g, "torus") {
            return None;
        }
        let (axis, origin, wide, tube) = (f.axis?, f.origin?, f.radius?, g.radius?);
        if len(axis) < 1e-9 || wide <= tube + SAME {
            return None;
        }
        let axis = unit(axis);
        let (height, away) = split(e.mid, origin, axis);
        if (len(away) - wide).abs() > SAME {
            return None;
        }
        // Tangent: both normals point straight away from the axis.
        let away = unit(away);
        if normals
            .iter()
            .any(|n| dot(*n, away) <= 0.0 || len(cross(unit(*n), away)) >= ALONG)
        {
            return None;
        }
        // Along a circle round the axis: the points that the two faces share are at one height
        // (a mesh point on a chord of the circle is too).
        let centre = add(origin, scale(axis, height));
        let level = |p: V| split(p, centre, axis).0.abs() <= SAME;
        let shared = |p: V| g.vertices.iter().any(|q| len(sub(p, *q)) <= SAME);
        let rim = f.vertices.iter().copied().filter(|p| shared(*p));
        [e.a, e.b]
            .into_iter()
            .chain(rim)
            .all(level)
            .then_some(Round {
                axis,
                centre,
                ring: wide - tube,
            })
    }

    /// The outward normal of the torus at its point nearest to `p`; none at the middle of the tube
    /// or on the axis.
    fn normal(&self, p: V) -> Option<V> {
        let (_, out) = split(p, self.centre, self.axis);
        if len(out) < SAME {
            return None;
        }
        let n = sub(sub(p, self.centre), scale(unit(out), self.ring));
        (len(n) > SAME).then(|| unit(n))
    }

    /// The normals of the torus over triangle `t`: at its corners, the middles of its sides and
    /// its own middle. None when one of them has none.
    pub fn normals(&self, t: &Tri) -> Option<[V; 7]> {
        let mid = |p: V, q: V| scale(add(p, q), 0.5);
        let all = [
            t.a,
            t.b,
            t.c,
            mid(t.a, t.b),
            mid(t.b, t.c),
            mid(t.c, t.a),
            scale(add(add(t.a, t.b), t.c), 1.0 / 3.0),
        ]
        .map(|p| self.normal(p));
        let mut out = [[0.0; 3]; 7];
        for (to, n) in out.iter_mut().zip(all) {
            *to = n?;
        }
        Some(out)
    }
}

/// By face: the exact round of each rounded end that is tangent to an outside cylinder.
pub(crate) fn rounds(brep: &Brep) -> Vec<Option<Round>> {
    let mut out = vec![None; brep.faces.len()];
    for e in &brep.edges {
        let (&[i, j], Some([n, m])) = (e.faces.as_slice(), e.normals) else {
            continue;
        };
        for (i, j, normals) in [(i, j, [n, m]), (j, i, [m, n])] {
            if let (Some(f), Some(g)) = (brep.faces.get(i), brep.faces.get(j))
                && let Some(round) = Round::of(f, g, e, normals)
                && let Some(to) = out.get_mut(j)
            {
                *to = Some(round);
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "round_end_tests.rs"]
mod tests;
