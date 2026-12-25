//! Blocks with a rounded pocket, and how their radii are rated (CamCraftLabs#1287).
//! Provenance: our own geometry.
#![allow(dead_code)]

use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, len, sub, unit};
use machinability::{Analysis, Settings, analyze};
use std::f64::consts::FRAC_PI_2;

pub const UP: V = [0.0, 0.0, 1.0];

/// A pocket in the top of a block: half its width and half its length, its depth, the radius along
/// the floor of its two long walls, the radius of its four upright corners (0: sharp), and how far
/// the floor goes up for each mm along the pocket.
#[derive(Clone, Copy)]
pub struct Pocket {
    pub a: f64,
    pub b: f64,
    pub deep: f64,
    pub r: f64,
    pub rc: f64,
    pub slope: f64,
}

pub const WIDE: Pocket = Pocket {
    a: 20.0,
    b: 30.0,
    deep: 8.0,
    r: 3.0,
    rc: 0.0,
    slope: 0.0,
};

/// Adds a face of these polygons, each turned so that it looks along `to`.
pub fn face(out: &mut Vec<Face>, to: V, polygons: Vec<Vec<V>>) -> &mut Face {
    let (mut vertices, mut triangles, mut area) = (Vec::new(), Vec::new(), 0.0);
    for mut p in polygons {
        // The first corner that is a real one: a rounded foot starts with straight sides.
        if dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), to) < 0.0 {
            p.reverse();
        }
        let first = vertices.len();
        for i in 1..p.len() - 1 {
            triangles.push([first, first + i, first + i + 1]);
            area += len(cross(sub(p[i], p[0]), sub(p[i + 1], p[0]))) / 2.0;
        }
        vertices.extend(p);
    }
    let id = out.len();
    out.push(Face {
        id,
        kind: "plane".into(),
        area,
        normal: unit(to),
        origin: Some(vertices[0]),
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices,
        triangles,
    });
    &mut out[id]
}

/// Adds a quarter of a hollow cylinder.
pub fn round(out: &mut Vec<Face>, to: V, (axis, origin, r): (V, V, f64), strips: Vec<Vec<V>>) {
    let f = face(out, to, strips);
    let along = f.vertices.iter().map(|v| dot(*v, axis));
    let (lo, hi) = along.fold((f64::MAX, f64::MIN), |m, t| (m.0.min(t), m.1.max(t)));
    f.kind = "cylinder".into();
    f.area = r * FRAC_PI_2 * (hi - lo);
    (f.axis, f.origin) = (Some(axis), Some(origin));
    (f.radius, f.concave) = (Some(r), Some(true));
}

/// A quarter circle in steps of 10 degrees, as sine and cosine.
pub fn quarter() -> Vec<(f64, f64)> {
    let at = |i: i32| f64::from(i * 10).to_radians().sin_cos();
    (0..=9).map(at).collect()
}

pub fn part(p: Pocket) -> Brep {
    let Pocket {
        a, b, deep, r, rc, ..
    } = p;
    let (x, y, high) = (a + 10.0, b + 10.0, 20.0 + deep);
    let floor = |y: f64| 20.0 + p.slope * y;
    let straight = b - rc;
    let mut f = Vec::new();
    let quad = |x0: f64, y0: f64, x1: f64, y1: f64, z: &dyn Fn(f64) -> f64| {
        let at = |x: f64, y: f64| [x, y, z(y)];
        vec![at(x0, y0), at(x1, y0), at(x1, y1), at(x0, y1)]
    };
    let top = |_: f64| high;
    // The outside of the block.
    face(&mut f, [0.0, 0.0, -1.0], vec![quad(-x, -y, x, y, &|_| 0.0)]);
    for s in [1.0, -1.0] {
        let side = |u: f64, z: f64| [s * x, u * y, z];
        let end = |u: f64, z: f64| [u * x, s * y, z];
        let c = [(-1.0, 0.0), (1.0, 0.0), (1.0, high), (-1.0, high)];
        let polygons = vec![c.map(|(u, z)| side(u, z)).to_vec()];
        face(&mut f, [s, 0.0, 0.0], polygons);
        let polygons = vec![c.map(|(u, z)| end(u, z)).to_vec()];
        face(&mut f, [0.0, s, 0.0], polygons);
    }
    let mut rim = vec![
        quad(-x, b, x, y, &top),
        quad(-x, -y, x, -b, &top),
        quad(a, -b, x, b, &top),
        quad(-x, -b, -a, b, &top),
    ];
    let mut floors = vec![quad(r - a, -straight, a - r, straight, &floor)];
    let q = quarter();
    // The round along the floor of the wall at `s`, seen along the pocket.
    let foot =
        |s: f64, (sin, cos): (f64, f64), y: f64| [s * (a - r + r * cos), y, floor(y) + r - r * sin];
    // The upright corner at `s`, `e`.
    let corner =
        |s: f64, e: f64, (sin, cos): (f64, f64)| [s * (a - rc + rc * cos), e * (b - rc + rc * sin)];
    for e in [1.0, -1.0] {
        let mut wall = vec![[rc - a, e * b, high], [a - rc, e * b, high]];
        if rc > 0.0 {
            let low = floor(e * b);
            wall.extend([[a - rc, e * b, low], [rc - a, e * b, low]]);
            let right = q.iter().map(|k| corner(1.0, e, *k));
            let left = q.iter().rev().map(|k| corner(-1.0, e, *k));
            floors.push(right.chain(left).map(|[x, y]| [x, y, floor(y)]).collect());
        } else {
            wall.extend(q.iter().map(|k| foot(1.0, *k, e * b)));
            wall.extend(q.iter().rev().map(|k| foot(-1.0, *k, e * b)));
        }
        face(&mut f, [0.0, -e, 0.0], vec![wall]);
    }
    for s in [1.0, -1.0] {
        let ends = [-straight, straight];
        let [low, up] = [floor(ends[0]) + r, floor(ends[1]) + r];
        let wall = [
            [s * a, ends[0], low],
            [s * a, ends[1], up],
            [s * a, ends[1], high],
            [s * a, ends[0], high],
        ];
        face(&mut f, [-s, 0.0, 0.0], vec![wall.to_vec()]);
        let strip = |w: &[(f64, f64)]| {
            let [k, m] = [w[0], w[1]];
            vec![
                foot(s, k, ends[0]),
                foot(s, k, ends[1]),
                foot(s, m, ends[1]),
                foot(s, m, ends[0]),
            ]
        };
        let axis = unit([0.0, 1.0, p.slope]);
        let on = [s * (a - r), 0.0, floor(0.0) + r];
        round(
            &mut f,
            [-s, 0.0, 1.0],
            (axis, on, r),
            q.windows(2).map(strip).collect(),
        );
        for e in [1.0, -1.0].into_iter().filter(|_| rc > 0.0) {
            // The round along the floor ends short of the upright corner.
            let y = e * straight;
            let cap =
                |w: &[(f64, f64)]| vec![[s * a, y, floor(y)], foot(s, w[0], y), foot(s, w[1], y)];
            face(&mut f, [0.0, e, 0.0], q.windows(2).map(cap).collect());
            let strip = |w: &[(f64, f64)]| {
                let [k, m] = [corner(s, e, w[0]), corner(s, e, w[1])];
                vec![
                    [k[0], k[1], floor(k[1])],
                    [m[0], m[1], floor(m[1])],
                    [m[0], m[1], high],
                    [k[0], k[1], high],
                ]
            };
            let on = [s * (a - rc), e * (b - rc), 0.0];
            round(
                &mut f,
                [-s, -e, 0.0],
                (UP, on, rc),
                q.windows(2).map(strip).collect(),
            );
            rim.extend(q.windows(2).map(|w| {
                let [k, m] = [corner(s, e, w[0]), corner(s, e, w[1])];
                vec![[s * a, e * b, high], [k[0], k[1], high], [m[0], m[1], high]]
            }));
        }
    }
    face(&mut f, UP, rim);
    face(&mut f, [0.0, -p.slope, 1.0], floors);
    Brep {
        volume: 8.0 * x * y * high / 2.0 - 4.0 * a * b * deep,
        faces: f,
        edges: Vec::new(),
    }
}

/// The part with every point and direction through `turn`.
pub fn turned(mut b: Brep, turn: impl Fn(V) -> V) -> Brep {
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(|v| *v = turn(*v));
        f.normal = turn(f.normal);
        (f.axis, f.origin) = (f.axis.map(&turn), f.origin.map(&turn));
    }
    b
}

pub fn about_z(deg: f64) -> impl Fn(V) -> V {
    let (s, c) = deg.to_radians().sin_cos();
    move |v| [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]]
}

pub fn about_x(deg: f64) -> impl Fn(V) -> V {
    let (s, c) = deg.to_radians().sin_cos();
    move |v| [v[0], c * v[1] - s * v[2], s * v[1] + c * v[2]]
}

pub fn rate(b: &Brep, directions: Option<&[V]>) -> Analysis {
    let mut s = Settings::default();
    if let Some(d) = directions {
        s.directions = d.to_vec();
    }
    analyze("pocket", b, &s).expect("analyze")
}

/// The radius findings of a rating, without their titles, sorted.
pub fn radii(a: &Analysis) -> Vec<String> {
    let mut out: Vec<String> = a
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id.ends_with("-RADIUS"))
        .map(|f| f.what.split_once(": ").expect("title").1.to_string())
        .collect();
    out.sort();
    out
}
