//! The four sides of the part on which `mold make` can put an edge gate (CamCraftLabs#578): the
//! turn of the plane that brings a side to -X (where the mold layout puts its gate), the part's
//! extreme edge on that side at the parting line, and the nearest surface along a ray.
//! Provenance: our own geometry (Möller and Trumbore's ray-triangle test, 1997).

use crate::mesh::Tri;
use machinability::brep::Brep;
use machinability::geom::{V, cross, dot, sub};
use serde::Serialize;

/// A side of the part, seen along the pull.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Side {
    #[serde(rename = "-X")]
    MinusX,
    #[serde(rename = "+X")]
    PlusX,
    #[serde(rename = "-Y")]
    MinusY,
    #[serde(rename = "+Y")]
    PlusY,
}

/// The sides in the order a tie is broken: -X first, the side of the layout before #578.
pub const SIDES: [Side; 4] = [Side::MinusX, Side::PlusX, Side::MinusY, Side::PlusY];

impl Side {
    pub fn label(self) -> &'static str {
        match self {
            Side::MinusX => "-X",
            Side::PlusX => "+X",
            Side::MinusY => "-Y",
            Side::PlusY => "+Y",
        }
    }

    /// Reads `-x`, `+x`, `-y` or `+y`.
    pub fn parse(text: &str) -> Option<Side> {
        SIDES
            .into_iter()
            .find(|s| s.label().eq_ignore_ascii_case(text.trim()))
    }

    pub fn opposite(self) -> Side {
        match self {
            Side::MinusX => Side::PlusX,
            Side::PlusX => Side::MinusX,
            Side::MinusY => Side::PlusY,
            Side::PlusY => Side::MinusY,
        }
    }

    /// True for -X and +X.
    pub fn along_x(self) -> bool {
        matches!(self, Side::MinusX | Side::PlusX)
    }

    /// The part's frame turned about Z so that this side is -X. Exact: it only swaps and negates
    /// (`+ 0.0` turns a -0 into 0).
    pub fn local(self, v: V) -> V {
        let [x, y, z] = v;
        match self {
            Side::MinusX => v,
            Side::PlusX => [-x + 0.0, -y + 0.0, z],
            Side::MinusY => [y, -x + 0.0, z],
            Side::PlusY => [-y + 0.0, x, z],
        }
    }

    /// Back from `local`.
    pub fn world(self, v: V) -> V {
        let [x, y, z] = v;
        match self {
            Side::MinusX => v,
            Side::PlusX => [-x + 0.0, -y + 0.0, z],
            Side::MinusY => [-y + 0.0, x, z],
            Side::PlusY => [y, -x + 0.0, z],
        }
    }

    fn boxed(a: V, b: V) -> (V, V) {
        (
            [0, 1, 2].map(|k| a[k].min(b[k])),
            [0, 1, 2].map(|k| a[k].max(b[k])),
        )
    }

    /// An axis-aligned box in the local frame.
    pub fn local_box(self, lo: V, hi: V) -> (V, V) {
        Side::boxed(self.local(lo), self.local(hi))
    }

    /// An axis-aligned box of the local frame, in the part's frame.
    pub fn world_box(self, lo: V, hi: V) -> (V, V) {
        Side::boxed(self.world(lo), self.world(hi))
    }
}

/// The part's extreme edge on a side, in the side's local frame (the side at -X): the first
/// extreme point, the span of the extreme points across the side, the parting height and the
/// probe height.
#[derive(Debug, Clone)]
pub struct Line {
    pub side: Side,
    pub first: V,
    pub y0: f64,
    pub y1: f64,
    pub p: f64,
    pub z: f64,
}

/// The extreme edge of `side` among the part's surface points of height `p` to `top`.
pub fn line(brep: &Brep, p: f64, top: f64, side: Side) -> Option<Line> {
    let pts: Vec<V> = brep
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter().map(|v| side.local(*v)))
        .filter(|v| v[2] >= p - 1e-9 && v[2] <= top + 1e-9)
        .collect();
    let ext = pts.iter().map(|v| -v[0]).fold(f64::MIN, f64::max);
    let at: Vec<&V> = pts.iter().filter(|v| -v[0] >= ext - 1e-3).collect();
    let first = **at.first()?;
    let (y0, y1) = at
        .iter()
        .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v[1]), b.max(v[1])));
    Some(Line {
        side,
        first,
        y0,
        y1,
        p,
        z: p + ((top - p) / 2.0).min(0.1),
    })
}

/// The middle of the edge at the parting plane, if it is on the part, else the first extreme
/// point; in the part's frame. For -X and +X this is the point `make_checks::edge_point` gives.
pub fn mid(l: &Line, tris: &[Tri]) -> V {
    let at = [l.first[0], (l.y0 + l.y1) / 2.0, l.p];
    let probe = [at[0] + 0.2, at[1], l.z];
    if crate::make_checks::inside(tris, l.side.world(probe)) {
        l.side.world(at)
    } else {
        l.side.world(l.first)
    }
}

/// Möller-Trumbore with the distance: where the ray from `o` along `d` crosses the triangle.
fn hit_t(o: V, d: V, t: &Tri) -> Option<f64> {
    let (e1, e2) = (sub(t[1], t[0]), sub(t[2], t[0]));
    let h = cross(d, e2);
    let a = dot(e1, h);
    if a.abs() < 1e-14 {
        return None;
    }
    let f = 1.0 / a;
    let s = sub(o, t[0]);
    let u = f * dot(s, h);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross(s, e1);
    let v = f * dot(d, q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = f * dot(e2, q);
    (t > 1e-9).then_some(t)
}

/// The nearest surface along `d` (a unit axis, tilted a little off the mesh's edges) from `o`:
/// its distance and the id of its face.
pub fn first_hit(brep: &Brep, o: V, d: V) -> Option<(f64, usize)> {
    let d = [d[0] + 1.37e-5, d[1] + 2.71e-5, d[2] + 1.93e-5];
    let mut best: Option<(f64, usize)> = None;
    for f in &brep.faces {
        for t in &f.triangles {
            let (Some(a), Some(b), Some(c)) = (
                f.vertices.get(t[0]),
                f.vertices.get(t[1]),
                f.vertices.get(t[2]),
            ) else {
                continue;
            };
            if let Some(x) = hit_t(o, d, &[*a, *b, *c])
                && best.is_none_or(|(y, _)| x < y)
            {
                best = Some((x, f.id));
            }
        }
    }
    best
}
