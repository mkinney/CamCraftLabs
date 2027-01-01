//! Round features on and in the sides of a block (CamCraftLabs#1642): a boss, a cone, a dome, a boss with a
//! round at its top, and a round pocket, as B-rep facts with a mesh. From the side a tool reaches such a face
//! only in part. All sizes in mm; the block has its lowest corner at the origin.
//! Provenance: our own geometry.
#![allow(dead_code)]

use super::cells::{self, Box3};
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, add, cross, dot, len, scale, sub};

/// A radius and a height over the side that the feature stands on; under it the height is negative.
type P = [f64; 2];

/// One face about the axis: its kind, its radius, and its line from the side of the block outwards.
pub type Turned = (&'static str, Option<f64>, Vec<P>);

/// A feature in the middle of the side `up`, which moves it by `by` in that side.
pub struct Round {
    pub up: V,
    pub by: P,
    pub faces: Vec<Turned>,
}

/// The points of an arc about (`r`, `z`) from `from` to `to` degrees over the horizontal.
fn arc([r, z]: P, radius: f64, from: f64, to: f64) -> Vec<P> {
    let n = ((from - to).abs() / 7.5).ceil().max(1.0) as usize;
    let at = |i: usize| (from + (to - from) * i as f64 / n as f64).to_radians();
    let point = |a: f64| [r + radius * a.cos(), z + radius * a.sin()];
    (0..=n).map(|i| point(at(i))).collect()
}

pub fn boss(d: f64, tall: f64) -> Vec<Turned> {
    let r = d / 2.0;
    vec![("cylinder", Some(r), vec![[r, 0.0], [r, tall]])]
}

pub fn pocket(d: f64, deep: f64) -> Vec<Turned> {
    boss(d, -deep)
}

/// A cone that is half as wide at its top.
pub fn cone(d: f64, tall: f64) -> Vec<Turned> {
    vec![("cone", None, vec![[d / 2.0, 0.0], [d / 4.0, tall]])]
}

/// Half a ball.
pub fn dome(d: f64) -> Vec<Turned> {
    let r = d / 2.0;
    let mut line = arc([0.0, 0.0], r, 0.0, 90.0);
    if let Some(top) = line.last_mut() {
        *top = [0.0, r];
    }
    vec![("sphere", Some(r), line)]
}

/// A boss whose top edge has a round of the radius `round`.
pub fn rounded(d: f64, tall: f64, round: f64) -> Vec<Turned> {
    let (r, low) = (d / 2.0, tall - round);
    vec![
        ("cylinder", Some(r), vec![[r, 0.0], [r, low]]),
        (
            "torus",
            Some(round),
            arc([r - round, low], round, 0.0, 90.0),
        ),
    ]
}

/// From the frame of a feature, with its axis along Z, to that of the side `up`.
fn turned(up: V, [x, y, z]: V) -> V {
    match up {
        [1.0, _, _] => [z, x, y],
        [-1.0, _, _] => [-z, y, x],
        [_, 1.0, _] => [y, z, x],
        [_, -1.0, _] => [x, -z, y],
        [_, _, -1.0] => [y, x, -z],
        _ => [x, y, z],
    }
}

fn face(id: usize, kind: &str, normal: V, polygons: &[Vec<V>]) -> Face {
    let mut f = Face {
        id,
        kind: kind.into(),
        area: 0.0,
        normal,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices: Vec::new(),
        triangles: Vec::new(),
    };
    cover(&mut f, polygons);
    f
}

/// Adds the polygons to the mesh of the face.
fn cover(f: &mut Face, polygons: &[Vec<V>]) {
    for p in polygons {
        let ids: Vec<usize> = p.iter().map(|v| corner(f, *v)).collect();
        for i in 1..ids.len() - 1 {
            let t = [ids[0], ids[i], ids[i + 1]];
            if t[0] != t[1] && t[1] != t[2] && t[2] != t[0] {
                f.triangles.push(t);
            }
        }
    }
    let twice = |t: &[usize; 3]| {
        let [a, b, c] = t.map(|i| f.vertices[i]);
        len(cross(sub(b, a), sub(c, a)))
    };
    f.area = f.triangles.iter().map(twice).sum::<f64>() / 2.0;
}

fn corner(f: &mut Face, v: V) -> usize {
    let same = |w: &V| len(sub(*w, v)) < 1e-9;
    f.vertices.iter().position(same).unwrap_or_else(|| {
        f.vertices.push(v);
        f.vertices.len() - 1
    })
}

/// The middle of the side `up` of a block of `size`, moved by `by` in that side.
fn middle(size: V, up: V, [x, y]: P) -> V {
    let centre = scale(size, 0.5);
    let out = [0, 1, 2].map(|k| up[k] * centre[k]);
    add(add(centre, out), turned(up, [x, y, 0.0]))
}

/// Half the side of the square about a feature that is meshed with it.
fn half(round: &Round) -> f64 {
    let radii = round.faces.iter().flat_map(|f| &f.2).map(|p| p[0]);
    radii.fold(0.0, f64::max) + 1.0
}

/// A block of `size` without the boxes `cut`, and with the features `rounds`. The square about a feature, which
/// is 1 mm larger than it on each side, lies in the side and clear of the cuts.
pub fn block(size: V, cut: &[Box3], rounds: &[Round]) -> Brep {
    // An empty box cuts nothing, and the grid of the block gets its lines: the square about a feature.
    let squares = rounds.iter().map(|r| {
        let (at, wide) = (middle(size, r.up, r.by), half(r));
        let to = [0, 1, 2].map(|k| if r.up[k] == 0.0 { wide } else { 0.0 });
        [sub(at, to), add(at, to)]
    });
    let all: Vec<Box3> = cut.iter().copied().chain(squares).collect();
    let mut b = cells::without(size, &all);
    for r in rounds {
        put(&mut b, middle(size, r.up, r.by), r);
    }
    let tetrahedron = |f: &Face, t: &[usize; 3]| {
        let [a, b, c] = t.map(|i| f.vertices[i]);
        dot(a, cross(b, c)) / 6.0
    };
    let of = |f: &Face| f.triangles.iter().map(|t| tetrahedron(f, t)).sum::<f64>();
    b.volume = b.faces.iter().map(of).sum();
    b
}

fn put(b: &mut Brep, at: V, round: &Round) {
    const STEPS: usize = 48;
    let (up, wide) = (round.up, half(round));
    let to = |v: V| add(at, turned(up, v));
    let ring = |[r, z]: P| -> Vec<V> {
        let angle = |i: usize| (i as f64 * 360.0 / STEPS as f64).to_radians();
        let point = |i: usize| to([r * angle(i).cos(), r * angle(i).sin(), z]);
        (0..STEPS).map(point).collect()
    };
    let band = |low: &[V], high: &[V]| -> Vec<Vec<V>> {
        let next = |i: usize| (i + 1) % STEPS;
        let quad = |i: usize| vec![low[i], low[next(i)], high[next(i)], high[i]];
        (0..STEPS).map(quad).collect()
    };
    // The side: its square about the feature goes, and comes back with the hole that the feature fills.
    let in_square = |f: &Face, t: &[usize; 3]| {
        let sum = t.iter().fold([0.0; 3], |s, i| add(s, f.vertices[*i]));
        let off = sub(scale(sum, 1.0 / 3.0), at);
        off.iter().all(|x| x.abs() < wide) && dot(off, up).abs() < 1e-6
    };
    let side = b.faces.iter_mut().find(|f| {
        let there = f.triangles.iter().any(|t| in_square(f, t));
        f.kind == "plane" && dot(f.normal, up) > 0.5 && there
    });
    let side = side.expect("the side of the feature");
    let own = side.clone();
    side.triangles.retain(|t| !in_square(&own, t));
    let base = ring(round.faces[0].2[0]);
    let out: Vec<V> = (base.iter())
        .map(|v| {
            let off = sub(*v, at);
            let far = off.iter().fold(0.0, |m: f64, x| m.max(x.abs()));
            add(at, scale(off, wide / far))
        })
        .collect();
    cover(side, &band(&out, &base));
    let mut last = side.id;
    let join = |edges: &mut Vec<Edge>, faces: [usize; 2], ring: &[V]| {
        for i in 0..STEPS {
            let (a, b) = (ring[i], ring[(i + 1) % STEPS]);
            edges.push(Edge {
                faces: faces.to_vec(),
                line: false,
                a,
                b,
                mid: scale(add(a, b), 0.5),
                normals: None,
            });
        }
    };
    for (kind, radius, line) in &round.faces {
        let id = b.faces.len();
        let rings: Vec<Vec<V>> = line.iter().map(|p| ring(*p)).collect();
        let quads: Vec<_> = rings.windows(2).flat_map(|w| band(&w[0], &w[1])).collect();
        let mut f = face(id, kind, turned(up, [1.0, 0.0, 0.0]), &quads);
        let is_pocket = line.iter().any(|p| p[1] < 0.0);
        (f.axis, f.origin, f.radius) = (Some(up), Some(at), *radius);
        f.concave = Some(is_pocket);
        join(&mut b.edges, [last, id], &rings[0]);
        b.faces.push(f);
        last = id;
    }
    let end = round.faces.last().and_then(|f| f.2.last());
    let end = *end.expect("a line");
    if end[0] > 1e-9 {
        let (id, ring) = (b.faces.len(), ring(end));
        let mut f = face(id, "plane", up, std::slice::from_ref(&ring));
        f.origin = Some(ring[0]);
        join(&mut b.edges, [last, id], &ring);
        b.faces.push(f);
    }
}
