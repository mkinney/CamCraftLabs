//! Whether the mold can leave a surface sample along a direction ([`Release::holds`]): the
//! facing test and the ray of the undercut check (CamCraftLabs#971).
//!
//! The mesh stands in for the true surface, and on a curved face a chord triangle can lean
//! against the way out where the true surface is drafted (the letter walls of the keychain of
//! #971). A distance does not tell that noise from a small real hook, so the lean itself is
//! judged: on a curved face the triangle and the surface through its corners must both lean
//! against the way out, each corner's normal being the mean of the face's triangles around it; a
//! row of triangles that leans far more than such noise counts by itself ([`Release::steep`]).
//! The same test judges the triangles of the sample's own face that its ray meets, and those of
//! a rounded end that is tangent to an outside cylinder along the way out (CamCraftLabs#1064).
//! A rounding tangent to the cylinder it shares a rim with chords against the way out along that
//! rim, where the surface itself is tangent and turns back along it; such rim chords do not hold
//! (CamCraftLabs#1169).
//! Provenance: our own geometry and ray casting (as MACH-UNDERCUT).

use crate::undercut::{ALONG, runs_along};
use machinability::brep::{Brep, Face};
use machinability::geom::{Mesh, Tri, V, add, dot, len, scale, sub, unit};
use std::collections::BTreeMap;

/// How far against the way out a normal must lean to be held at once (about 1 degree; closer to
/// the way out, a ray decides).
const FACING: f64 = 0.02;
/// A triangle of a curved face that leans more than this against the way out, in a row that leans
/// with it, is a hook whatever the rows above and below do: on a hook one mesh row high the mean of
/// the corner normals cancels the lean (CamCraftLabs#1071). The sine of the angle, about 11.5 degrees; our own choice, over
/// the mesh noise of the stored parts (letter walls of the keychain lean by more than 0.1, none
/// by more than 0.15).
const STEEP: f64 = 0.2;
/// The most hits a ray steps past before it gives up: held.
const STEPS: usize = 16;

/// A point this far or less past a cylinder's radius counts as on it (mm, rounding only).
const ROUND_EPS: f64 = 1e-6;

/// True when a point of `points` lies further from the axis of cylinder `f` than its radius, or
/// the part file does not give the cylinder.
fn stands_out(f: &Face, mut points: impl Iterator<Item = V>) -> bool {
    let (Some(a), Some(o), Some(r)) = (f.axis, f.origin, f.radius) else {
        return true;
    };
    let a = unit(a);
    points.any(|p| {
        let d = sub(p, o);
        len(sub(d, scale(a, dot(d, a)))) > r + ROUND_EPS
    })
}

/// By face: true when the face is a rounding tangent to a convex cylinder, in that it has a
/// vertex on the cylinder's radius that is also a vertex of the cylinder, the witness of the
/// tangency. The mesh of such a rounding chords against the way out along the shared rim, where
/// the surface itself is tangent to the cylinder and turns back along it (CamCraftLabs#1169). A
/// face the file knows to be concave (a groove or an inside round) is no rounding of this kind:
/// its chords are not let pass, so a real hook of a groove is still found.
fn tangent_roundings(brep: &Brep) -> Vec<bool> {
    let cylinders: Vec<(V, V, f64, &[V])> = brep
        .faces
        .iter()
        .filter(|f| f.kind == "cylinder" && f.concave == Some(false))
        .filter_map(|f| {
            let (axis, origin, radius) = (f.axis?, f.origin?, f.radius?);
            (len(axis) > 1e-9).then(|| (unit(axis), origin, radius, f.vertices.as_slice()))
        })
        .collect();
    let mut out = vec![false; brep.faces.len()];
    for (id, f) in brep.faces.iter().enumerate() {
        if f.kind == "cylinder" || f.concave == Some(true) {
            continue;
        }
        out[id] = cylinders.iter().any(|(axis, origin, radius, ring)| {
            f.vertices.iter().any(|v| {
                let d = sub(*v, *origin);
                len(sub(d, scale(*axis, dot(d, *axis)))) >= *radius - ROUND_EPS
                    && ring.iter().any(|w| len(sub(*v, *w)) <= ROUND_EPS)
            })
        });
    }
    out
}

/// A point or a normal by its bits, so that it can be a key (-0 and 0 are the same).
type Bits = [u64; 3];

fn bits(v: V) -> Bits {
    v.map(|x| (x + 0.0).to_bits())
}

/// The corners of a triangle, each with the triangle's angle there.
fn corners(t: &Tri) -> [(V, f64); 3] {
    [(t.a, t.b, t.c), (t.b, t.c, t.a), (t.c, t.a, t.b)].map(|(p, q, r)| {
        let (u, w) = (sub(q, p), sub(r, p));
        let cos = dot(u, w) / (len(u) * len(w)).max(1e-300);
        (p, cos.clamp(-1.0, 1.0).acos())
    })
}

/// The release test of one part.
pub(crate) struct Release<'a> {
    brep: &'a Brep,
    mesh: &'a Mesh,
    /// The sampling spacing, in mm: an own-face hit at or beyond it always holds.
    spacing: f64,
    /// By the face and the normal of a triangle (a sample carries both unchanged): the normal
    /// of the surface through the triangle's corners, the mean of theirs.
    smooth: BTreeMap<(usize, Bits), V>,
    /// By the same key, for each triangle with that normal: the normals of the triangles of the
    /// face that share an edge with it.
    beside: BTreeMap<(usize, Bits), Vec<Vec<V>>>,
    /// By face: true when the face is a rounding tangent to a convex cylinder it shares a rim
    /// vertex with ([`tangent_roundings`]), so its rim triangles can chord against the way out
    /// where the surface is tangent (CamCraftLabs#1169).
    tangent: Vec<bool>,
}

/// The normals of the triangles beside each one, for [`Release::beside`].
fn beside(mesh: &Mesh) -> BTreeMap<(usize, Bits), Vec<Vec<V>>> {
    let sides = |t: &Tri| {
        [(t.a, t.b), (t.b, t.c), (t.c, t.a)].map(|(p, q)| {
            let (p, q) = (bits(p), bits(q));
            (t.face, p.min(q), p.max(q))
        })
    };
    let mut edges: BTreeMap<(usize, Bits, Bits), Vec<usize>> = BTreeMap::new();
    for (i, t) in mesh.tris.iter().enumerate() {
        for side in sides(t) {
            edges.entry(side).or_default().push(i);
        }
    }
    let mut out: BTreeMap<(usize, Bits), Vec<Vec<V>>> = BTreeMap::new();
    for (i, t) in mesh.tris.iter().enumerate() {
        let near = sides(t)
            .iter()
            .filter_map(|side| edges.get(side))
            .flatten()
            .filter(|j| **j != i)
            .filter_map(|j| mesh.tris.get(*j).map(|n| n.n))
            .collect();
        out.entry((t.face, bits(t.n))).or_default().push(near);
    }
    out
}

impl<'a> Release<'a> {
    pub fn new(brep: &'a Brep, mesh: &'a Mesh, spacing: f64) -> Release<'a> {
        let mut corner: BTreeMap<(usize, Bits), V> = BTreeMap::new();
        for t in &mesh.tris {
            for (p, angle) in corners(t) {
                let sum = corner.entry((t.face, bits(p))).or_insert([0.0; 3]);
                *sum = add(*sum, scale(t.n, angle));
            }
        }
        let mut smooth: BTreeMap<(usize, Bits), V> = BTreeMap::new();
        for t in &mesh.tris {
            let sum = smooth.entry((t.face, bits(t.n))).or_insert([0.0; 3]);
            for (p, _) in corners(t) {
                if let Some(n) = corner.get(&(t.face, bits(p))) {
                    *sum = add(*sum, unit(*n));
                }
            }
        }
        Release {
            brep,
            mesh,
            spacing,
            smooth,
            beside: beside(mesh),
            tangent: tangent_roundings(brep),
        }
    }

    /// True when a triangle (normal `n`) of the curved face `f` leans by more than [`STEEP`]
    /// against `out` and is part of a row that does: of the triangles that share an edge with it at
    /// most one leans along `out`, the one of the next row. Where the mesh twists between two rings
    /// of a drafted wall, a chord of one ring makes a triangle lean as steeply, but the triangles on
    /// both its sides lean along `out`. A cone and a cylinder have straight sides, which cannot turn
    /// back within a row.
    fn steep(&self, f: &Face, id: usize, n: V, out: V) -> bool {
        dot(n, out) < -STEEP
            && !matches!(f.kind.as_str(), "plane" | "cone" | "cylinder")
            && self.beside.get(&(id, bits(n))).is_some_and(|all| {
                all.iter().any(|near| {
                    let along = near.iter().filter(|m| dot(**m, out) >= 0.0).count();
                    along <= 1 && along < near.len()
                })
            })
    }

    /// True when the true surface at a triangle (normal `n`) of face `f` leans against `out`.
    /// A plane's own normal is exact. On a curved face the face's normal is that of one point
    /// only: when it leans against `out` too it agrees with the triangle; when it does not, the
    /// surface through the triangle's corners decides, unless the triangle is part of a steep row
    /// ([`Self::steep`]). A lean of `least` or less does not count.
    ///
    /// A rounding tangent to a cylinder it shares a rim with lets its rim row lean: the chord of
    /// the rim turns the triangles of the first rows against the way out while the surface itself
    /// is tangent there and turns back along it (CamCraftLabs#1169). When the face is such a
    /// rounding and its own normal does not lean against `out`, the lean of one of its triangles
    /// is the mesh's chord, not a lean of the surface, and does not hold. Only a rounding the file
    /// knows to be convex takes this: a face of unknown turn (a B-spline end, CamCraftLabs#1064)
    /// is judged by the surface through its corners as before.
    fn against(&self, f: &Face, id: usize, n: V, out: V, least: f64) -> bool {
        let leans = |n: V| dot(n, out) < -least;
        if leans(n)
            && f.concave == Some(false)
            && self.tangent.get(id).copied().unwrap_or(false)
            && f.kind != "plane"
            && dot(f.normal, out) >= 0.0
        {
            return false;
        }
        leans(n)
            && (leans(f.normal)
                || f.kind != "plane"
                    && (self.steep(f, id, n, out)
                        || self
                            .smooth
                            .get(&(id, bits(n)))
                            .is_none_or(|m| leans(unit(*m)))))
    }

    /// True when triangle `tri` of another face than `f`, which faces against `out`, is only the
    /// mesh chord of a rounding tangent to the outside cylinder `f` (CamCraftLabs#1064): the face
    /// is a rounding that shares a rim vertex with a convex cylinder and reaches its radius, its
    /// own normal does not lean against `out`, the surface through the triangle's corners does not
    /// lean either ([`Self::against`]), and no point of the triangle or the face stands out past
    /// the cylinder's true radius, so a real hook, however small, holds (CamCraftLabs#1169).
    fn tangent_noise(&self, f: &Face, tri: &Tri, out: V) -> bool {
        f.kind == "cylinder"
            && f.concave == Some(false)
            && self.tangent.get(tri.face).copied().unwrap_or(false)
            && self.brep.faces.get(tri.face).is_some_and(|g| {
                dot(g.normal, out) >= 0.0
                    && !self.against(g, tri.face, tri.n, out, 0.0)
                    && !stands_out(
                        f,
                        [tri.a, tri.b, tri.c]
                            .into_iter()
                            .chain(g.vertices.iter().copied()),
                    )
            })
    }

    /// True when the ray from `o` along `out` meets the part. A triangle of the sample's own
    /// face `id` is the part when it leans against `out` ([`Self::against`], by more than a face
    /// that runs along it: a wall of 1 degree is met here, close by) or is at least the sampling
    /// spacing away, and is stepped past otherwise; a face that runs along `out` never holds its
    /// own points. A triangle of another face blocks when it faces against `out`: one that faces
    /// along it is met from behind, by a ray that starts inside a chord. The one exception is
    /// [`Self::tangent_noise`].
    fn blocked(&self, o: V, out: V, f: &Face, id: usize) -> bool {
        let along = runs_along(f, out);
        let (mut from, mut walked) = (o, 0.0);
        for _ in 0..STEPS {
            let Some((t, i)) = self.mesh.hit(from, out) else {
                return false;
            };
            let Some(tri) = self.mesh.tris.get(i) else {
                return false;
            };
            let holds = if tri.face == id {
                !along && (walked + t >= self.spacing || self.against(f, id, tri.n, out, ALONG))
            } else {
                dot(tri.n, out) < 0.0 && !(along && self.tangent_noise(f, tri, out))
            };
            if holds {
                return true;
            }
            walked += t + 1e-6;
            from = add(from, scale(out, t + 1e-6));
        }
        true
    }

    /// True when the mold cannot leave the sample at `p` (triangle normal `n`, face `id`) along
    /// `out`.
    pub fn holds(&self, p: V, n: V, id: usize, out: V) -> bool {
        let Some(f) = self.brep.faces.get(id) else {
            return false;
        };
        (!runs_along(f, out) && self.against(f, id, n, out, FACING))
            || self.blocked(add(p, scale(n, 1e-3)), out, f, id)
    }
}

#[cfg(test)]
#[path = "release_tests.rs"]
mod tests;
