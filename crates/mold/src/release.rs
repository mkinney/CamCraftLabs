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
//! Where the exact surface is known, a triangle leans only where that surface does: the torus of a
//! rounded end that is tangent to an outside cylinder ([`crate::round_end`], CamCraftLabs#1169).
//! A ray that leaves the part through such a torus meets its rim chords from inside when the
//! sample sits on the chord sliver of a narrow ring over the rounding; those chords do not hold
//! either (CamCraftLabs#1231).
//! A ray that leaves the part through a face whose true surface runs along the way out meets the
//! chords of that face from inside too; a coarse mesh of a cylinder twists its triangles, and a
//! triangle that leans by its chord alone does not hold (CamCraftLabs#1304).
//! Provenance: our own geometry and ray casting (as MACH-UNDERCUT).

use crate::round_end::rounds;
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
    /// By the same key, on a face whose exact round is known ([`rounds`]): the normals of that
    /// round over the triangles with that normal.
    exact: BTreeMap<(usize, Bits), Vec<V>>,
}

/// The normals of the exact rounds over their triangles, for [`Release::exact`]. A triangle where
/// the round gives no normal counts with its own, so its mesh is judged as on any other face.
fn exact(brep: &Brep, mesh: &Mesh) -> BTreeMap<(usize, Bits), Vec<V>> {
    let rounds = rounds(brep);
    let mut out: BTreeMap<(usize, Bits), Vec<V>> = BTreeMap::new();
    for t in &mesh.tris {
        if let Some(Some(round)) = rounds.get(t.face) {
            let normals = round.normals(t).map_or(vec![t.n], Vec::from);
            out.entry((t.face, bits(t.n))).or_default().extend(normals);
        }
    }
    out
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
            exact: exact(brep, mesh),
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
    /// ([`Self::steep`]). A lean of `least` or less does not count. A triangle of a known round
    /// ([`Self::exact`]) does not lean where the round itself nowhere does by more than a face
    /// that runs along `out`: that is the chord of its rim (CamCraftLabs#1169).
    fn against(&self, f: &Face, id: usize, n: V, out: V, least: f64) -> bool {
        let leans = |n: V| dot(n, out) < -least;
        leans(n)
            && !self.chord(id, n, out)
            && (leans(f.normal)
                || f.kind != "plane"
                    && (self.steep(f, id, n, out)
                        || self
                            .smooth
                            .get(&(id, bits(n)))
                            .is_none_or(|m| leans(unit(*m)))))
    }

    /// True when the exact round of face `id` at normal `n` ([`Self::exact`]) nowhere leans
    /// against `out` by more than a face that runs along it: a triangle with that mesh normal
    /// leans only by the chord of its rim, and neither the facing test nor a ray holds it
    /// (CamCraftLabs#1169).
    fn chord(&self, id: usize, n: V, out: V) -> bool {
        self.exact
            .get(&(id, bits(n)))
            .is_some_and(|all| all.iter().all(|m| dot(*m, out) >= -ALONG))
    }

    /// True when face `id` is a plane or a cylinder that runs along `out` ([`runs_along`]): its
    /// true surface is parallel to `out` everywhere, so it never leans against `out`, and a
    /// triangle of it that leans does so only by the chord of the mesh (CamCraftLabs#1304).
    fn along_face(&self, id: usize, out: V) -> bool {
        self.brep.faces.get(id).is_some_and(|g| runs_along(g, out))
    }

    /// True when triangle `tri` of another face than `f`, which faces against `out`, is only the
    /// mesh of a rounding that is tangent to the outside cylinder `f` along `out`: at its rim
    /// such a rounding has a triangle with two corners on the circle and one just inside it, and
    /// the chord between the two makes it lean against `out` by up to about a degree, over the
    /// chord of the cylinder (CamCraftLabs#1064). Both must hold: the surface through the
    /// triangle's corners does not lean against `out` ([`Self::against`]), and no point of the
    /// face stands out past the cylinder's true radius, so a real hook, however small, holds.
    fn tangent_noise(&self, f: &Face, tri: &Tri, out: V) -> bool {
        f.kind == "cylinder"
            && f.concave == Some(false)
            && self.brep.faces.get(tri.face).is_some_and(|g| {
                !self.against(g, tri.face, tri.n, out, 0.0)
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
    /// along it is met from behind, by a ray that starts inside a chord. Three exceptions are the
    /// mesh, not the part: [`Self::tangent_noise`], a triangle of a known round whose exact
    /// surface nowhere leans against `out` ([`Self::chord`], a ray from a sample of a narrow
    /// ring runs a chord sliver over the rounding below and meets its rim chords from inside,
    /// CamCraftLabs#1231), and a triangle of a face whose true surface runs along `out`
    /// ([`Self::along_face`]): a coarse mesh twists the triangles of a cylinder into a lean of
    /// their chords alone, and a ray from a narrow ring meets them from inside (CamCraftLabs#1304).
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
                dot(tri.n, out) < 0.0
                    && !(along && self.tangent_noise(f, tri, out))
                    && !self.chord(tri.face, tri.n, out)
                    && !self.along_face(tri.face, out)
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
