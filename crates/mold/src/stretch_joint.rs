//! Where two bodies of a part touch (stretch_space.rs, CamCraftLabs#1275). A triangle lies in the
//! joint over the area where another triangle lies on it, facing the other way: the material of
//! the two bodies is on both sides, and no silicone gets in between. The rest of the triangle is
//! open, and is kept as convex pieces.
//! Provenance: our own geometry; a convex polygon cut by a line is the textbook clipping of
//! Sutherland and Hodgman (1974).

use crate::stretch_section::{P, turn};
use crate::topo::closest_on_triangle;
use machinability::geom::{Mesh, Tri, V, add, cross, dot, len, scale, sub, unit};
use std::collections::HashMap;

/// Two faces no further apart than this touch; a strip narrower than this is not open, mm.
const JOINT_MM: f64 = 1e-3;
/// Faces in contact look straight at each other: the cosine between their normals is below this
/// (within 2.6 degrees). The distance over the whole of the shared area decides.
const FACING: f64 = -0.999;
/// The step of the table of normals: wider than two facing normals can differ.
const NORMAL_STEP: f64 = 0.05;

/// The open pieces of the triangles that lie in a joint, in whole or in part.
pub(crate) struct Joint {
    /// The triangle and the corners of each piece.
    pub pieces: Vec<(usize, Vec<V>)>,
    /// For each triangle in a joint, the numbers of its open pieces; none when all of it touches.
    of: HashMap<usize, Vec<usize>>,
    /// For each triangle in a joint, the triangles that lie on it.
    on: HashMap<usize, Vec<usize>>,
}

impl Joint {
    pub fn new(mesh: &Mesh) -> Joint {
        let mut joint = Joint {
            pieces: Vec::new(),
            of: HashMap::new(),
            on: HashMap::new(),
        };
        let cell = |n: V| n.map(|x| (x / NORMAL_STEP).floor() as i64);
        let mut facing: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
        for (i, t) in mesh.tris.iter().enumerate() {
            facing.entry(cell(t.n)).or_default().push(i);
        }
        for (i, t) in mesh.tris.iter().enumerate() {
            let c = cell(scale(t.n, -1.0));
            let near = (0..27).map(|k| [k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1]);
            let others = near.filter_map(|d| facing.get(&[0, 1, 2].map(|a| c[a] + d[a])));
            let near = others.flatten().map(|j| (*j, &mesh.tris[*j]));
            let (open, on) = open_part(t, near.filter(|(_, u)| boxes_meet(t, u)));
            if on.is_empty() {
                continue;
            }
            joint.on.insert(i, on);
            let first = joint.pieces.len();
            joint.pieces.extend(open.into_iter().map(|p| (i, p)));
            joint.of.insert(i, (first..joint.pieces.len()).collect());
        }
        joint
    }

    /// The open pieces of triangle `i`, or nothing when no part of it lies in a joint.
    pub fn of(&self, i: usize) -> Option<&[usize]> {
        self.of.get(&i).map(Vec::as_slice)
    }

    /// True when the point `p` of triangle `i` lies in a joint or on its outline.
    pub fn holds(&self, mesh: &Mesh, i: usize, p: V) -> bool {
        let on = self
            .on
            .get(&i)
            .into_iter()
            .flatten()
            .map(|j| &mesh.tris[*j]);
        on.into_iter()
            .any(|u| len(sub(p, closest_on_triangle(p, u.a, u.b, u.c))) <= JOINT_MM)
    }

    /// The open pieces of triangle `i` that the point `p` lies on.
    pub fn at(&self, i: usize, p: V) -> impl Iterator<Item = usize> + '_ {
        let own = self.of(i).unwrap_or_default().iter().copied();
        own.filter(move |k| {
            let ring = &self.pieces[*k].1;
            ring.windows(2)
                .skip(1)
                .any(|s| len(sub(p, closest_on_triangle(p, ring[0], s[0], s[1]))) <= JOINT_MM)
        })
    }
}

/// True when the boxes round both triangles meet.
pub(crate) fn boxes_meet(t: &Tri, u: &Tri) -> bool {
    (0..3).all(|k| {
        let ends = |t: &Tri| {
            let x = [t.a[k], t.b[k], t.c[k]];
            (x[0].min(x[1]).min(x[2]), x[0].max(x[1]).max(x[2]))
        };
        let ((lo, hi), (from, to)) = (ends(t), ends(u));
        lo <= to + JOINT_MM && from <= hi + JOINT_MM
    })
}

/// What is left of `t` where none of the `others` lies on it, and those of them that do.
fn open_part<'a>(
    t: &Tri,
    others: impl Iterator<Item = (usize, &'a Tri)>,
) -> (Vec<Vec<V>>, Vec<usize>) {
    let e = unit(sub(t.b, t.a));
    let f = cross(t.n, e);
    let flat = |p: V| [dot(sub(p, t.a), e), dot(sub(p, t.a), f)];
    let solid = |p: P| add(t.a, add(scale(e, p[0]), scale(f, p[1])));
    let whole = [t.a, t.b, t.c].map(flat).to_vec();
    let mut open = vec![whole.clone()];
    let mut on = Vec::new();
    for (j, u) in others.filter(|(_, u)| dot(u.n, t.n) < FACING) {
        // Seen from `t` the corners of `u` run the other way round.
        let ring = [u.a, u.c, u.b].map(flat);
        let sides = [(0, 1), (1, 2), (2, 0)].map(|(a, b)| (ring[a], ring[b]));
        let shared = sides
            .iter()
            .fold(whole.clone(), |p, (a, b)| cut(&p, *a, *b, 1.0));
        let apart = |p: &P| dot(sub(solid(*p), u.a), u.n).abs() > JOINT_MM;
        if !wide(&shared) || shared.iter().any(apart) {
            continue;
        }
        on.push(j);
        open = open.iter().flat_map(|p| without(p, &sides)).collect();
    }
    let solid = |p: Vec<P>| p.into_iter().map(solid).collect();
    (open.into_iter().map(solid).collect(), on)
}

/// The convex pieces of `p` outside the triangle with these `sides`.
fn without(p: &[P], sides: &[(P, P); 3]) -> Vec<Vec<P>> {
    let mut out = Vec::new();
    let mut rest = p.to_vec();
    for (a, b) in sides {
        out.push(cut(&rest, *a, *b, -1.0));
        rest = cut(&rest, *a, *b, 1.0);
    }
    if !wide(&rest) {
        // The triangle does not lie on this piece, which stays whole.
        return vec![p.to_vec()];
    }
    out.retain(|q| wide(q));
    out
}

/// The part of the convex `p` on one side of the line through `a` and `b`: left for `side` 1,
/// right for -1.
fn cut(p: &[P], a: P, b: P, side: f64) -> Vec<P> {
    let off = |q: P| side * turn(a, b, q);
    let mut out = Vec::with_capacity(p.len() + 1);
    for (q, r) in p.iter().zip(p.iter().cycle().skip(1)) {
        let (here, next) = (off(*q), off(*r));
        if here >= 0.0 {
            out.push(*q);
        }
        if here * next < 0.0 {
            let k = here / (here - next);
            out.push([0, 1].map(|i| q[i] + k * (r[i] - q[i])));
        }
    }
    out
}

/// True when the convex `p` is more than a strip of no width.
fn wide(p: &[P]) -> bool {
    let Some(first) = p.first() else {
        return false;
    };
    let area: f64 = p.windows(2).map(|s| turn(*first, s[0], s[1]) / 2.0).sum();
    let pairs = p.iter().flat_map(|q| p.iter().map(move |r| (q, r)));
    let apart = pairs.map(|(q, r)| (q[0] - r[0]).hypot(q[1] - r[1]));
    let across = apart.fold(0.0, f64::max);
    area > across * JOINT_MM
}
