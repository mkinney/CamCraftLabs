//! A solid turned about the Z axis, whole or with its last quarter missing, whose round faces are
//! each written in the sectors that the test asks for, as STEP text (CamCraftLabs#1651). Our own
//! code; the entities are those of ISO 10303-42, as in the parent module (tests/stepgen).

use crate::stepgen::{P, Step, X, Z};
use std::collections::HashMap;

/// A sector of a round face: its first quarter and how many it has.
pub type Sector = (usize, usize);

/// The edges of the solid: the quarter arcs of each ring and the straight lines between two rings,
/// each written once.
struct Edges {
    corners: Vec<Vec<(usize, P)>>,
    arcs: Vec<Vec<usize>>,
    lines: HashMap<(usize, usize), usize>,
}

impl Edges {
    /// The line of the outline from its point `i`, at the quarter `k`, in that direction.
    fn line(&mut self, s: &mut Step, i: usize, k: usize) -> usize {
        let j = (i + 1) % self.corners.len();
        let k = k % self.corners[i].len();
        let (a, b) = (self.corners[i][k], self.corners[j][k]);
        *self.lines.entry((i, k)).or_insert_with(|| s.line(a, b))
    }
    /// The arcs of the ring `i` over a sector, forwards.
    fn around(&self, i: usize, (from, n): Sector) -> Vec<(usize, bool)> {
        let arcs = &self.arcs[i];
        let count = if arcs.is_empty() { 0 } else { n };
        let arc = |k: usize| (arcs[(from + k) % arcs.len()], true);
        (0..count).map(arc).collect()
    }
}

fn back(mut edges: Vec<(usize, bool)>) -> Vec<(usize, bool)> {
    edges.reverse();
    edges.iter_mut().for_each(|e| e.1 = !e.1);
    edges
}

/// The solid of `outline`, (radius, height) points listed so that the material lies to the left of
/// each line, over `quarters` quarters of a turn (3 or 4). `sectors` gives those of the round face
/// from a point of the outline to the next; `reversed` lists the faces the other way round.
pub fn solid(
    outline: &[(f64, f64)],
    quarters: usize,
    sectors: &dyn Fn(usize) -> Vec<Sector>,
    reversed: bool,
) -> String {
    let mut s = Step::new();
    let n = outline.len();
    let turn: [(f64, f64); 4] = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
    let corners: Vec<Vec<(usize, P)>> = outline
        .iter()
        .map(|&(r, z)| {
            if r == 0.0 {
                let tip = s.vertex([0.0, 0.0, z]);
                return vec![tip; 4];
            }
            let at = |&(x, y): &(f64, f64)| s.vertex([r * x, r * y, z]);
            turn.iter().map(at).collect()
        })
        .collect();
    let arcs: Vec<Vec<usize>> = outline
        .iter()
        .zip(&corners)
        .map(|(&(r, z), c)| {
            let count = if r == 0.0 { 0 } else { quarters };
            let arc = |k: usize| s.arc(c[k], c[(k + 1) % 4], [0.0, 0.0, z], Z, X, r);
            (0..count).map(arc).collect()
        })
        .collect();
    let mut e = Edges {
        corners,
        arcs,
        lines: HashMap::new(),
    };
    let all = (0, quarters);
    let open = quarters < 4;
    let mut faces = Vec::new();
    for i in 0..n {
        let j = (i + 1) % n;
        let ((r0, z0), (r1, z1)) = (outline[i], outline[j]);
        if r0 == 0.0 && r1 == 0.0 {
            continue; // along the axis: no face
        }
        let (dr, dz) = (r1 - r0, z1 - z0);
        if dz == 0.0 {
            let up = dr < 0.0;
            let plane = s.plane([0.0, 0.0, z0], [0.0, 0.0, if up { 1.0 } else { -1.0 }], X);
            // Seen from above, the ring at the larger radius runs forwards.
            let (wide, narrow) = if r0 > r1 { (i, j) } else { (j, i) };
            let (outer, inner) = (e.around(wide, all), back(e.around(narrow, all)));
            let turned = |l: Vec<(usize, bool)>| if up { l } else { back(l) };
            if open {
                let (first, last) = (e.line(&mut s, i, 0), e.line(&mut s, i, quarters));
                let inward = wide == i;
                let mut round = outer;
                round.push((last, inward));
                round.extend(inner);
                round.push((first, !inward));
                faces.push(s.face(plane, true, &turned(round)));
            } else {
                let mut loops = vec![turned(outer)];
                if !inner.is_empty() {
                    loops.push(turned(inner));
                }
                let loops: Vec<&[(usize, bool)]> = loops.iter().map(|l| &l[..]).collect();
                faces.push(s.face_with_holes(plane, true, &loops));
            }
            continue;
        }
        let out = dz > 0.0;
        let (low, high) = if out { (i, j) } else { (j, i) };
        for (from, count) in sectors(i) {
            let surface = if dr == 0.0 {
                s.cylinder([0.0, 0.0, z0], Z, X, r0)
            } else {
                // Placed at its wide end, widening along its own axis.
                let (z, axis) = if (dr > 0.0) == (dz > 0.0) {
                    (z0.max(z1), Z)
                } else {
                    (z0.min(z1), [0.0, 0.0, -1.0])
                };
                s.cone([0.0, 0.0, z], axis, X, r0.max(r1), (dr / dz).abs().atan())
            };
            let (first, last) = (e.line(&mut s, i, from), e.line(&mut s, i, from + count));
            let mut around = e.around(low, (from, count));
            around.push((last, out));
            around.extend(back(e.around(high, (from, count))));
            around.push((first, !out));
            faces.push(s.face(surface, out, &if out { around } else { back(around) }));
        }
    }
    if open {
        // The two flats where the missing quarter was.
        for (k, normal) in [(0, [0.0, -1.0, 0.0]), (quarters, [1.0, 0.0, 0.0])] {
            let round: Vec<(usize, bool)> = (0..n).map(|i| (e.line(&mut s, i, k), true)).collect();
            let flat = s.plane([0.0; 3], normal, Z);
            faces.push(s.face(flat, true, &if k == 0 { round } else { back(round) }));
        }
    }
    if reversed {
        faces.reverse();
    }
    s.text(&faces)
}
