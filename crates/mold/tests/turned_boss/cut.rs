//! A slot or a flat cut down through the post of a turned boss and on into the boss
//! (CamCraftLabs#1112): each side of the cut is one plane on both. Provenance: our own test
//! geometry.
use super::{FLOOR, POST, Part, Post, Ring, Top, area, part};
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, add, cross, dot, scale, sub};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// A slot through the middle, this wide at its floor.
    Slot(f64),
    /// The flat of a D-shaft, this far from the axis at its floor.
    Flat(f64),
}

#[derive(Debug, Clone, Copy)]
pub struct Cut {
    pub shape: Shape,
    /// How far the cut goes down into the boss.
    pub deep: f64,
    /// How far its sides lean, in degrees: the cut gets wider to the top.
    pub lean: f64,
}

/// One side of the cut: the metal is where `side * x >= off + k * (z - low)`.
#[derive(Clone, Copy)]
struct Wall {
    side: f64,
    off: f64,
    k: f64,
    low: f64,
}

impl Wall {
    fn inside(&self, p: V) -> f64 {
        self.side * p[0] - self.off - self.k * (p[2] - self.low)
    }
    fn x(&self, z: f64) -> f64 {
        self.side * (self.off + self.k * (z - self.low))
    }
}

/// The part of a convex polygon where `keep` is not negative.
fn clip(poly: &[V], keep: impl Fn(V) -> f64) -> Vec<V> {
    let mut out = Vec::new();
    for (i, a) in poly.iter().enumerate() {
        let b = poly[(i + 1) % poly.len()];
        let (ka, kb) = (keep(*a), keep(b));
        if ka >= 0.0 {
            out.push(*a);
        }
        if (ka > 0.0 && kb < 0.0) || (ka < 0.0 && kb > 0.0) {
            out.push(add(*a, scale(sub(b, *a), ka / (ka - kb))));
        }
    }
    out
}

/// Fills `f` with the polygons, each as a fan.
fn mesh(f: &mut Face, polys: &[Vec<V>]) {
    f.vertices.clear();
    f.triangles.clear();
    for poly in polys {
        for i in 1..poly.len().saturating_sub(1) {
            let n = cross(sub(poly[i], poly[0]), sub(poly[i + 1], poly[0]));
            if dot(n, n) > 1e-18 {
                let k = f.vertices.len();
                f.vertices.extend([poly[0], poly[i], poly[i + 1]]);
                f.triangles.push([k, k + 1, k + 2]);
            }
        }
    }
    f.area = area(f);
}

fn plane(id: usize, normal: V, polys: &[Vec<V>]) -> Face {
    let mut f = Face {
        id,
        kind: "plane".into(),
        area: 0.0,
        normal,
        origin: Some(polys[0][0]),
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices: Vec::new(),
        triangles: Vec::new(),
    };
    // Each polygon runs round the normal of the face.
    let turned: Vec<Vec<V>> = polys
        .iter()
        .map(|p| {
            let n = cross(sub(p[1], p[0]), sub(p[2], p[0]));
            let back = dot(n, normal) < 0.0;
            let mut p = p.clone();
            if back {
                p.reverse();
            }
            p
        })
        .collect();
    mesh(&mut f, &turned);
    f
}

/// The outline (radius, level) above the floor of the cut: of the boss, and of its post.
fn outline(p: &Part, low: f64) -> (Vec<Ring>, Vec<Ring>) {
    let end = FLOOR + p.height;
    let edge = edge_of(p);
    let radius = |z: f64| {
        let up = (z - (end - edge)).max(0.0);
        match p.top {
            Top::Round(e) => p.radius - e + (e * e - up * up).max(0.0).sqrt(),
            _ => p.radius - up,
        }
    };
    let boss = (0..=16).map(|i| low + (end - low) * f64::from(i) / 16.0);
    let (foot, tip) = match p.post {
        Some(Post::Drafted(r)) => (r, r - 0.3),
        Some(Post::Round(r)) => (r, r),
        _ => panic!("a cut needs a plain post"),
    };
    let post = (0..=4).map(|i| f64::from(i) / 4.0);
    (
        boss.map(|z| (radius(z), z)).collect(),
        post.map(|t| (foot + (tip - foot) * t, end + POST * t))
            .collect(),
    )
}

/// The part with the cut. Its top is sharp, rounded or chamfered, with a round or drafted post.
pub fn cut(p: &Part, c: &Cut) -> Brep {
    let mut b = part(p);
    let low = FLOOR + p.height - c.deep;
    let k = c.lean.to_radians().tan();
    let wall = |side: f64, off: f64| Wall { side, off, k, low };
    let (walls, floor) = match c.shape {
        Shape::Slot(w) => (
            vec![wall(-1.0, w / 2.0), wall(1.0, w / 2.0)],
            (-w / 2.0, w / 2.0),
        ),
        Shape::Flat(d) => (vec![wall(-1.0, -d)], (d, p.radius)),
    };
    for f in b.faces.iter_mut() {
        let mut polys = Vec::new();
        for t in &f.triangles {
            let t = t.map(|i| f.vertices[i]);
            polys.push(clip(&t, |v| low - v[2]));
            let above = clip(&t, |v| v[2] - low);
            polys.extend(walls.iter().map(|w| clip(&above, |v| w.inside(v))));
        }
        mesh(f, &polys);
    }
    // The middle of each round edge over the floor of the cut, where there is metal on both cuts.
    for e in b.edges.iter_mut().filter(|e| e.mid[2] > low + 1e-9) {
        e.mid = [-e.mid[0].hypot(e.mid[1]), 0.0, e.mid[2]];
        (e.a, e.b) = (e.mid, e.mid);
    }
    let n = b.faces.len();
    let (flat, side, tip) = (n - 3, n - 2, n - 1);
    let (boss, post) = outline(p, low);
    let end = FLOOR + p.height;
    // Where the cylinder of the boss ends, and the face of the floor of the cut.
    let (straight, ground) = (end - edge_of(p), n + walls.len());
    let mut edges = Vec::new();
    let mut join = |x: usize, y: usize, mid: V| {
        edges.push(Edge {
            faces: vec![x, y],
            line: true,
            a: mid,
            b: mid,
            mid,
            normals: None,
        });
    };
    for w in &walls {
        let id = b.faces.len();
        let row = |r: &Ring| {
            let x = w.x(r.1);
            let half = (r.0 * r.0 - x * x).max(0.0).sqrt();
            [[x, -half, r.1], [x, half, r.1]]
        };
        let polys: Vec<Vec<V>> = [&boss, &post]
            .iter()
            .flat_map(|run| run.windows(2))
            .map(|s| {
                let (u, v) = (row(&s[0]), row(&s[1]));
                vec![u[0], u[1], v[1], v[0]]
            })
            .collect();
        let normal = scale([-w.side, 0.0, k], 1.0 / (1.0 + k * k).sqrt());
        b.faces.push(plane(id, normal, &polys));
        if straight > low + 1e-9 {
            join(3, id, row(&(p.radius, (low + straight) / 2.0))[1]);
        }
        if edge_of(p) > 0.0 {
            join(4, id, row(&boss[14])[1]);
        }
        let (y0, y1) = (row(&post[0])[1][1], row(&boss[16])[1][1]);
        join(flat, id, [w.x(end), (y0 + y1) / 2.0, end]);
        join(side, id, row(&post[2])[1]);
        join(tip, id, [w.x(end + POST), 0.0, end + POST]);
        join(id, ground, [w.x(low), 0.0, low]);
    }
    let strip = |i: i32| {
        let x = floor.0 + (floor.1 - floor.0) * f64::from(i) / 8.0;
        let half = (p.radius * p.radius - x * x).max(0.0).sqrt();
        [[x, -half, low], [x, half, low]]
    };
    if straight > low + 1e-9 {
        join(3, ground, strip(4)[1]);
    }
    let polys: Vec<Vec<V>> = (0..8)
        .map(|i| {
            let (u, v) = (strip(i), strip(i + 1));
            vec![u[0], v[0], v[1], u[1]]
        })
        .collect();
    b.faces.push(plane(ground, [0.0, 0.0, 1.0], &polys));
    if p.edges_back {
        edges.reverse();
        edges.append(&mut b.edges);
        b.edges = edges;
    } else {
        b.edges.append(&mut edges);
    }
    b
}

/// How wide the rounded or chamfered edge of the boss is.
fn edge_of(p: &Part) -> f64 {
    match p.top {
        Top::Round(e) | Top::Chamfer(e) => e,
        _ => 0.0,
    }
}
