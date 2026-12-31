//! A bend with no radius, laid flat (CamCraftLabs#1629): the skin runs on over the edge where two
//! flat legs meet, on the inside of the bend or on its square outside corner. Without it, the floor
//! of a box whose walls stand square on it is never reached.
//! Provenance: our own geometry. The bend allowance is plain arc length, as in unroll.rs.

use super::laid::Laid;
use super::outline::{End, Flat};
use crate::brep::{Brep, Edge, Face, edge_dir, edge_len};
use crate::corners::is_concave;
use crate::geom::{V, add, dot, scale, sub, unit};
use crate::sheet::Sheet;

/// Whether the edge between the faces `x` and `y` is a bend with no radius, on either skin.
fn is_bend(sh: &Sheet, x: usize, y: usize) -> bool {
    let pair = |p: &[usize]| p == [x, y] || p == [y, x];
    let mut sharp = sh.sharp.iter();
    sharp.any(|b| pair(&b.faces) || b.outside.iter().any(|o| pair(o)))
}

/// How far each of the two outside legs of a square bend runs on past the middle of its neutral arc,
/// in thicknesses, when the bend turns by `angle`.
fn run_on(angle: f64, k: f64) -> f64 {
    (angle / 2.0).tan() - k * angle / 2.0
}

/// The angle between two normals.
fn turn(n: V, m: V) -> f64 {
    dot(n, m).clamp(-1.0, 1.0).acos()
}

/// What the flat leg `from` (its faces are `behind`) has past the middle of each of its square
/// bends: both legs run on to the outside corner, but the sheet is there only once.
pub(super) fn ends(
    (brep, sh, k): (&Brep, &Sheet, f64),
    (from, behind): (&Laid, &[usize]),
) -> Vec<End> {
    let of = |e: &Edge| {
        let [x, y] = *e.faces.as_slice() else {
            return None;
        };
        let (f, g) = if behind.contains(&x) { (x, y) } else { (y, x) };
        if !behind.contains(&f) || behind.contains(&g) || !is_bend(sh, x, y) {
            return None;
        }
        let (f, g) = (brep.faces.get(f)?, brep.faces.get(g)?);
        if is_concave(f, g, e.mid) {
            return None;
        }
        let deep = sh.thickness * run_on(turn(unit(f.normal), unit(g.normal)), k);
        let (at, to) = (from.flat(e.mid), from.flat(add(e.mid, edge_dir(e))));
        let along: Flat = [to[0] - at[0], to[1] - at[1]];
        // A leg that widens from its bend on has a little of the corner beside the edge too.
        let long = edge_len(e) / 2.0 + 2.0 * deep;
        Some(End {
            at,
            along,
            long,
            deep,
        })
    };
    brep.edges.iter().filter_map(of).collect()
}

/// The flat leg `g` that starts at the edge where the flat leg `from` (its faces are `behind`) ends,
/// when that edge is a bend of the sheet.
pub(super) fn over(
    (brep, sh, k): (&Brep, &Sheet, f64),
    (from, behind): (&Laid, &[usize]),
    g: &Face,
) -> Option<Laid> {
    if from.round.is_some() {
        return None;
    }
    let (e, f) = brep.edges.iter().find_map(|e| {
        let [x, y] = *e.faces.as_slice() else {
            return None;
        };
        let f = if x == g.id { y } else { x };
        let ours = (x == g.id || y == g.id) && behind.contains(&f) && is_bend(sh, x, y);
        ours.then_some((e, brep.faces.get(f)?))
    })?;
    let (n, m) = (unit(f.normal), unit(g.normal));
    let hollow = is_concave(f, g, e.mid);
    // From the edge into each leg: toward the side that the other leg looks to when the edge is an
    // inside one, and away from it at an outside corner.
    let side = if hollow { 1.0 } else { -1.0 };
    let across = |n: V, m: V| scale(unit(sub(m, scale(n, dot(n, m)))), side);
    let (back, d) = (across(n, m), across(m, n));
    let (p, a) = (e.mid, edge_dir(e));
    let at = from.flat(p);
    let toward = |v: V| {
        let q = from.flat(add(p, v));
        [q[0] - at[0], q[1] - at[1]]
    };
    let d2 = toward(scale(back, -1.0));
    // The neutral arc about the inside edge; both outside legs run past it to their corner.
    let angle = turn(n, m);
    let long = if hollow {
        sh.thickness * k * angle
    } else {
        -2.0 * sh.thickness * run_on(angle, k)
    };
    Some(Laid {
        p,
        a,
        d,
        f: [0, 1].map(|i| at[i] + d2[i] * long),
        a2: toward(a),
        d2,
        round: None,
    })
}
