//! A bend with no radius, laid flat (CamCraftLabs#1629): the skin runs on over the edge where two
//! flat legs meet, on the inside of the bend or on its square outside corner. Without it, the floor
//! of a box whose walls stand square on it is never reached.
//! Provenance: our own geometry. The bend allowance is plain arc length, as in unroll.rs.

use super::laid::Laid;
use crate::brep::{Brep, Face, edge_dir};
use crate::corners::is_concave;
use crate::geom::{V, add, dot, scale, sub, unit};
use crate::sheet::Sheet;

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
    let is_bend = |x: usize, y: usize| {
        let pair = |p: &[usize]| p == [x, y] || p == [y, x];
        let mut sharp = sh.sharp.iter();
        sharp.any(|b| pair(&b.faces) || b.outside.iter().any(|o| pair(o)))
    };
    let (e, f) = brep.edges.iter().find_map(|e| {
        let [x, y] = *e.faces.as_slice() else {
            return None;
        };
        let f = if x == g.id { y } else { x };
        let ours = (x == g.id || y == g.id) && behind.contains(&f) && is_bend(x, y);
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
    let angle = dot(n, m).clamp(-1.0, 1.0).acos();
    let past = if hollow {
        0.0
    } else {
        2.0 * (angle / 2.0).tan()
    };
    let long = sh.thickness * (k * angle - past);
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
