//! The exact torus or sphere of a round face (CamCraftLabs#1638), from what the reader gives of the
//! file's own surfaces: the radius of a torus's tube, and the outward normals at the middle of the
//! edges. A facet between two points of a circle and one beside it leans out by the chord, up to 15
//! degrees and more on a small round, so a round that ends upright seems to turn under itself.
//! Provenance: our own geometry; the surfaces are those of ISO 10303-42.

use crate::brep::{Brep, Face};
use crate::geom::{Sample, Tri, V, add, cross, dot, len, scale, sub, unit};

/// How far a point of an edge may lie off the surface that was found, mm.
const ON: f64 = 1e-3;
/// How far a point of the mesh may lie off it, mm: the chords of the coarsest mesh, and a margin.
const NEAR: f64 = 0.3;

/// A normal this near to square to a ray is square to it.
const LEVEL: f64 = 1e-6;

/// A torus or a sphere: the middle of its tube runs `far` from `centre` round `axis` (0: a sphere).
/// Or a cylinder round `axis` through `centre`.
#[derive(Debug, Clone, Copy)]
struct Shape {
    centre: V,
    axis: V,
    far: f64,
    /// The radius of the tube or of the sphere, below 0 when the material is outside it.
    radius: f64,
    straight: bool,
}

impl Shape {
    /// The middle of the tube beside `p`. None on the axis, where every side is as near.
    fn middle(&self, p: V) -> Option<V> {
        let d = sub(p, self.centre);
        if self.straight {
            return Some(add(self.centre, scale(self.axis, dot(d, self.axis))));
        }
        if self.far == 0.0 {
            return Some(self.centre);
        }
        let out = sub(d, scale(self.axis, dot(d, self.axis)));
        (len(out) > 1e-9).then(|| add(self.centre, scale(unit(out), self.far)))
    }

    /// The outward normal of the surface beside `p`.
    fn normal(&self, p: V) -> Option<V> {
        let d = sub(p, self.middle(p)?);
        (len(d) > 1e-9).then(|| scale(unit(d), self.radius.signum()))
    }

    fn off(&self, p: V) -> f64 {
        self.middle(p)
            .map_or(f64::MAX, |m| (len(sub(p, m)) - self.radius.abs()).abs())
    }
}

/// An edge of a face: its two ends, its middle and the outward normal of the face there.
struct Side {
    ends: [V; 2],
    mid: V,
    normal: V,
}

fn sides(brep: &Brep, face: usize) -> Vec<Side> {
    let own = |e: &crate::brep::Edge| {
        let k = e.faces.iter().position(|f| *f == face)?;
        let normal = *e.normals.as_ref()?.get(k)?;
        let sound = (len(normal) - 1.0).abs() < 1e-3;
        sound.then_some(Side {
            ends: [e.a, e.b],
            mid: e.mid,
            normal: unit(normal),
        })
    };
    brep.edges.iter().filter_map(own).collect()
}

/// The radius of a torus or sphere face as the file has it, below 0 for an inside round. None when
/// the reader gave too little for it: then the mesh has to do ([`crate::edgegeo::mesh_radius`]).
pub fn radius(brep: &Brep, f: &Face) -> Option<f64> {
    match f.kind.as_str() {
        "torus" => {
            let r = f.radius.filter(|r| r.is_finite() && *r > 0.0)?;
            Some(if f.concave? { -r } else { r })
        }
        "sphere" => sphere(&sides(brep, f.id)).map(|s| s.radius),
        _ => None,
    }
}

/// The sphere through the points of the edges: from a point `p` with the normal `n`, the middle lies
/// `r` along it, as far from any other point `q`, so `r = |p - q|^2 / (2 n . (p - q))`.
fn sphere(sides: &[Side]) -> Option<Shape> {
    let points = || sides.iter().flat_map(|s| [s.ends[0], s.ends[1], s.mid]);
    let (first, far) = sides
        .iter()
        .flat_map(|s| points().map(move |q| (s, sub(s.mid, q))))
        .max_by(|a, b| len(a.1).total_cmp(&len(b.1)))?;
    let radius = dot(far, far) / (2.0 * dot(first.normal, far));
    let shape = Shape {
        centre: sub(first.mid, scale(first.normal, radius)),
        axis: [0.0; 3],
        far: 0.0,
        radius,
        straight: false,
    };
    let fits = radius.is_finite() && points().all(|p| shape.off(p) < ON);
    fits.then_some(shape)
}

/// The torus of a face with the radius `radius` of its tube. At the middle of an edge the middle of
/// the tube lies `radius` along the normal; three such points give the circle that it runs on.
fn torus(brep: &Brep, face: usize, radius: f64) -> Option<Shape> {
    let sides = sides(brep, face);
    let tube: Vec<V> = sides
        .iter()
        .map(|s| sub(s.mid, scale(s.normal, radius)))
        .collect();
    let (centre, axis) = circle(&tube).or_else(|| ring(brep, face, &sides))?;
    let d = sub(*tube.first()?, centre);
    let up = dot(d, axis);
    let shape = Shape {
        centre: add(centre, scale(axis, up)),
        axis,
        far: len(sub(d, scale(axis, up))),
        radius,
        straight: false,
    };
    let points = || sides.iter().flat_map(|s| [s.ends[0], s.ends[1], s.mid]);
    (shape.far > 1e-9 && points().all(|p| shape.off(p) < ON)).then_some(shape)
}

/// The middle and the axis of the circle through the three of `points` that span the most.
fn circle(points: &[V]) -> Option<(V, V)> {
    let a = *points.first()?;
    let far = |from: V| {
        let by = |p: &&V, q: &&V| len(sub(**p, from)).total_cmp(&len(sub(**q, from)));
        points.iter().max_by(by).copied()
    };
    let b = far(a)?;
    let u = sub(b, a);
    let span = |p: &V| cross(u, sub(*p, a));
    let wide = |p: &&V, q: &&V| len(span(p)).total_cmp(&len(span(q)));
    let c = points.iter().max_by(wide)?;
    let (v, n) = (sub(*c, a), span(c));
    let area = dot(n, n);
    // Three points on a line, or the same one again, span no circle.
    if area <= 1e-6 * dot(u, u) * dot(u, u) || area < 1e-12 {
        return None;
    }
    let to = add(scale(cross(n, u), dot(v, v)), scale(cross(v, n), dot(u, u)));
    Some((add(a, scale(to, 0.5 / area)), unit(n)))
}

/// The axis of a ring in one piece: its edges are whole circles, from a seam round to it, so all of
/// their middles lie on one side. Each circle has its own middle halfway from the seam. The axis is
/// square to the way across, in the plane of it and of a normal; or it is that of the round wall
/// beside the ring, when all the normals lie across (the rounded rim of a tube).
fn ring(brep: &Brep, face: usize, sides: &[Side]) -> Option<(V, V)> {
    let whole = |s: &&Side| len(sub(s.ends[0], s.ends[1])) < ON && len(sub(s.mid, s.ends[0])) > ON;
    let first = sides.iter().find(whole)?;
    let across = unit(sub(first.mid, first.ends[0]));
    let square = |v: V| sub(v, scale(across, dot(v, across)));
    let beside = brep.edges.iter().filter(|e| e.faces.contains(&face));
    let beside = beside.flat_map(|e| e.faces.iter().filter(|f| **f != face));
    let walls = beside.filter_map(|f| brep.faces.get(*f).filter(|f| f.kind == "cylinder")?.axis);
    let normals = sides.iter().map(|s| s.normal);
    let axis = normals
        .chain(walls)
        .map(square)
        .max_by(|a, b| len(*a).total_cmp(&len(*b)))?;
    let centre = scale(add(first.mid, first.ends[0]), 0.5);
    (len(axis) > 0.1).then(|| (centre, unit(axis)))
}

/// The cylinder of a face, all of which the reader gives.
fn cylinder(f: &Face) -> Option<Shape> {
    let r = f.radius.filter(|r| r.is_finite() && *r > 0.0)?;
    Some(Shape {
        centre: f.origin?,
        axis: unit(f.axis?),
        far: 0.0,
        radius: if f.concave? { -r } else { r },
        straight: true,
    })
}

/// The shape of a torus, sphere or cylinder face, when its mesh lies on it too.
fn shape(brep: &Brep, f: &Face) -> Option<Shape> {
    let s = match f.kind.as_str() {
        "torus" => torus(brep, f.id, radius(brep, f)?)?,
        "sphere" => sphere(&sides(brep, f.id))?,
        "cylinder" => cylinder(f)?,
        _ => return None,
    };
    f.vertices.iter().all(|p| s.off(*p) < NEAR).then_some(s)
}

/// The exact surface of each torus, sphere and cylinder face of a part, by the face's number.
pub struct Rounds(Vec<Option<Shape>>);

impl Rounds {
    pub fn new(brep: &Brep) -> Self {
        Rounds(brep.faces.iter().map(|f| shape(brep, f)).collect())
    }

    fn normal(&self, face: usize, p: V) -> Option<V> {
        self.0.get(face)?.as_ref()?.normal(p)
    }

    /// Whether `face` is a torus or a sphere whose exact surface is known. The facets of a cylinder
    /// run along it, so their normals are its own.
    pub fn knows(&self, face: usize) -> bool {
        let shape = self.0.get(face).copied().flatten();
        shape.is_some_and(|s| !s.straight)
    }

    /// Gives the samples on these faces the normal of the exact surface.
    pub fn straighten(&self, mut samples: Vec<Sample>) -> Vec<Sample> {
        for s in &mut samples {
            if self.knows(s.face)
                && let Some(n) = self.normal(s.face, s.p)
            {
                s.n = n;
            }
        }
        samples
    }

    /// Whether a ray along `d` that meets the triangle `t` at `p` goes into the material there. It
    /// does not where only the facet leans over the ray and its surface does not.
    pub fn stops(&self, t: &Tri, p: V, d: V) -> bool {
        dot(t.n, d) < 0.0 && self.normal(t.face, p).is_none_or(|n| dot(n, d) < -LEVEL)
    }
}

#[cfg(test)]
#[path = "exact_round_tests.rs"]
mod tests;
