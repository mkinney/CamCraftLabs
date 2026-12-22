//! Real steps in the wall that the samples of MOLD-WALL-UNIFORM miss (CamCraftLabs#967). A short
//! step, or one only a little over the measuring tolerance, counts from two samples very near to each
//! other, and whether a pair stands so near is the luck of the samples. The samples that the other
//! rules use have their own luck, so a step that they find is looked at here.
//! Provenance: our own geometry, on the measures of `sample`.

use crate::refine::{Grid, Step, steps, tolerance};
use crate::sample::{Field, WALL_OPPOSITE, dist};
use machinability::geom::{Mesh, Sample, V, add, dot, scale, sub};

/// Two points are on one flat when neither is more than this (mm) above the other.
const FLAT_MM: f64 = 1e-3;

/// The wall at `p`, a point of a surface with the outward normal `n`.
fn wall(mesh: &Mesh, p: V, n: V) -> Option<f64> {
    let (t, k) = mesh.hit(add(p, scale(n, -FLAT_MM)), scale(n, -1.0))?;
    let faces_back = dot(n, mesh.tris.get(k)?.n) <= WALL_OPPOSITE;
    faces_back.then_some(t + FLAT_MM)
}

/// True when the wall changes between the points `a` and `b` of one flat with the normal `n` by more
/// than the measuring tolerance, over less than `taper` times the change: the test of the rule,
/// with rays from the flat itself. No sample of a curved face has a part in it, so it is exact.
fn changes(mesh: &Mesh, n: V, (a, b): (V, V), taper: f64) -> bool {
    if dot(n, sub(a, b)).abs() > FLAT_MM {
        return false;
    }
    let (Some(ta), Some(tb)) = (wall(mesh, a, n), wall(mesh, b, n)) else {
        return false;
    };
    let change = (ta - tb).abs();
    change > tolerance(ta.min(tb)) && dist(a, b) < taper * change
}

/// Adds to `found` the steps on a flat that the samples of `normal` show and that have no step of
/// `found` within `reach` mm.
pub(crate) fn add_missed(
    mesh: &Mesh,
    normal: &Field,
    (taper, top, reach): (f64, f64, f64),
    found: &mut (Field, Vec<Step>),
) {
    let (field, pairs) = found;
    let middle = |f: &Field, s: &Step| scale(add(f.samples[s.0].p, f.samples[s.1].p), 0.5);
    let mids: Vec<V> = pairs.iter().map(|s| middle(field, s)).collect();
    let grid = Grid::new(mids.iter().copied().enumerate(), reach);
    for step in steps(normal, taper, top) {
        let at = middle(normal, &step);
        let near = grid.around(at, reach);
        if near.into_iter().any(|k| dist(mids[k], at) <= reach) {
            continue;
        }
        let (i, j, change, d) = step;
        let (a, b): (&Sample, &Sample) = (&normal.samples[i], &normal.samples[j]);
        // Seen from the side with the step, the two points are not on one flat; the points
        // across the wall from them are, when that side is flat.
        let across = |k: usize, sm: &Sample| {
            let t = normal.wall(k).unwrap_or(0.0);
            add(sm.p, scale(a.n, -t))
        };
        let back = scale(a.n, -1.0);
        if dot(a.n, b.n) > 1.0 - 1e-9
            && (changes(mesh, a.n, (a.p, b.p), taper)
                || changes(mesh, back, (across(i, a), across(j, b)), taper))
        {
            let first = field.samples.len();
            for k in [i, j] {
                field.samples.push(normal.samples[k]);
                field.ray.push(normal.ray[k]);
                field.facing.push(normal.facing[k]);
                field.back.push(normal.back[k]);
                field.ball.push(normal.ball[k]);
            }
            pairs.push((first, first + 1, change, d));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use machinability::geom::{cross, len, unit};

    /// A wall 40 wide in Y, flat at z 0, with its other side through these points in X and Z.
    fn slab(top: &[[f64; 2]]) -> Mesh {
        let mut mesh = Mesh::default();
        let mut quad = |q: [V; 4]| {
            for [a, b, c] in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                let n = cross(sub(b, a), sub(c, a));
                mesh.tris.push(machinability::geom::Tri {
                    a,
                    b,
                    c,
                    n: unit(n),
                    face: 0,
                    area: len(n) / 2.0,
                });
            }
        };
        for w in top.windows(2) {
            let ([x, z], [u, v]) = (w[0], w[1]);
            quad([[x, 0.0, z], [u, 0.0, v], [u, 40.0, v], [x, 40.0, z]]);
        }
        let end = top[top.len() - 1][0];
        quad([
            [0.0, 0.0, 0.0],
            [0.0, 40.0, 0.0],
            [end, 40.0, 0.0],
            [end, 0.0, 0.0],
        ]);
        mesh
    }

    #[test]
    fn a_steep_change_counts_and_a_gentle_one_does_not() {
        let (n, a, b) = ([0.0, 0.0, -1.0], [9.0, 20.1, 0.0], [11.0, 20.1, 0.0]);
        let counts = |top: &[[f64; 2]], a, b| changes(&slab(top), n, (a, b), 3.0);
        let step = [[0.0, 2.0], [10.0, 2.0], [10.01, 2.8], [20.0, 2.8]];
        assert!(counts(&step, a, b));
        // The change of 1 mm needs 3 mm, not 2.
        let short = [[0.0, 2.0], [9.0, 2.0], [11.0, 3.0], [20.0, 3.0]];
        assert!(counts(&short, a, b));
        let long = [[0.0, 2.0], [8.0, 2.0], [12.0, 3.0], [20.0, 3.0]];
        assert!(!counts(&long, a, b));
    }
}
