//! Bends that close on themselves (CamCraftLabs#1296): a round tube, and a ring of bends with no flat
//! leg between them. No flat piece can be bent to one without a joined seam.
//! Provenance: our own geometry.

use super::unroll::ON;
use crate::brep::{Brep, Face};
use crate::geom::dot;
use crate::sheet::{cylinder, neighbours, off_axis};
use std::f64::consts::PI;

/// Whether two bend faces run on into each other: their axes are parallel, and as far apart as the
/// sum or the difference of the radii.
fn rolls_on(f: &Face, g: &Face) -> bool {
    let (Some((o, a, r, _)), Some((o2, a2, r2, _))) = (cylinder(f), cylinder(g)) else {
        return false;
    };
    let far = off_axis(o2, o, a);
    let on = (far - (r + r2)).abs() < ON || (far - (r - r2).abs()).abs() < ON;
    dot(a, a2).abs() > 0.999 && far > ON && on
}

/// Whether the pieces of one round face go nearly all the way round.
pub(super) fn is_tube(brep: &Brep, pieces: &[usize]) -> bool {
    let faces = || pieces.iter().filter_map(|&i| brep.faces.get(i));
    let Some((_, a, r, _)) = faces().next().and_then(cylinder) else {
        return false;
    };
    let along = faces().flat_map(|f| f.vertices.iter()).map(|q| dot(*q, a));
    let (lo, hi) = along.fold((f64::MAX, f64::MIN), |(x, y), t| (x.min(t), y.max(t)));
    let area: f64 = faces().map(|f| f.area).sum();
    hi > lo && area / (r * (hi - lo)) > 1.9 * PI
}

/// Whether bends with no flat leg between them make a loop, such as an oval ring.
pub(super) fn is_loop(brep: &Brep, rolls: &[Vec<usize>]) -> bool {
    let first = |p: &[usize]| p.first().and_then(|&i| brep.faces.get(i));
    let next = rolls.iter().map(|p| {
        let near = neighbours(brep, p);
        let on = |q: &Vec<usize>| {
            let ends = first(p).zip(first(q));
            q.iter().any(|i| near.contains(i)) && ends.is_some_and(|(f, g)| rolls_on(f, g))
        };
        (0..rolls.len()).filter(|&j| on(&rolls[j])).collect()
    });
    let next: Vec<Vec<usize>> = next.collect();
    // What is left when every open end is taken off again and again is a loop.
    let mut left = vec![true; rolls.len()];
    loop {
        let ends = |i: usize| next[i].iter().filter(|&&j| left[j]).count() < 2;
        match (0..rolls.len()).find(|&i| left[i] && ends(i)) {
            Some(i) => left[i] = false,
            None => return left.contains(&true),
        }
    }
}
