//! Where silicone can run to round a part that stands on its board, for the demolding stretch
//! (stretch.rs, CamCraftLabs#1219). The empty space on one side of an unbroken surface hangs
//! together, however narrow or winding it is. So the surface is parted along the board, and a
//! piece of it that is joined to the outside, by the surface itself or by a free line of sight,
//! gets silicone. A recess that the board closes and a sealed hollow are joined to nothing.
//! Where two bodies touch there is no empty space: the surface is parted along the outline of
//! the joint too (stretch_joint.rs), so a hollow that a touching body closes is joined to nothing
//! (CamCraftLabs#1275).
//! Provenance: our own geometry; the joined sets are the textbook union-find.

use crate::stretch::LEAST_DEPTH_MM;
use crate::stretch_joint::{Joint, boxes_meet};
use crate::stretch_section::Sets;
use crate::topo::closest_on_triangle;
use machinability::geom::{Mesh, V, add, dot, len, scale, sub, unit};
use std::cell::OnceCell;
use std::collections::HashMap;

/// Corners closer together than this are one corner, mm.
const SAME_MM: f64 = 1e-3;
/// A corner no further than this from the last height lies on the board, mm.
const ON_BOARD_MM: f64 = 1e-2;
/// A line of sight starts this far off its face, mm.
const OFF_MM: f64 = 1e-3;

/// For each triangle of the mesh, and for each open piece of a triangle that lies in a joint of
/// two bodies, whether silicone reaches the space in front of it.
pub(crate) struct Space {
    open: Vec<bool>,
    joint: Joint,
}

/// The number of open piece `k` in the sets: after the triangles and the outside.
fn piece(mesh: &Mesh, k: usize) -> usize {
    mesh.tris.len() + 1 + k
}

impl Space {
    /// `board` is the height of the board along `out`, when there is one; `u` and `v` are level.
    pub fn new(mesh: &Mesh, board: Option<f64>, (u, v, out): (V, V, V)) -> Space {
        let joint = Joint::new(mesh);
        let outside = mesh.tris.len();
        let mut sets = Sets::new(piece(mesh, joint.pieces.len()));
        let on_board = |p: V| board.is_some_and(|h| h - dot(p, out) < ON_BOARD_MM);
        join_corners(mesh, &joint, on_board, &mut sets);
        join_pieces(mesh, &joint, on_board, &mut sets);
        let ways = [scale(out, -1.0), u, scale(u, -1.0), v, scale(v, -1.0)];
        let mut look = |own: usize, middle: V, n: V| {
            let start = add(middle, scale(n, OFF_MM));
            // The face's own way, level where it looks at the board: a line never goes through it.
            let level = sub(n, scale(out, dot(n, out).max(0.0)));
            for way in ways.into_iter().chain([unit(level)]) {
                if dot(way, n) < 0.1 {
                    continue;
                }
                match mesh.hit(start, way) {
                    None => sets.join(own, outside),
                    // A face met from behind: the line began in the material of a second body.
                    Some((far, j)) if dot(mesh.tris[j].n, way) < 0.0 => {
                        if joint.of(j).is_none() {
                            sets.join(own, j);
                        }
                        for k in joint.at(j, add(start, scale(way, far))) {
                            sets.join(own, piece(mesh, k));
                        }
                    }
                    Some(_) => {}
                }
            }
        };
        for (i, t) in mesh.tris.iter().enumerate() {
            if joint.of(i).is_none() {
                look(i, scale(add(t.a, add(t.b, t.c)), 1.0 / 3.0), t.n);
            }
        }
        for (k, (i, ring)) in joint.pieces.iter().enumerate() {
            let sum = ring.iter().fold([0.0; 3], |s, p| add(s, *p));
            let middle = scale(sum, 1.0 / ring.len() as f64);
            look(piece(mesh, k), middle, mesh.tris[*i].n);
        }
        let open = sets.root(outside);
        let all = 0..piece(mesh, joint.pieces.len());
        Space {
            open: all.map(|i| sets.root(i) == open).collect(),
            joint,
        }
    }

    /// True when silicone reaches the point `p` of the surface, whose normal is `n`.
    pub fn reaches(&self, mesh: &Mesh, p: V, n: V) -> bool {
        // The triangle that the point lies on is the first one behind it.
        let own = mesh.hit(add(p, scale(n, OFF_MM)), scale(n, -1.0));
        let open = |i: usize| self.open.get(i).copied().unwrap_or(true);
        match own {
            // A point that is not found again keeps its finding.
            None => true,
            Some((_, i)) if self.joint.of(i).is_none() => open(i),
            // In the joint itself there is no silicone.
            Some((_, i)) if self.joint.holds(mesh, i, p) => false,
            Some((_, i)) => self.joint.at(i, p).any(|k| open(piece(mesh, k))),
        }
    }
}

/// How silicone comes to a place on the part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Comes {
    /// From beside or above the part: also with the part on a board.
    Beside,
    /// Only from under the part: a board closes this place.
    Below,
    Never,
}

/// True when silicone on the surface at `p`, whose normal is `n`, can go straight along `way` past
/// the part. It is looked at `LEAST_DEPTH_MM` off the surface, and in a narrower slot in its middle.
pub(crate) fn leaves(mesh: &Mesh, p: V, n: V, way: V) -> bool {
    let near = add(p, scale(n, OFF_MM));
    let across = mesh.hit(near, n).map_or(f64::MAX, |(far, _)| far);
    let start = add(near, scale(n, LEAST_DEPTH_MM.min(across / 2.0)));
    !mesh.blocked(start, way)
}

/// The space round the part with a board at its opening and with none. Each is worked out when it
/// is first asked for.
pub(crate) struct Spaces<'a> {
    mesh: &'a Mesh,
    opening: f64,
    frame: (V, V, V),
    with_board: OnceCell<Space>,
    open_below: OnceCell<Space>,
}

impl<'a> Spaces<'a> {
    pub fn new(mesh: &'a Mesh, opening: f64, frame: (V, V, V)) -> Spaces<'a> {
        Spaces {
            mesh,
            opening,
            frame,
            with_board: OnceCell::new(),
            open_below: OnceCell::new(),
        }
    }

    /// How silicone comes to the point `p` of the surface, whose normal is `n`.
    pub fn comes(&self, p: V, n: V) -> Comes {
        let space = |board| Space::new(self.mesh, board, self.frame);
        let with_board = self.with_board.get_or_init(|| space(Some(self.opening)));
        if with_board.reaches(self.mesh, p, n) {
            return Comes::Beside;
        }
        let open_below = self.open_below.get_or_init(|| space(None));
        if open_below.reaches(self.mesh, p, n) {
            Comes::Below
        } else {
            Comes::Never
        }
    }
}

/// Joins the triangles that share a corner which does not lie on the board. A triangle in a joint
/// of two bodies is joined by its open pieces only.
fn join_corners(mesh: &Mesh, joint: &Joint, on_board: impl Fn(V) -> bool, sets: &mut Sets) {
    let mut seen: HashMap<[i64; 3], Vec<(V, usize)>> = HashMap::new();
    for (i, t) in mesh.tris.iter().enumerate() {
        if joint.of(i).is_some() {
            continue;
        }
        for p in [t.a, t.b, t.c] {
            if on_board(p) {
                continue;
            }
            let cell = p.map(|x| (x / SAME_MM).floor() as i64);
            let mut known = false;
            for k in 0..27 {
                let near = [k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1];
                let at = [0, 1, 2].map(|a| cell[a] + near[a]);
                for (q, j) in seen.get(&at).into_iter().flatten() {
                    let d = sub(p, *q);
                    if dot(d, d) <= SAME_MM * SAME_MM {
                        sets.join(i, *j);
                        known |= p == *q;
                    }
                }
            }
            if !known {
                seen.entry(cell).or_default().push((p, i));
            }
        }
    }
}

/// Joins each open piece of a triangle in a joint to the triangles and the pieces that it meets
/// off the board. The outline of a joint runs across the triangles, so a corner of the one may
/// lie anywhere on the other.
fn join_pieces(mesh: &Mesh, joint: &Joint, on_board: impl Fn(V) -> bool, sets: &mut Sets) {
    for (i, own) in mesh.tris.iter().enumerate() {
        let Some(pieces) = joint.of(i).filter(|k| !k.is_empty()) else {
            continue;
        };
        for (j, t) in mesh.tris.iter().enumerate() {
            if !boxes_meet(own, t) {
                continue;
            }
            // The pieces of `own` that a corner of the other lies on.
            let mut meet = |other: usize, corners: &[V]| {
                for p in corners.iter().filter(|p| !on_board(**p)) {
                    for k in joint.at(i, *p) {
                        sets.join(other, piece(mesh, k));
                    }
                }
            };
            if let Some(others) = joint.of(j) {
                for k in others {
                    meet(piece(mesh, *k), &joint.pieces[*k].1);
                }
                continue;
            }
            meet(j, &[t.a, t.b, t.c]);
            for k in pieces {
                let on_t = |p: &V| len(sub(*p, closest_on_triangle(*p, t.a, t.b, t.c))) <= SAME_MM;
                if joint.pieces[*k].1.iter().any(|p| !on_board(*p) && on_t(p)) {
                    sets.join(j, piece(mesh, *k));
                }
            }
        }
    }
}
