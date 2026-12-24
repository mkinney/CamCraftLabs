//! Finds the faces of a triangle solid (stl.rs): flat faces, round (cylinder) faces and the other
//! smooth faces, and the edges between them, as the B-rep facts that the checks read.
//! - A flat face grows from its largest triangle over neighbours in the same plane.
//! - A round face is three or more flat strips whose corners lie on one circle about the axis that
//!   they bend round (round.rs).
//! - Strips that bend by small steps and fit no circle (a cone, a ball, a freeform wall) are one
//!   smooth face of kind `other`.
//!
//! Provenance: our own geometry.

use crate::round;
use crate::stl::Solid;
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// Two triangles within this angle (degrees) can lie in one flat face: below the smallest draft
/// step of the rules (0.5 degree).
const FLAT_DEG: f64 = 0.3;
/// Neighbouring strips of one round or smooth face bend by at most this much (degrees); a
/// twelve-sided circle still reads as round, an eight-sided prism as flat faces.
pub const STEP_DEG: f64 = 35.0;
/// Two strips of one smooth face differ in width by at most this factor: a wide flat wall beside
/// the first strip of a rounding stays a flat face.
const WIDTH_RATIO: f64 = 3.0;
/// Two faces narrower than this (mm) that bend by at most `NARROW_DEG` are strips of a fine mesh,
/// however far they reach: a strip that runs round a corner reaches further than it is wide.
const NARROW: f64 = 0.1;
const NARROW_DEG: f64 = 5.0;

/// The flat faces as a label for each triangle, and what round.rs needs to know of them.
pub struct Flats {
    pub of: Vec<usize>,
    pub n: Vec<V>,
    pub tris: Vec<Vec<usize>>,
}

/// One face to write: its triangles and what is known of its shape.
pub enum Shape {
    Plane,
    Round {
        axis: V,
        origin: V,
        radius: f64,
        concave: bool,
    },
    Other,
}

pub fn brep(s: &Solid) -> Brep {
    let flats = flats(s);
    let mut face: Vec<Option<usize>> = vec![None; s.t.len()];
    let mut shapes: Vec<Shape> = Vec::new();
    for c in round::find(s, &flats) {
        for &t in &c.tris {
            face[t] = Some(shapes.len());
        }
        shapes.push(Shape::Round {
            axis: c.axis,
            origin: c.origin,
            radius: c.radius,
            concave: c.concave,
        });
    }
    for group in smooth(s, &flats, &face) {
        let free: Vec<usize> = group
            .iter()
            .flat_map(|&f| flats.tris[f].iter().copied())
            .filter(|&t| face[t].is_none())
            .collect();
        if free.is_empty() {
            continue;
        }
        for t in free {
            face[t] = Some(shapes.len());
        }
        shapes.push(if group.len() > 1 {
            Shape::Other
        } else {
            Shape::Plane
        });
    }
    let face: Vec<usize> = face.into_iter().map(|f| f.unwrap_or(0)).collect();
    let faces = faces(s, &face, &shapes);
    let edges = edges(s, &face, &shapes);
    Brep {
        volume: s.volume,
        faces,
        edges,
    }
}

/// Grows the flat faces, from the largest free triangle each time.
fn flats(s: &Solid) -> Flats {
    let tol = 3.0 * s.weld;
    let mut order: Vec<usize> = (0..s.t.len()).collect();
    order.sort_by(|a, b| s.area[*b].total_cmp(&s.area[*a]));
    let mut out = Flats {
        of: vec![usize::MAX; s.t.len()],
        n: Vec::new(),
        tris: Vec::new(),
    };
    for seed in order {
        if out.of[seed] != usize::MAX {
            continue;
        }
        let (n, o) = (s.n[seed], s.v[s.t[seed][0]]);
        let id = out.n.len();
        out.of[seed] = id;
        let mut tris = vec![seed];
        let mut i = 0;
        while i < tris.len() {
            for &t in &s.across[tris[i]] {
                let on = s.t[t].iter().all(|&c| dot(sub(s.v[c], o), n).abs() <= tol);
                // A sliver's own normal is noise, by the rounding of its corners over its height;
                // the narrow first strip of a fine rounding leans more than that.
                let height = 2.0 * s.area[t] / longest(s, t);
                let noise = (FLAT_DEG.to_radians() + 0.2 * s.weld / height).min(PI);
                if out.of[t] == usize::MAX && on && dot(s.n[t], n) >= noise.cos() {
                    out.of[t] = id;
                    tris.push(t);
                }
            }
            i += 1;
        }
        out.n.push(n);
        out.tris.push(tris);
    }
    out
}

fn longest(s: &Solid, t: usize) -> f64 {
    let c = s.t[t].map(|i| s.v[i]);
    (0..3)
        .map(|k| len(sub(c[(k + 1) % 3], c[k])))
        .fold(0.0, f64::max)
}

/// True when two flat faces bend into each other by a small step.
pub fn bends(a: V, b: V) -> bool {
    let c = dot(a, b);
    c < FLAT_DEG.to_radians().cos() && c >= STEP_DEG.to_radians().cos()
}

/// How far flat face `f` reaches from the line of one of its sides, in mm.
pub fn reach(s: &Solid, flats: &Flats, f: usize, a: V, b: V) -> f64 {
    let d = unit(sub(b, a));
    flats.tris[f]
        .iter()
        .flat_map(|&t| s.t[t])
        .map(|c| {
            let p = sub(s.v[c], a);
            len(sub(p, scale(d, dot(p, d))))
        })
        .fold(0.0, f64::max)
}

/// The width of flat face `f` as a strip, in mm: twice its area over its border.
fn width(s: &Solid, flats: &Flats, f: usize) -> f64 {
    let (mut area, mut border) = (0.0, 0.0);
    for &t in &flats.tris[f] {
        area += s.area[t];
        for k in (0..3).filter(|&k| flats.of[s.across[t][k]] != f) {
            border += len(sub(s.v[s.t[t][(k + 1) % 3]], s.v[s.t[t][k]]));
        }
    }
    2.0 * area / border
}

/// The flat faces that are not all taken by round faces, in groups: three or more strips that bend
/// into each other by small steps are one smooth face; every other flat face stands alone.
fn smooth(s: &Solid, flats: &Flats, taken: &[Option<usize>]) -> Vec<Vec<usize>> {
    let mut root: Vec<usize> = (0..flats.n.len()).collect();
    fn find(root: &mut [usize], mut i: usize) -> usize {
        while root[i] != i {
            root[i] = root[root[i]];
            i = root[i];
        }
        i
    }
    for t in 0..s.t.len() {
        for k in 0..3 {
            let u = s.across[t][k];
            let (f, g) = (flats.of[t], flats.of[u]);
            if f >= g || taken[t].is_some() || taken[u].is_some() || !bends(flats.n[f], flats.n[g])
            {
                continue;
            }
            let (a, b) = (s.v[s.t[t][k]], s.v[s.t[t][(k + 1) % 3]]);
            let (x, y) = (reach(s, flats, f, a, b), reach(s, flats, g, a, b));
            let fine = dot(flats.n[f], flats.n[g]) > NARROW_DEG.to_radians().cos()
                && width(s, flats, f).max(width(s, flats, g)) < NARROW;
            if fine || x.max(y) <= WIDTH_RATIO * x.min(y) {
                let (p, q) = (find(&mut root, f), find(&mut root, g));
                root[p] = q;
            }
        }
    }
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for f in 0..flats.n.len() {
        groups.entry(find(&mut root, f)).or_default().push(f);
    }
    groups
        .into_values()
        .flat_map(|g| {
            if g.len() >= 3 {
                vec![g]
            } else {
                g.into_iter().map(|f| vec![f]).collect()
            }
        })
        .collect()
}

fn faces(s: &Solid, face: &[usize], shapes: &[Shape]) -> Vec<Face> {
    let mut tris: Vec<Vec<usize>> = vec![Vec::new(); shapes.len()];
    for (t, &f) in face.iter().enumerate() {
        tris[f].push(t);
    }
    shapes
        .iter()
        .zip(&tris)
        .enumerate()
        .map(|(id, (shape, tris))| {
            let mut own: BTreeMap<usize, usize> = BTreeMap::new();
            let mut vertices = Vec::new();
            let triangles = tris
                .iter()
                .map(|&t| {
                    s.t[t].map(|c| {
                        *own.entry(c).or_insert_with(|| {
                            vertices.push(s.v[c]);
                            vertices.len() - 1
                        })
                    })
                })
                .collect();
            let sum = tris
                .iter()
                .fold([0.0; 3], |m, &t| add(m, scale(s.n[t], s.area[t])));
            let big = tris
                .iter()
                .copied()
                .max_by(|a, b| s.area[*a].total_cmp(&s.area[*b]))
                .map_or([0.0; 3], |t| s.n[t]);
            let mut f = Face {
                tolerance: 0.0,
                id,
                kind: "other".into(),
                area: tris.iter().map(|&t| s.area[t]).sum(),
                normal: big,
                origin: None,
                axis: None,
                radius: None,
                concave: None,
                vertices,
                triangles,
            };
            match shape {
                Shape::Plane => {
                    f.kind = "plane".into();
                    f.normal = unit(sum);
                    f.origin = f.vertices.first().copied();
                }
                Shape::Round {
                    axis,
                    origin,
                    radius,
                    concave,
                } => {
                    f.kind = "cylinder".into();
                    f.axis = Some(*axis);
                    f.origin = Some(*origin);
                    f.radius = Some(*radius);
                    f.concave = Some(*concave);
                }
                Shape::Other => {}
            }
            f
        })
        .collect()
}

/// The triangle sides between two faces, for each pair of faces.
type Sides = BTreeMap<(usize, usize), Vec<(usize, usize)>>;

/// The edges between two faces: their shared triangle sides, joined into chains.
fn edges(s: &Solid, face: &[usize], shapes: &[Shape]) -> Vec<Edge> {
    let mut sides: Sides = BTreeMap::new();
    let mut step: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    for t in 0..s.t.len() {
        for k in 0..3 {
            let u = s.across[t][k];
            let (f, g) = (face[t], face[u]);
            if f < g {
                sides
                    .entry((f, g))
                    .or_default()
                    .push((s.t[t][k], s.t[t][(k + 1) % 3]));
                let c = dot(s.n[t], s.n[u]);
                let least = step.entry((f, g)).or_insert(1.0);
                *least = least.min(c);
            }
        }
    }
    let smooth = STEP_DEG.to_radians().cos();
    let mut out = Vec::new();
    for ((f, g), list) in sides {
        // Where a smooth face runs into its neighbour the triangles bend by a small step: that is
        // the mesh, not a corner of the part, so it is no edge.
        let other = |i: usize| matches!(shapes[i], Shape::Other);
        if (other(f) || other(g)) && step.get(&(f, g)).is_some_and(|c| *c > smooth) {
            continue;
        }
        for chain in chains(&list) {
            let p: Vec<V> = chain.iter().map(|&i| s.v[i]).collect();
            let (Some(&a), Some(&b)) = (p.first(), p.last()) else {
                continue;
            };
            let d = unit(sub(b, a));
            let line = len(sub(b, a)) > s.weld
                && p.iter().all(|q| len(cross(sub(*q, a), d)) <= 3.0 * s.weld);
            let mid = if line {
                scale(add(a, b), 0.5)
            } else {
                middle(&p)
            };
            out.push(Edge {
                faces: vec![f, g],
                line,
                a,
                b,
                mid,
                normals: None,
            });
        }
    }
    out
}

/// The middle of the side at half the length of a chain: a short side at its end (one triangle of
/// the blend beside a long strip) does not stand for the edge.
fn middle(p: &[V]) -> V {
    let side = |w: &[V]| len(sub(w[1], w[0]));
    let mut left = 0.5 * p.windows(2).map(side).sum::<f64>();
    for w in p.windows(2) {
        left -= side(w);
        if left <= 0.0 {
            return scale(add(w[0], w[1]), 0.5);
        }
    }
    p.last().copied().unwrap_or([0.0; 3])
}

/// Joins sides into chains of corners (two or more each). A chain ends where the sides fork or stop.
fn chains(sides: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut at: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, (a, b)) in sides.iter().enumerate() {
        at.entry(*a).or_default().push(i);
        at.entry(*b).or_default().push(i);
    }
    let mut used = vec![false; sides.len()];
    let mut out = Vec::new();
    let mut walk = |start: usize, first: usize, used: &mut Vec<bool>| {
        let mut chain = vec![start];
        let (mut p, mut i) = (start, first);
        loop {
            used[i] = true;
            let (a, b) = sides[i];
            p = if a == p { b } else { a };
            chain.push(p);
            let next = at.get(&p).filter(|x| x.len() == 2);
            match next.and_then(|x| x.iter().copied().find(|&j| !used[j])) {
                Some(j) => i = j,
                None => break,
            }
        }
        out.push(chain);
    };
    for (p, list) in &at {
        if list.len() != 2 {
            for &i in list {
                if !used[i] {
                    walk(*p, i, &mut used);
                }
            }
        }
    }
    for i in 0..sides.len() {
        if !used[i] {
            walk(sides[i].0, i, &mut used);
        }
    }
    out
}
