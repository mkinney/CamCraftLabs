//! The exact surface of a face beside a hole, and the two numbers of a point on it (MACH-HOLE-EDGE,
//! CamCraftLabs#1618). Provenance: our own geometry (planes, cylinders and cones as the reader gives
//! them; the axis of a cone is in `hole_cone.rs`).

use crate::brep::{Brep, Face};
use crate::geom::{V, add, cross, dot, scale, sub, unit};
use crate::hole_cone::cone;
use crate::hole_stack::{Next, facets};
use std::f64::consts::TAU;

/// The exact surface of a face.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Surface {
    Flat,
    /// A cylinder or a cone: a point of the axis, the axis, the radius there and its change along
    /// it. `inside`: the material is outside of it, as for the wall of a hole.
    Round {
        o: V,
        axis: V,
        r: f64,
        slope: f64,
        inside: bool,
    },
}

impl Surface {
    /// `None` when the check cannot measure to the face.
    pub fn of(brep: &Brep, next: &Next, f: &Face) -> Option<Surface> {
        let (o, axis, r, slope) = match f.kind.as_str() {
            "plane" => return Some(Surface::Flat),
            "cylinder" => (f.origin?, unit(f.axis?), f.radius?, 0.0),
            "cone" => cone(brep, next, f)?,
            _ => return None,
        };
        Some(Surface::round(f, (o, axis, r, slope)))
    }

    pub fn round(f: &Face, (o, axis, r, slope): (V, V, f64, f64)) -> Surface {
        let out = |p: V| {
            let d = sub(p, o);
            sub(d, scale(axis, dot(d, axis)))
        };
        let sum: f64 = facets(f).map(|(n, at)| dot(n, out(at))).sum();
        Surface::Round {
            o,
            axis,
            r,
            slope,
            inside: sum < 0.0,
        }
    }

    /// Between its corners a triangle lies off the surface by no more than this.
    pub fn bulge(&self, corners: [V; 3]) -> f64 {
        let Surface::Round {
            o, axis, r, slope, ..
        } = *self
        else {
            return 0.0;
        };
        let around = [(0, 1), (1, 2), (2, 0)].map(|(i, j)| {
            let d = sub(corners[i], corners[j]);
            let across = sub(d, scale(axis, dot(d, axis)));
            let least = corners.map(|p| r + slope * dot(sub(p, o), axis));
            let least = least.into_iter().fold(f64::MAX, f64::min).max(1e-6);
            let chord = dot(across, across);
            (chord / (4.0 * least)).min(chord.sqrt())
        });
        around.into_iter().fold(0.0, f64::max)
    }

    /// The way from a point in the material square to a round surface; below 0 outside.
    pub fn off(&self, p: V) -> Option<f64> {
        let Surface::Round {
            o,
            axis,
            r,
            slope,
            inside,
        } = *self
        else {
            return None;
        };
        let d = sub(p, o);
        let t = dot(d, axis);
        let far = crate::geom::len(sub(d, scale(axis, t)));
        let way = (r + slope * t - far) / slope.hypot(1.0);
        Some(if inside { -way } else { way })
    }

    /// The normal of a round surface at the direction `out` from its axis, out of the material.
    fn normal(axis: V, slope: f64, inside: bool, out: V) -> V {
        let n = unit(sub(out, scale(axis, slope)));
        if inside { scale(n, -1.0) } else { n }
    }

    /// The point of a round surface nearest to `p`, and the normal there.
    pub fn foot(&self, p: V) -> Option<(V, V)> {
        let Surface::Round {
            o,
            axis,
            slope,
            inside,
            ..
        } = *self
        else {
            return None;
        };
        let d = sub(p, o);
        let out = unit(sub(d, scale(axis, dot(d, axis))));
        let n = Surface::normal(axis, slope, inside, out);
        Some((add(p, scale(n, self.off(p)?)), n))
    }
}

/// The two numbers of a point on a face, and the way back to the point.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Map {
    /// Along two sides of a triangle, with its normal.
    Flat { a: V, b: V, c: V, n: V },
    /// The angle and the depth on a round surface.
    Round {
        surface: Surface,
        o: V,
        axis: V,
        u: V,
        v: V,
        r: f64,
        slope: f64,
        inside: bool,
    },
}

impl Map {
    /// The map of a triangle, and its corners in it. With no surface the triangle stands for it.
    pub fn new(surface: Option<Surface>, [a, b, c]: [V; 3]) -> Option<(Map, [[f64; 2]; 3])> {
        let Some(
            surface @ Surface::Round {
                o,
                axis,
                r,
                slope,
                inside,
            },
        ) = surface
        else {
            let (b, c) = (sub(b, a), sub(c, a));
            let n = unit(cross(b, c));
            return Some((
                Map::Flat { a, b, c, n },
                [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
            ));
        };
        let middle = scale(add(a, add(b, c)), 1.0 / 3.0);
        let out = |p: V| {
            let d = sub(p, o);
            sub(d, scale(axis, dot(d, axis)))
        };
        // Angles are measured from the middle of the triangle, so that none is near half a turn.
        let u = unit(out(middle));
        if dot(u, u) < 0.5 {
            return None;
        }
        let v = cross(axis, u);
        let q = [a, b, c].map(|p| {
            let w = out(p);
            let angle = if dot(w, w) < 1e-12 {
                0.0
            } else {
                dot(w, v).atan2(dot(w, u))
            };
            [angle, dot(sub(p, o), axis)]
        });
        let wide = q.iter().any(|x| x[0].abs() > TAU / 4.0);
        (!wide).then_some((
            Map::Round {
                surface,
                o,
                axis,
                u,
                v,
                r,
                slope,
                inside,
            },
            q,
        ))
    }

    pub fn point(&self, q: [f64; 2]) -> V {
        match *self {
            Map::Flat { a, b, c, .. } => add(a, add(scale(b, q[0]), scale(c, q[1]))),
            Map::Round {
                o,
                axis,
                u,
                v,
                r,
                slope,
                ..
            } => {
                let out = add(scale(u, q[0].cos()), scale(v, q[0].sin()));
                add(o, add(scale(axis, q[1]), scale(out, r + slope * q[1])))
            }
        }
    }

    /// The normal at the point, out of the material.
    pub fn normal(&self, q: [f64; 2]) -> V {
        match *self {
            Map::Flat { n, .. } => n,
            Map::Round {
                axis,
                u,
                v,
                slope,
                inside,
                ..
            } => {
                let out = add(scale(u, q[0].cos()), scale(v, q[0].sin()));
                Surface::normal(axis, slope, inside, out)
            }
        }
    }

    /// The way from `from`, in the material, square to the surface through the point.
    pub fn off(&self, q: [f64; 2], from: V) -> f64 {
        match self {
            Map::Flat { n, .. } => dot(sub(self.point(q), from), *n),
            Map::Round { surface, .. } => surface.off(from).unwrap_or(0.0),
        }
    }
}

/// The box round some points: its least and its greatest corner.
pub(crate) fn bounds(points: &[V]) -> [V; 2] {
    points.iter().fold([[f64::MAX; 3], [f64::MIN; 3]], |b, p| {
        [
            [0, 1, 2].map(|k| b[0][k].min(p[k])),
            [0, 1, 2].map(|k| b[1][k].max(p[k])),
        ]
    })
}

/// How far two boxes are apart, along the axis where they are farthest apart.
pub(crate) fn apart(a: &[V; 2], b: &[V; 2]) -> f64 {
    (0..3)
        .map(|k| (a[0][k] - b[1][k]).max(b[0][k] - a[1][k]))
        .fold(f64::MIN, f64::max)
}
