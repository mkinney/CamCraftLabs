//! Ordinary parts built in the tests (CamCraftLabs#1084): discs, bars, knobs, a ribbed plate and a
//! tray, as B-rep facts with a mesh. All sizes in mm; every part stands on z = 0.
#![allow(dead_code)]

use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};
use std::collections::BTreeMap;

const Z: V = [0.0, 0.0, 1.0];
type P = [f64; 2];
/// The two ends of a side of a polygon, for the search of its neighbour.
type Side = [[i64; 3]; 2];

#[derive(Default)]
pub struct Shape {
    faces: Vec<Face>,
    /// The convex polygons of each face, counterclockwise from outside.
    polygons: Vec<Vec<Vec<V>>>,
}

impl Shape {
    pub fn plane(&mut self, normal: V, polygons: Vec<Vec<V>>) {
        self.face("plane", normal, None, polygons);
    }

    /// A round face of radius `r` about the vertical axis.
    fn round(&mut self, r: f64, polygons: Vec<Vec<V>>) {
        self.face("cylinder", [1.0, 0.0, 0.0], Some(r), polygons);
    }

    fn face(&mut self, kind: &str, normal: V, radius: Option<f64>, polygons: Vec<Vec<V>>) {
        let (mut vertices, mut triangles, mut area) = (Vec::new(), Vec::new(), 0.0);
        let mut index: BTreeMap<[i64; 3], usize> = BTreeMap::new();
        for p in &polygons {
            let ids: Vec<usize> = p
                .iter()
                .map(|v| {
                    *index.entry(key(*v)).or_insert_with(|| {
                        vertices.push(*v);
                        vertices.len() - 1
                    })
                })
                .collect();
            for i in 1..ids.len() - 1 {
                triangles.push([ids[0], ids[i], ids[i + 1]]);
                area += len(cross(sub(p[i], p[0]), sub(p[i + 1], p[0]))) / 2.0;
            }
        }
        self.faces.push(Face {
            id: self.faces.len(),
            kind: kind.into(),
            area,
            normal,
            origin: Some(radius.map_or(vertices[0], |_| [0.0; 3])),
            axis: radius.map(|_| Z),
            radius,
            concave: radius.map(|_| false),
            tolerance: 0.0,
            vertices,
            triangles,
        });
        self.polygons.push(polygons);
    }

    pub fn done(self) -> Brep {
        let mut sides: BTreeMap<Side, Vec<(usize, V, V)>> = BTreeMap::new();
        let mut volume = 0.0;
        for (id, polygons) in self.polygons.iter().enumerate() {
            for p in polygons {
                for (i, a) in p.iter().enumerate() {
                    let b = p[(i + 1) % p.len()];
                    let (k, l) = (key(*a), key(b));
                    sides
                        .entry([k.min(l), k.max(l)])
                        .or_default()
                        .push((id, *a, b));
                    if i > 0 && i + 1 < p.len() {
                        volume += dot(p[0], cross(*a, b)) / 6.0;
                    }
                }
            }
        }
        let edges = sides
            .into_values()
            .filter(|s| s.len() == 2 && s[0].0 != s[1].0)
            .map(|s| {
                let (a, b) = (s[0].1, s[0].2);
                let round = s.iter().any(|x| self.faces[x.0].kind != "plane");
                Edge {
                    faces: vec![s[0].0, s[1].0],
                    line: !round || (a[2] - b[2]).abs() > 1e-6,
                    a,
                    b,
                    mid: scale(add(a, b), 0.5),
                    normals: None,
                }
            })
            .collect();
        Brep {
            volume,
            faces: self.faces,
            edges,
        }
    }
}

fn key(v: V) -> [i64; 3] {
    v.map(|x| (x * 1e6).round() as i64)
}

fn at(p: P, z: f64) -> V {
    [p[0], p[1], z]
}

fn up(p: &[P], z: f64) -> Vec<V> {
    p.iter().map(|q| at(*q, z)).collect()
}

fn down(p: &[P], z: f64) -> Vec<V> {
    p.iter().rev().map(|q| at(*q, z)).collect()
}

/// Points on the arc from `from` to `to` degrees, each step at most 7.5 degrees.
fn arc(r: f64, from: f64, to: f64) -> Vec<P> {
    let n = ((to - from) / 7.5 - 1e-9).ceil().max(1.0);
    let step = |i: usize| (from + (to - from) * i as f64 / n).to_radians().sin_cos();
    (0..=n as usize)
        .map(step)
        .map(|(s, c)| [r * c, r * s])
        .collect()
}

fn circle(r: f64) -> Vec<P> {
    let mut p = arc(r, 0.0, 360.0);
    p.pop();
    p
}

/// The walls from an open line of points at `z0` to the one at `z1`, a quad for each step.
fn band(low: &[P], high: &[P], z0: f64, z1: f64) -> Vec<Vec<V>> {
    (1..low.len())
        .map(|i| {
            let (a, b) = (at(low[i - 1], z0), at(low[i], z0));
            vec![a, b, at(high[i], z1), at(high[i - 1], z1)]
        })
        .collect()
}

fn closed(p: &[P]) -> Vec<P> {
    let mut p = p.to_vec();
    p.push(p[0]);
    p
}

/// One plane face for each side between two outlines.
fn walls(s: &mut Shape, low: &[P], high: &[P], z0: f64, z1: f64) {
    for q in band(&closed(low), &closed(high), z0, z1) {
        let n = unit(cross(sub(q[1], q[0]), sub(q[3], q[0])));
        s.plane(n, vec![q]);
    }
}

fn rect(x: f64, y: f64) -> Vec<P> {
    let (x, y) = (x / 2.0, y / 2.0);
    vec![[-x, -y], [x, -y], [x, y], [-x, y]]
}

/// A disc or a bar of diameter `d`, with `flats` flats (one at +X, two at +X and -X) cut `deep`
/// down from the top, or right through. Each takes `wide` degrees off the round face.
pub fn flats(d: f64, h: f64, deep: f64, (flats, wide): (usize, f64)) -> Brep {
    let r = d / 2.0;
    let a = wide / 2.0;
    let arcs: Vec<Vec<P>> = match flats {
        0 => return disc(d, h),
        1 => vec![arc(r, a, 360.0 - a)],
        _ => vec![arc(r, a, 180.0 - a), arc(r, 180.0 + a, 360.0 - a)],
    };
    let cut = h - deep;
    let mut s = Shape::default();
    let outline: Vec<P> = arcs.concat();
    let mut round: Vec<Vec<V>> = arcs.iter().flat_map(|p| band(p, p, cut, h)).collect();
    if cut > 1e-6 {
        let c = circle(r);
        s.plane([0.0, 0.0, -1.0], vec![down(&c, 0.0)]);
        round.extend(band(&closed(&c), &closed(&c), 0.0, cut));
    } else {
        s.plane([0.0, 0.0, -1.0], vec![down(&outline, 0.0)]);
    }
    s.round(r, round);
    s.plane(Z, vec![up(&outline, h)]);
    for (i, p) in arcs.iter().enumerate() {
        let (from, to) = (p[p.len() - 1], arcs[(i + 1) % arcs.len()][0]);
        let n = [from[0].signum(), 0.0, 0.0];
        s.plane(n, band(&[from, to], &[from, to], cut, h));
        if cut > 1e-6 {
            let middle = if n[0] > 0.0 { 0.0 } else { 180.0 };
            s.plane(Z, vec![up(&arc(r, middle - a, middle + a), cut)]);
        }
    }
    s.done()
}

pub fn disc(d: f64, h: f64) -> Brep {
    let c = circle(d / 2.0);
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(&c, 0.0)]);
    s.round(d / 2.0, band(&closed(&c), &closed(&c), 0.0, h));
    s.plane(Z, vec![up(&c, h)]);
    s.done()
}

/// A disc with a slot of a quarter of its diameter across the top, `deep` deep.
pub fn slotted(d: f64, h: f64, deep: f64) -> Brep {
    let (r, w, cut) = (d / 2.0, d / 8.0, h - deep);
    let a = (w / r).asin().to_degrees();
    let c = circle(r);
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(&c, 0.0)]);
    let (back, front) = (arc(r, a, 180.0 - a), arc(r, 180.0 + a, 360.0 - a));
    let mut round = band(&closed(&c), &closed(&c), 0.0, cut);
    round.extend(band(&back, &back, cut, h));
    round.extend(band(&front, &front, cut, h));
    s.round(r, round);
    for (p, n) in [(&back, [0.0, -1.0, 0.0]), (&front, [0.0, 1.0, 0.0])] {
        s.plane(Z, vec![up(p, h)]);
        let wall = [p[p.len() - 1], p[0]];
        s.plane(n, band(&wall, &wall, cut, h));
    }
    let floor = [arc(r, -a, a), arc(r, 180.0 - a, 180.0 + a)].concat();
    s.plane(Z, vec![up(&floor, cut)]);
    s.done()
}

/// A square head `wide` across, its sides leaning in by `lean`, on a round foot of diameter `d`.
pub fn knob(d: f64, wide: f64, lean: f64) -> Brep {
    let (r, foot, h) = (d / 2.0, 5.0, 20.0);
    let c = circle(r);
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(&c, 0.0)]);
    s.round(r, band(&closed(&c), &closed(&c), 0.0, foot));
    // The underside of the head, from the circle out to the square.
    let out: Vec<P> = c
        .iter()
        .map(|p| p.map(|x| x * wide / 2.0 / p[0].abs().max(p[1].abs())))
        .collect();
    let (c, out) = (closed(&c), closed(&out));
    let under = (1..c.len()).map(|i| up(&[c[i - 1], c[i], out[i], out[i - 1]], foot));
    let under: Vec<Vec<V>> = under.collect();
    if wide >= d {
        s.plane([0.0, 0.0, -1.0], under);
    } else {
        // The head is narrower: what is left of the foot faces up.
        let over = under.into_iter().map(|q| q.into_iter().rev().collect());
        s.plane(Z, over.collect());
    }
    let top = rect(wide - 2.0 * lean, wide - 2.0 * lean);
    walls(&mut s, &rect(wide, wide), &top, foot, h);
    s.plane(Z, vec![up(&top, h)]);
    s.done()
}

/// The top face at `z` with a pocket `inner` in it, `deep` deep.
fn pocket(s: &mut Shape, outer: &[P], inner: &[P], z: f64, deep: f64) {
    let (o, i) = (closed(outer), closed(inner));
    let ring = (1..o.len()).map(|k| up(&[o[k - 1], o[k], i[k], i[k - 1]], z));
    s.plane(Z, ring.collect());
    let back: Vec<P> = inner.iter().rev().copied().collect();
    walls(s, &back, &back, z - deep, z);
    s.plane(Z, vec![up(inner, z - deep)]);
}

/// A plate 60 x 80 with a pocket in the top and a rib 20 wide and 10 high along the bottom; the
/// underside slopes up by 3 from the rib to the edge.
pub fn ribbed() -> Brep {
    let line: [P; 8] = [
        [-10.0, 0.0],
        [10.0, 0.0],
        [10.0, 10.0],
        [30.0, 13.0],
        [30.0, 33.0],
        [-30.0, 33.0],
        [-30.0, 13.0],
        [-10.0, 10.0],
    ];
    let p = |q: P, y: f64| [q[0], y, q[1]];
    let mut s = Shape::default();
    for i in (0..8).filter(|i| *i != 4) {
        let (a, b) = (line[i], line[(i + 1) % 8]);
        let q = vec![p(a, 40.0), p(b, 40.0), p(b, -40.0), p(a, -40.0)];
        let n = unit(cross(sub(q[1], q[0]), sub(q[2], q[0])));
        // The outline runs counterclockwise in X and Z, so the material lies to its left.
        let out = [b[1] - a[1], 0.0, a[0] - b[0]];
        let q = if dot(n, out) > 0.0 {
            q
        } else {
            q.into_iter().rev().collect()
        };
        s.plane(unit(out), vec![q]);
    }
    let rib = [line[0], line[1], line[2], line[7]];
    let plate = [line[7], line[2], line[3], line[4], line[5], line[6]];
    let ends = [&rib[..], &plate[..]];
    let front = ends.map(|e| e.iter().map(|q| p(*q, -40.0)).collect());
    let back = ends.map(|e| e.iter().rev().map(|q| p(*q, 40.0)).collect());
    s.plane([0.0, -1.0, 0.0], front.to_vec());
    s.plane([0.0, 1.0, 0.0], back.to_vec());
    pocket(&mut s, &rect(60.0, 80.0), &rect(30.0, 40.0), 33.0, 8.0);
    s.done()
}

/// A tray 80 x 50 x 20 with a pocket in the top, its sides leaning in by `lean` to the bottom.
pub fn tray(lean: f64) -> Brep {
    let (top, bottom) = (rect(80.0, 50.0), rect(80.0 - 2.0 * lean, 50.0 - 2.0 * lean));
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(&bottom, 0.0)]);
    walls(&mut s, &bottom, &top, 0.0, 20.0);
    pocket(&mut s, &top, &rect(60.0, 30.0), 20.0, 12.0);
    s.done()
}

/// A block with a pocket in the top, or a plain one when `deep` is 0.
pub fn block(x: f64, y: f64, h: f64, deep: f64) -> Brep {
    let o = rect(x, y);
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(&o, 0.0)]);
    walls(&mut s, &o, &o, 0.0, h);
    if deep > 0.0 {
        pocket(&mut s, &o, &rect(x * 0.6, y * 0.6), h, deep);
    } else {
        s.plane(Z, vec![up(&o, h)]);
    }
    s.done()
}

/// A plate `x` by `y` by `h` with a square boss `wide` across and `tall` high in the middle of its
/// top, and a pocket 6 deep in its right end.
pub fn bossed((x, y, h): (f64, f64, f64), (wide, tall): (f64, f64)) -> Brep {
    let (o, i) = (closed(&rect(x, y)), closed(&rect(wide, wide)));
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(&o[..4], 0.0)]);
    // The side from corner 1 to corner 2 is the right end: it comes with its pocket, below.
    for (k, n) in [
        (0, [0.0, -1.0, 0.0]),
        (2, [0.0, 1.0, 0.0]),
        (3, [-1.0, 0.0, 0.0]),
    ] {
        s.plane(n, band(&o[k..k + 2], &o[k..k + 2], 0.0, h));
    }
    let ring = (1..5).map(|k| up(&[o[k - 1], o[k], i[k], i[k - 1]], h));
    s.plane(Z, ring.collect());
    walls(&mut s, &i[..4], &i[..4], h, h + tall);
    s.plane(Z, vec![up(&i[..4], h + tall)]);
    // The pocket is made in a face that looks up, and turned to the right.
    let mut end = Shape::default();
    pocket(&mut end, &rect(y, h), &rect(y * 0.6, h * 0.5), 0.0, 6.0);
    let turn = |v: V| [v[2], v[0], v[1]];
    let to = |v: V| add(turn(v), [x / 2.0, 0.0, h / 2.0]);
    for (f, polygons) in end.faces.iter().zip(&end.polygons) {
        let moved = polygons.iter().map(|p| p.iter().map(|v| to(*v)).collect());
        s.plane(turn(f.normal), moved.collect());
    }
    s.done()
}

/// A plate 108 x 108 x 20 on a foot 8 x 8 x 5 under its middle, with 3 x 3 pockets 22 x 22 in the
/// top, `deep` deep and each turned `turn` degrees (0 to 45) in the plate (CamCraftLabs#1212).
pub fn pocketed(turn: f64, deep: f64) -> Brep {
    let (low, high) = (5.0, 25.0);
    let (sin, cos) = turn.to_radians().sin_cos();
    let moved = |p: Vec<P>, c: P| p.iter().map(|q| [q[0] + c[0], q[1] + c[1]]).collect();
    let mid = |k: usize| 36.0 * k as f64 - 36.0;
    let cells: Vec<P> = (0..9).map(|k| [mid(k % 3), mid(k / 3)]).collect();
    // The face between two outlines, in triangles: it is not convex when the inner one is turned.
    let ring = |o: &[P], i: &[P]| -> Vec<Vec<P>> {
        let (o, i) = (closed(o), closed(i));
        let pair = |k: usize| [vec![o[k - 1], o[k], i[k - 1]], vec![o[k], i[k], i[k - 1]]];
        (1..o.len()).flat_map(pair).collect()
    };
    let mut s = Shape::default();
    let (mut top, mut bottom) = (Vec::new(), Vec::new());
    for (k, c) in cells.iter().enumerate() {
        let cell: Vec<P> = moved(rect(36.0, 36.0), *c);
        let hole = rect(22.0, 22.0)
            .iter()
            .map(|p| [cos * p[0] - sin * p[1], sin * p[0] + cos * p[1]])
            .collect();
        let hole: Vec<P> = moved(hole, *c);
        top.extend(ring(&cell, &hole).iter().map(|p| up(p, high)));
        let back: Vec<P> = hole.iter().rev().copied().collect();
        walls(&mut s, &back, &back, high - deep, high);
        s.plane(Z, vec![up(&hole, high - deep)]);
        if k == 4 {
            bottom.extend(ring(&cell, &rect(8.0, 8.0)).iter().map(|p| down(p, low)));
        } else {
            bottom.push(down(&cell, low));
        }
    }
    s.plane(Z, top);
    s.plane([0.0, 0.0, -1.0], bottom);
    walls(&mut s, &rect(8.0, 8.0), &rect(8.0, 8.0), 0.0, low);
    s.plane([0.0, 0.0, -1.0], vec![down(&rect(8.0, 8.0), 0.0)]);
    let line = |p: fn(f64) -> P| [-54.0, -18.0, 18.0, 54.0].map(p);
    for (n, side) in [
        ([0.0, -1.0, 0.0], line(|t| [t, -54.0])),
        ([1.0, 0.0, 0.0], line(|t| [54.0, t])),
        ([0.0, 1.0, 0.0], line(|t| [-t, 54.0])),
        ([-1.0, 0.0, 0.0], line(|t| [-54.0, -t])),
    ] {
        s.plane(n, band(&side, &side, low, high));
    }
    s.done()
}
