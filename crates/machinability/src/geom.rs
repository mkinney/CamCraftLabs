//! Vector maths, a triangle mesh with ray queries, and surface sampling.
//! Original code: Moller-Trumbore ray/triangle test (published algorithm, 1997).

use crate::brep::Brep;

pub type V = [f64; 3];

pub fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn scale(a: V, k: f64) -> V {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn len(a: V) -> f64 {
    dot(a, a).sqrt()
}
pub fn unit(a: V) -> V {
    let l = len(a);
    if l < 1e-300 {
        [0.0; 3]
    } else {
        scale(a, 1.0 / l)
    }
}

/// One mesh triangle with its outward normal and the B-rep face it belongs to.
#[derive(Debug, Clone, Copy)]
pub struct Tri {
    pub a: V,
    pub b: V,
    pub c: V,
    pub n: V,
    pub face: usize,
    pub area: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub tris: Vec<Tri>,
    pub lo: V,
    pub hi: V,
    /// The ray index of `tris`, built at the first ray (CamCraftLabs#315); `tris` must not
    /// change after that.
    pub index: std::sync::OnceLock<crate::bvh::Bvh>,
}

impl Mesh {
    pub fn from_brep(b: &Brep) -> Mesh {
        let mut tris = Vec::new();
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for f in &b.faces {
            for v in &f.vertices {
                for k in 0..3 {
                    lo[k] = lo[k].min(v[k]);
                    hi[k] = hi[k].max(v[k]);
                }
            }
            for t in &f.triangles {
                let (Some(&a), Some(&bb), Some(&c)) = (
                    f.vertices.get(t[0]),
                    f.vertices.get(t[1]),
                    f.vertices.get(t[2]),
                ) else {
                    continue;
                };
                let x = cross(sub(bb, a), sub(c, a));
                let area = len(x) / 2.0;
                if area > 1e-12 {
                    tris.push(Tri {
                        a,
                        b: bb,
                        c,
                        n: unit(x),
                        face: f.id,
                        area,
                    });
                }
            }
        }
        if tris.is_empty() {
            lo = [0.0; 3];
            hi = [0.0; 3];
        }
        Mesh {
            tris,
            lo,
            hi,
            index: Default::default(),
        }
    }

    fn index(&self) -> &crate::bvh::Bvh {
        self.index.get_or_init(|| crate::bvh::Bvh::new(&self.tris))
    }

    /// Nearest hit in front of `o` along unit `d` (both sides of a triangle count); of equal
    /// hits, the triangle listed first.
    pub fn hit(&self, o: V, d: V) -> Option<(f64, usize)> {
        self.index().hit(&self.tris, o, d)
    }

    /// The triangle nearest to `p` of those nearer than `below`: its index and its distance
    /// `gap(t, most)`, of equal ones the triangle listed first; the same answer as testing every
    /// triangle in order, from the boxes of the ray index. `gap(t, most)` is the distance from
    /// `p` to `t`, or anything above `most` when that distance is above `most`. The search
    /// starts from the triangle `seed`, when it is given.
    pub fn nearest(
        &self,
        p: V,
        below: f64,
        seed: Option<usize>,
        gap: impl Fn(&Tri, f64) -> f64,
    ) -> Option<(usize, f64)> {
        let tris = &self.tris;
        self.index().nearest(p, below, seed, &mut |i, most| {
            tris.get(i).map_or(f64::INFINITY, |t| gap(t, most))
        })
    }

    /// True when anything lies in front of `o` along `d`.
    pub fn blocked(&self, o: V, d: V) -> bool {
        self.index().blocked(&self.tris, o, d)
    }

    /// [`Mesh::hit`] testing every triangle: the reference the ray index must equal.
    pub fn hit_every(&self, o: V, d: V) -> Option<(f64, usize)> {
        let mut best: Option<(f64, usize)> = None;
        for (i, t) in self.tris.iter().enumerate() {
            if let Some(s) = ray_tri(o, d, t)
                && best.is_none_or(|(b, _)| s < b)
            {
                best = Some((s, i));
            }
        }
        best
    }
}

pub(crate) fn ray_tri(o: V, d: V, t: &Tri) -> Option<f64> {
    const EPS: f64 = 1e-9;
    let e1 = sub(t.b, t.a);
    let e2 = sub(t.c, t.a);
    let p = cross(d, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-14 {
        return None;
    }
    let inv = 1.0 / det;
    let s = sub(o, t.a);
    let u = dot(s, p) * inv;
    if !(-EPS..=1.0 + EPS).contains(&u) {
        return None;
    }
    let q = cross(s, e1);
    let v = dot(d, q) * inv;
    if v < -EPS || u + v > 1.0 + EPS {
        return None;
    }
    let dist = dot(e2, q) * inv;
    (dist > 1e-7).then_some(dist)
}

/// A point on the surface with its outward normal and the area it stands for.
#[derive(Debug, Clone, Copy)]
pub struct Sample {
    pub p: V,
    pub n: V,
    pub face: usize,
    pub w: f64,
}

/// Grid steps along the longest side of `t` for points about `spacing` mm apart.
fn steps(t: &Tri, spacing: f64) -> usize {
    let longest = len(sub(t.b, t.a))
        .max(len(sub(t.c, t.b)))
        .max(len(sub(t.a, t.c)));
    // A side that is a whole number of spacings, to within the rounding of the arithmetic (a
    // turned part never has an exact side), takes that many steps: the ceil must not flip with
    // the last bit of a turn, or the sample grid respaces and the findings of the part change
    // with a turn of a few rounding errors (CamCraftLabs#1255).
    (((longest / spacing) - 1e-9).ceil() as usize).clamp(1, 60)
}

/// How many points [`sample_surface`] makes on `mesh`, without making them: the size of the
/// largest lists of an analysis, for a caller that must know the memory first.
pub fn sample_count(mesh: &Mesh, spacing: f64) -> usize {
    mesh.tris.iter().map(|t| steps(t, spacing).pow(2)).sum()
}

/// Points on a regular grid over every triangle, about `spacing` mm apart: `k * k` points on a
/// triangle of `k` steps. The list is allocated once at its final size: grown by doubling, it
/// held up to three times the points at its peak, the largest memory of a rating
/// (CamCraftLabs#315).
pub fn sample_surface(mesh: &Mesh, spacing: f64) -> Vec<Sample> {
    let mut out = Vec::with_capacity(sample_count(mesh, spacing));
    for t in &mesh.tris {
        let k = steps(t, spacing);
        let w = t.area / (k * k) as f64;
        let (e1, e2) = (sub(t.b, t.a), sub(t.c, t.a));
        let kf = k as f64;
        let mut push = |u: f64, v: f64| {
            let p = add(t.a, add(scale(e1, u / kf), scale(e2, v / kf)));
            out.push(Sample {
                p,
                n: t.n,
                face: t.face,
                w,
            });
        };
        for i in 0..k {
            for j in 0..(k - i) {
                push(i as f64 + 1.0 / 3.0, j as f64 + 1.0 / 3.0);
                if j + 1 < k - i {
                    push(i as f64 + 2.0 / 3.0, j as f64 + 2.0 / 3.0);
                }
            }
        }
    }
    out
}
