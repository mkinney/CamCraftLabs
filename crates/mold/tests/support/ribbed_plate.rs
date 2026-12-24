//! Parts for the wall-junction tests (CamCraftLabs#646), built as B-reps of plane faces: a flat
//! outline made into a prism, and a plate with crossing or staggered ribs. A fillet is a fan of
//! flats with the cylinder's data on it, as the STEP reader gives one.
//! Provenance: our own test geometry.

use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};

type P = [f64; 2];
/// Flats of each quarter arc.
const N: usize = 16;

#[derive(Default)]
pub struct Builder {
    faces: Vec<Face>,
    edges: Vec<Edge>,
    volume: f64,
}

/// One side of an outline: a straight piece, or an arc about a centre that bends into the part.
#[derive(Clone)]
pub enum Side {
    Line(P, P),
    Arc(P, P, P, f64),
}

impl Side {
    fn points(&self) -> Vec<P> {
        match self {
            Side::Line(a, b) => vec![*a, *b],
            Side::Arc(a, b, c, _) => (0..=N)
                .map(|i| {
                    // A quarter arc from a to b about c.
                    let t = i as f64 / N as f64 * std::f64::consts::FRAC_PI_2;
                    let (u, v) = ([a[0] - c[0], a[1] - c[1]], [b[0] - c[0], b[1] - c[1]]);
                    [
                        c[0] + u[0] * t.cos() + v[0] * t.sin(),
                        c[1] + u[1] * t.cos() + v[1] * t.sin(),
                    ]
                })
                .collect(),
        }
    }
}

impl Builder {
    fn face(&mut self, kind: &str, tris: Vec<[V; 3]>) -> usize {
        let id = self.faces.len();
        let mut f = Face {
            tolerance: 0.0,
            id,
            kind: kind.into(),
            area: 0.0,
            normal: [0.0; 3],
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            vertices: Vec::new(),
            triangles: Vec::new(),
        };
        for t in tris {
            let x = cross(sub(t[1], t[0]), sub(t[2], t[0]));
            if len(x) < 1e-9 {
                continue;
            }
            self.volume += dot(t[0], cross(t[1], t[2])) / 6.0;
            f.area += len(x) / 2.0;
            f.normal = unit(x);
            let at = f.vertices.len();
            f.vertices.extend(t);
            f.triangles.push([at, at + 1, at + 2]);
        }
        self.faces.push(f);
        id
    }

    fn edge(&mut self, faces: [usize; 2], a: V, b: V) {
        self.edges.push(Edge {
            faces: faces.to_vec(),
            line: true,
            a,
            b,
            mid: scale(add(a, b), 0.5),
            normals: None,
        });
    }

    /// The side faces of the closed outline `sides` (counter-clockwise seen from the tip of
    /// `u` x `v`), from `z0` to `z1` along it, and the edges between neighbouring sides.
    fn walls(&mut self, sides: &[Side], at: &dyn Fn(P, f64) -> V, z: (f64, f64)) -> Vec<usize> {
        let ids: Vec<usize> = sides
            .iter()
            .map(|s| {
                let p = s.points();
                let tris = p
                    .windows(2)
                    .flat_map(|w| {
                        let (a, b) = (at(w[0], z.0), at(w[1], z.0));
                        let (c, d) = (at(w[1], z.1), at(w[0], z.1));
                        [[a, b, c], [a, c, d]]
                    })
                    .collect();
                let Side::Arc(_, _, c, r) = s else {
                    return self.face("plane", tris);
                };
                let id = self.face("cylinder", tris);
                let f = &mut self.faces[id];
                f.origin = Some(at(*c, z.0));
                f.axis = Some(unit(sub(at(*c, z.1), at(*c, z.0))));
                f.radius = Some(*r);
                f.concave = Some(true);
                id
            })
            .collect();
        for (i, s) in sides.iter().enumerate() {
            let q = s.points()[0];
            let before = ids[(i + ids.len() - 1) % ids.len()];
            self.edge([before, ids[i]], at(q, z.0), at(q, z.1));
        }
        ids
    }

    pub fn done(self) -> Brep {
        assert!(self.volume > 0.0, "the faces point outward");
        Brep {
            volume: self.volume,
            faces: self.faces,
            edges: self.edges,
        }
    }
}

/// The triangles of a simple outline, counter-clockwise (ears cut off one by one).
fn triangles(p: &[P]) -> Vec<[P; 3]> {
    let turn = |a: P, b: P, c: P| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let mut left = p.to_vec();
    left.dedup();
    let mut out = Vec::new();
    while left.len() > 3 {
        let n = left.len();
        let ear = (0..n)
            .find(|&i| {
                let (a, b, c) = (left[(i + n - 1) % n], left[i], left[(i + 1) % n]);
                turn(a, b, c) > 1e-12
                    && !left.iter().any(|q| {
                        ![a, b, c].contains(q)
                            && turn(a, b, *q) >= 0.0
                            && turn(b, c, *q) >= 0.0
                            && turn(c, a, *q) >= 0.0
                    })
            })
            .or_else(|| {
                (0..n).find(|&i| {
                    turn(left[(i + n - 1) % n], left[i], left[(i + 1) % n]).abs() <= 1e-12
                })
            })
            .expect("a simple outline has an ear");
        out.push([left[(ear + n - 1) % n], left[ear], left[(ear + 1) % n]]);
        left.remove(ear);
    }
    out.push([left[0], left[1], left[2]]);
    out
}

/// The outline through `corners`, counter-clockwise; a corner with a radius is an inside corner
/// rounded with it.
pub fn outline(corners: &[(P, f64)]) -> Vec<Side> {
    let n = corners.len();
    let dir = |a: P, b: P| {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    };
    let ends: Vec<(P, P)> = (0..n)
        .map(|i| {
            let (p, r) = corners[i];
            let (d, e) = (
                dir(corners[(i + n - 1) % n].0, p),
                dir(p, corners[(i + 1) % n].0),
            );
            (
                [p[0] - d[0] * r, p[1] - d[1] * r],
                [p[0] + e[0] * r, p[1] + e[1] * r],
            )
        })
        .collect();
    let mut out = Vec::new();
    for i in 0..n {
        let (p, r) = corners[i];
        let (a, b) = ends[i];
        if r > 0.0 {
            out.push(Side::Arc(a, b, [a[0] + b[0] - p[0], a[1] + b[1] - p[1]], r));
        }
        out.push(Side::Line(b, ends[(i + 1) % n].0));
    }
    out
}

/// The outline in X and Z made into a prism `length` long in Y.
pub fn prism(corners: &[(P, f64)], length: f64) -> Brep {
    // Counter-clockwise in X and Z is clockwise seen along +Y, so the outline runs along -Y.
    let at = |p: P, y: f64| [p[0], -y, p[1]];
    let sides = outline(corners);
    let mut b = Builder::default();
    b.walls(&sides, &at, (0.0, length));
    let flat: Vec<P> = sides.iter().flat_map(Side::points).collect();
    let caps = triangles(&flat);
    b.face(
        "plane",
        caps.iter()
            .map(|t| [0, 2, 1].map(|i| at(t[i], 0.0)))
            .collect(),
    );
    b.face(
        "plane",
        caps.iter().map(|t| t.map(|p| at(p, length))).collect(),
    );
    b.done()
}

/// The part turned by `deg` degrees about Z, and then by `tip` degrees about X.
pub fn turned(part: &Brep, deg: f64, tip: f64) -> Brep {
    let ((s, c), (st, ct)) = (deg.to_radians().sin_cos(), tip.to_radians().sin_cos());
    let turn = |p: V| {
        let q = [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]];
        [q[0], ct * q[1] - st * q[2], st * q[1] + ct * q[2]]
    };
    let mut out = part.clone();
    for f in &mut out.faces {
        f.normal = turn(f.normal);
        f.origin = f.origin.map(turn);
        f.axis = f.axis.map(turn);
        for v in &mut f.vertices {
            *v = turn(*v);
        }
    }
    for e in &mut out.edges {
        (e.a, e.b, e.mid) = (turn(e.a), turn(e.b), turn(e.mid));
    }
    out
}

/// Adds a copy of `other`, moved by `by`, to `part` as a separate body.
pub fn add_moved(part: &mut Brep, other: &Brep, by: V) {
    let n = part.faces.len();
    part.volume += other.volume;
    for f in &other.faces {
        let mut f = f.clone();
        f.id += n;
        f.origin = f.origin.map(|o| add(o, by));
        for v in &mut f.vertices {
            *v = add(*v, by);
        }
        part.faces.push(f);
    }
    for e in &other.edges {
        part.edges.push(Edge {
            faces: e.faces.iter().map(|f| f + n).collect(),
            line: e.line,
            a: add(e.a, by),
            b: add(e.b, by),
            mid: add(e.mid, by),
            normals: None,
        });
    }
}

/// A plate 60 x 60 x `wall` with a rib `rib` thick and 12 high along Y in its middle, cut down to
/// the plate by a notch `gap` wide at half its length. All inside corners are sharp.
pub fn notched_rib(wall: f64, rib: f64, gap: f64) -> Brep {
    let (h, t, g) = (30.0, rib / 2.0, gap / 2.0);
    let at = |p: P, z: f64| [p[0], p[1], z];
    let rect = |x: (f64, f64), y: (f64, f64)| [[x.0, y.0], [x.1, y.0], [x.1, y.1], [x.0, y.1]];
    let flat = |q: &[P], z: f64| -> Vec<[V; 3]> {
        triangles(q).iter().map(|c| c.map(|p| at(p, z))).collect()
    };
    let sides = |q: &[P]| outline(&q.iter().map(|p| (*p, 0.0)).collect::<Vec<_>>());
    let mut m = Builder::default();
    let plate = rect((-h, h), (-h, h));
    m.walls(&sides(&plate), &at, (0.0, wall));
    let down = flat(&plate, 0.0);
    m.face("plane", down.iter().map(|c| [c[0], c[2], c[1]]).collect());
    // The plate's top: beside the rib on both sides, and the floor of the notch.
    let top = [
        rect((-h, -t), (-h, h)),
        rect((t, h), (-h, h)),
        rect((-t, t), (-g, g)),
    ];
    let top = m.face("plane", top.iter().flat_map(|q| flat(q, wall)).collect());
    for y in [(-h, -g), (g, h)] {
        let q = rect((-t, t), y);
        let ids = m.walls(&sides(&q), &at, (wall, wall + 12.0));
        m.face("plane", flat(&q, wall + 12.0));
        for (i, id) in ids.into_iter().enumerate() {
            let (a, b) = (q[i], q[(i + 1) % 4]);
            // The outer end of the rib is flush with the plate's edge: no inside corner.
            if a[1].abs() < h || b[1].abs() < h {
                m.edge([id, top], at(a, wall), at(b, wall));
            }
        }
    }
    m.done()
}

/// A plate 60 x 60 x `wall` with ribs of thickness `rib`, 12 high, on it: one along X, and one
/// along Y on each side of it, `shift` before and behind the middle (0: they cross). The upright
/// inside corners have radius `r`; the ribs meet the plate at a sharp corner.
pub fn ribs(wall: f64, rib: f64, r: f64, shift: f64) -> Brep {
    let (h, t) = (30.0, rib / 2.0);
    let (a, b) = (-shift, shift);
    let corners = [
        ([h, -t], 0.0),
        ([h, t], 0.0),
        ([a + t, t], r),
        ([a + t, h], 0.0),
        ([a - t, h], 0.0),
        ([a - t, t], r),
        ([-h, t], 0.0),
        ([-h, -t], 0.0),
        ([b - t, -t], r),
        ([b - t, -h], 0.0),
        ([b + t, -h], 0.0),
        ([b + t, -t], r),
    ];
    let at = |p: P, z: f64| [p[0], p[1], z];
    let sides = outline(&corners);
    let mut m = Builder::default();
    let walls = m.walls(&sides, &at, (wall, wall + 12.0));
    let flat: Vec<P> = sides.iter().flat_map(Side::points).collect();
    let up = |q: &[P], z: f64| -> Vec<[V; 3]> {
        triangles(q).iter().map(|t| t.map(|p| at(p, z))).collect()
    };
    m.face("plane", up(&flat, wall + 12.0));
    let square = [[-h, -h], [h, -h], [h, h], [-h, h]];
    let down = up(&square, 0.0)
        .iter()
        .map(|t| [t[0], t[2], t[1]])
        .collect();
    m.face("plane", down);
    let rim: Vec<(P, f64)> = square.iter().map(|p| (*p, 0.0)).collect();
    m.walls(&outline(&rim), &at, (0.0, wall));
    // The plate's top between the ribs: each piece runs from one rib end round the plate's
    // corner to the next rib, and back along the ribs.
    let n = sides.len();
    for (i, s) in sides.iter().enumerate() {
        let Side::Arc(..) = s else { continue };
        let (before, after) = ((i + n - 1) % n, (i + 1) % n);
        let (mut q, far) = (sides[before].points(), sides[after].points()[1]);
        q.extend(s.points());
        q.push(far);
        let start = q[0];
        let corner = [
            if start[0].abs() == h {
                start[0]
            } else {
                far[0]
            },
            if start[1].abs() == h {
                start[1]
            } else {
                far[1]
            },
        ];
        q.push(corner);
        q.dedup();
        q.reverse();
        let top = m.face("plane", up(&q, wall));
        for k in [before, after] {
            let e = sides[k].points();
            m.edge([walls[k], top], at(e[0], wall), at(e[1], wall));
        }
    }
    m.done()
}
