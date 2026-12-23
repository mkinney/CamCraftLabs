//! Whether the mold can leave a surface sample along a direction ([`Release::holds`]): the
//! facing test and the ray of the undercut check (CamCraftLabs#971).
//!
//! The mesh stands in for the true surface, and on a curved face a chord triangle can lean
//! against the way out where the true surface is drafted (the letter walls of the keychain of
//! #971). A distance does not tell that noise from a small real hook, so the lean itself is
//! judged: on a curved face the triangle and the surface through its corners must both lean
//! against the way out, each corner's normal being the mean of the face's triangles around it; a
//! triangle that leans far more than such noise counts by itself.
//! The same test judges the triangles of the sample's own face that its ray meets.
//! Provenance: our own geometry and ray casting (as MACH-UNDERCUT).

use crate::undercut::{ALONG, runs_along};
use machinability::brep::{Brep, Face};
use machinability::geom::{Mesh, Tri, V, add, dot, len, scale, sub, unit};
use std::collections::BTreeMap;

/// How far against the way out a normal must lean to be held at once (about 1 degree; closer to
/// the way out, a ray decides).
const FACING: f64 = 0.02;
/// A triangle of a curved face that leans more than this against the way out is a hook whatever
/// the triangles beside it do: on a hook one mesh row high the mean of the corner normals cancels
/// the lean (CamCraftLabs#1071). The sine of the angle, about 11.5 degrees; our own choice, over
/// the mesh noise of the stored parts (letter walls of the keychain lean by more than 0.1, none
/// by more than 0.15).
const STEEP: f64 = 0.2;
/// The most hits a ray steps past before it gives up: held.
const STEPS: usize = 16;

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
        }
    }

    /// True when the true surface at a triangle (normal `n`) of face `f` leans against `out`.
    /// A plane's own normal is exact. On a curved face the face's normal is that of one point
    /// only: when it leans against `out` too it agrees with the triangle; when it does not, the
    /// surface through the triangle's corners decides, unless the triangle leans by more than
    /// [`STEEP`]. A lean of `least` or less does not count.
    fn against(&self, f: &Face, id: usize, n: V, out: V, least: f64) -> bool {
        let leans = |n: V| dot(n, out) < -least;
        leans(n)
            && (leans(f.normal)
                || f.kind != "plane"
                    && (dot(n, out) < -STEEP
                        || self
                            .smooth
                            .get(&(id, bits(n)))
                            .is_none_or(|m| leans(unit(*m)))))
    }

    /// True when the ray from `o` along `out` meets the part. A triangle of the sample's own
    /// face `id` is the part when it leans against `out` ([`Self::against`], by more than a face
    /// that runs along it: a wall of 1 degree is met here, close by) or is at least the sampling
    /// spacing away, and is stepped past otherwise; a face that runs along `out` never holds its
    /// own points. A triangle of another face blocks when it faces against `out`: one that faces
    /// along it is met from behind, by a ray that starts inside a chord.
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
