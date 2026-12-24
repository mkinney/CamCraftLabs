//! The open box of the outside-corner tests (CamCraftLabs#614), built as a B-rep: 60 x 40 x 20,
//! wall and floor 2, inside corners `ri`, outside corners `ro`. The tests of the mold crate and
//! of the Round corners fix both include this file.
//! Provenance: our own test geometry.

use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, cross, len, sub};

/// Segments of each quarter arc.
const N: usize = 8;

/// A rounded rectangle about the origin, counter-clockwise seen from +Z, 4 x (N + 1) points,
/// each corner arc from its start angle (a square corner repeats its point).
fn outline(hx: f64, hy: f64, r: f64) -> Vec<[f64; 2]> {
    let centres = [
        (hx - r, hy - r),
        (-(hx - r), hy - r),
        (-(hx - r), -(hy - r)),
        (hx - r, -(hy - r)),
    ];
    let mut out = Vec::new();
    for (k, (cx, cy)) in centres.iter().enumerate() {
        for i in 0..=N {
            let t = (k as f64 + i as f64 / N as f64) * std::f64::consts::FRAC_PI_2;
            out.push([cx + r * t.cos(), cy + r * t.sin()]);
        }
    }
    out
}

#[derive(Default)]
struct Builder {
    faces: Vec<Face>,
    edges: Vec<Edge>,
}

impl Builder {
    fn face(&mut self, kind: &str, normal: V, tris: Vec<[V; 3]>) -> usize {
        let id = self.faces.len();
        let mut f = Face {
            tolerance: 0.0,
            id,
            kind: kind.into(),
            area: 0.0,
            normal,
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            vertices: Vec::new(),
            triangles: Vec::new(),
        };
        for t in tris {
            let area = len(cross(sub(t[1], t[0]), sub(t[2], t[0]))) / 2.0;
            if area < 1e-12 {
                continue;
            }
            f.area += area;
            let at = f.vertices.len();
            f.vertices.extend(t);
            f.triangles.push([at, at + 1, at + 2]);
        }
        self.faces.push(f);
        id
    }

    fn edge(&mut self, faces: [usize; 2], a: V, b: V, mid: V, line: bool) {
        self.edges.push(Edge {
            faces: faces.to_vec(),
            line,
            a,
            b,
            mid,
            normals: None,
        });
    }

    /// The side faces of `loop_` from z0 to z1 (outward, or into the pocket when `inner`): one
    /// plane for each straight side, one cylinder for each round corner. The face of each segment
    /// and each face's first and last segment, in order.
    fn sides(&mut self, l: &[[f64; 2]], r: f64, z: (f64, f64), inner: bool) -> Vec<usize> {
        let p = |i: usize, h: f64| [l[i % l.len()][0], l[i % l.len()][1], h];
        let quad = |i: usize| {
            let (a, b, c, d) = (p(i, z.0), p(i + 1, z.0), p(i + 1, z.1), p(i, z.1));
            if inner {
                vec![[a, d, c], [a, c, b]]
            } else {
                vec![[a, b, c], [a, c, d]]
            }
        };
        let mut of_segment = vec![usize::MAX; l.len()];
        for k in 0..4 {
            let start = k * (N + 1);
            if r > 0.0 {
                let tris = (start..start + N).flat_map(quad).collect();
                let id = self.face("cylinder", [0.0; 3], tris);
                let f = &mut self.faces[id];
                let t = k as f64 * std::f64::consts::FRAC_PI_2;
                f.origin = Some([l[start][0] - r * t.cos(), l[start][1] - r * t.sin(), z.0]);
                f.axis = Some([0.0, 0.0, 1.0]);
                f.radius = Some(r);
                f.concave = Some(inner);
                (start..start + N).for_each(|i| of_segment[i] = id);
            }
            let side = start + N;
            let id = self.face("plane", [0.0; 3], quad(side));
            of_segment[side] = id;
        }
        // Upright edges where the faces change.
        let m = l.len();
        for i in 0..m {
            let after = of_segment[i];
            // The face before point i, past the empty segments of a square corner.
            let before = (1..m)
                .map(|k| of_segment[(i + m - k) % m])
                .find(|f| *f != usize::MAX)
                .unwrap_or(usize::MAX);
            if before != after && before != usize::MAX && after != usize::MAX {
                let (a, b) = (p(i, z.0), p(i, z.1));
                let mid = [a[0], a[1], (z.0 + z.1) / 2.0];
                self.edge([before, after], a, b, mid, true);
            }
        }
        of_segment
    }

    /// Edges between the side faces of `l` and the flat face `flat` at height `h`.
    fn rim(&mut self, l: &[[f64; 2]], of_segment: &[usize], flat: usize, h: f64) {
        let p = |i: usize| [l[i % l.len()][0], l[i % l.len()][1], h];
        let mut i = 0;
        while i < l.len() {
            let f = of_segment[i];
            let mut j = i;
            while j + 1 < l.len() && of_segment[j + 1] == f {
                j += 1;
            }
            if f != usize::MAX {
                // An arc's middle point, or the middle of a straight side.
                let mid = if j > i {
                    p((i + j).div_ceil(2))
                } else {
                    [
                        (p(i)[0] + p(j + 1)[0]) / 2.0,
                        (p(i)[1] + p(j + 1)[1]) / 2.0,
                        h,
                    ]
                };
                self.edge([f, flat], p(i), p(j + 1), mid, j == i);
            }
            i = j + 1;
        }
    }
}

/// The open box with inside corners `ri` and outside corners `ro`.
pub fn open_box(ri: f64, ro: f64) -> Brep {
    walled_box(ri, ro, 2.0, 2.0)
}

/// `b`, an open box with side walls `side` and square corners, with its sides drafted about z 0
/// by `deg` (outside, inside), as the draft fix of the plugin does: both skins look up, so the
/// walls get thinner towards the rim.
pub fn drafted(mut b: Brep, side: f64, deg: (f64, f64)) -> Brep {
    let (out, into) = (deg.0.to_radians().tan(), deg.1.to_radians().tan());
    let lean = |p: &mut V| {
        let inner = p[0].abs() < 30.0 - side + 1e-9 && p[1].abs() < 20.0 - side + 1e-9;
        let by = if inner { into } else { -out } * p[2];
        for x in &mut p[..2] {
            if x.abs() > 1e-9 {
                *x += by * x.signum();
            }
        }
    };
    b.faces
        .iter_mut()
        .flat_map(|f| f.vertices.iter_mut())
        .for_each(lean);
    for e in &mut b.edges {
        [&mut e.a, &mut e.b, &mut e.mid].into_iter().for_each(lean);
    }
    b
}

/// The open box with side walls `side` and a floor `base` thick (CamCraftLabs#649).
pub fn walled_box(ri: f64, ro: f64, side: f64, base: f64) -> Brep {
    let (hx, hy) = (30.0 - side, 20.0 - side);
    let (o, n) = (outline(30.0, 20.0, ro), outline(hx, hy, ri));
    let mut b = Builder::default();
    let up = |p: [f64; 2], h: f64| [p[0], p[1], h];
    fn ring(l: &[[f64; 2]]) -> impl Iterator<Item = ([f64; 2], [f64; 2])> + '_ {
        (0..l.len()).map(move |i| (l[i], l[(i + 1) % l.len()]))
    }
    let bottom = b.face(
        "plane",
        [0.0, 0.0, -1.0],
        ring(&o)
            .map(|(p, q)| [[0.0; 3], up(q, 0.0), up(p, 0.0)])
            .collect(),
    );
    let floor = b.face(
        "plane",
        [0.0, 0.0, 1.0],
        ring(&n)
            .map(|(p, q)| [[0.0, 0.0, base], up(p, base), up(q, base)])
            .collect(),
    );
    let top_tris = (0..o.len())
        .flat_map(|i| {
            let j = (i + 1) % o.len();
            [
                [up(o[i], 20.0), up(o[j], 20.0), up(n[j], 20.0)],
                [up(o[i], 20.0), up(n[j], 20.0), up(n[i], 20.0)],
            ]
        })
        .collect();
    let top = b.face("plane", [0.0, 0.0, 1.0], top_tris);
    let outer = b.sides(&o, ro, (0.0, 20.0), false);
    let inner = b.sides(&n, ri, (base, 20.0), true);
    b.rim(&o, &outer, bottom, 0.0);
    b.rim(&o, &outer, top, 20.0);
    b.rim(&n, &inner, top, 20.0);
    b.rim(&n, &inner, floor, base);
    let b = Brep {
        volume: 60.0 * 40.0 * 20.0 - 4.0 * hx * hy * (20.0 - base),
        faces: b.faces,
        edges: b.edges,
    };
    drafted(b, side, (0.0, 0.0))
}
