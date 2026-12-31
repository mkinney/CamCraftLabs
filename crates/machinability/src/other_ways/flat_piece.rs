//! Whether a skin that is laid flat is one flat piece (CamCraftLabs#1629): no wall runs on into
//! another one round a corner that has no cut, no part of the sheet stays behind, and no leg lies on
//! another one.
//! Provenance: our own geometry; the limits are our own.

use super::creases;
use super::laid::{Laid, Laying, inside, touches};
use super::outline::{Flat, Outline, share_a_disc};
use crate::brep::{Brep, Face};
use crate::geom::V;
use crate::sheet::{Sheet, cylinder, neighbours};
use crate::sheet_skins::is_behind;

/// At most this share of the surface may be sheet that the unrolling does not reach: a dimple or a
/// bead is less. Our own number.
const LEFT: f64 = 0.05;

/// The faces that the laying has, with the piece of each.
fn piece_of(l: &Laying, face: usize) -> Option<usize> {
    l.pieces.iter().position(|(_, p)| p.contains(&face))
}

/// The faces of the sheet that no piece has: not laid, no bend, and not behind a leg that is laid.
fn loose<'a>((brep, sh, _): (&'a Brep, &Sheet, f64), l: &Laying) -> Vec<&'a Face> {
    let legs = l.pieces.iter().filter(|(x, _)| x.round.is_none());
    let legs: Vec<&Face> = legs
        .flat_map(|(_, p)| p.iter().filter_map(|&i| brep.faces.get(i)))
        .collect();
    let free = |f: &&Face| {
        piece_of(l, f.id).is_none()
            && inside(brep, sh, f).is_none()
            && !legs.iter().any(|g| is_behind(g, f, sh.thickness))
    };
    let faces = sh.skins.iter().filter_map(|&i| brep.faces.get(i));
    faces.filter(free).collect()
}

/// Whether too much of the sheet stays behind both of its skins.
pub(super) fn left_over(part: (&Brep, &Sheet, f64), both: &[Laying], total: f64) -> bool {
    let left: Vec<Vec<usize>> = both
        .iter()
        .map(|l| loose(part, l).iter().map(|f| f.id).collect())
        .collect();
    let in_all = |f: &&Face| left.iter().all(|l| l.contains(&f.id));
    let area: f64 = part.0.faces.iter().filter(in_all).map(|f| f.area).sum();
    area > LEFT * total
}

/// Whether two legs run on into each other without a bend that the laying follows: the drawn corner
/// of a tray, or an inside round whose outside is not round about the same axis.
pub(super) fn joins_across(part: (&Brep, &Sheet, f64), l: &Laying) -> bool {
    let (brep, sh, _) = part;
    let is_leg = |i: &usize| l.pieces.get(*i).is_some_and(|(x, _)| x.round.is_none());
    let next = |i: usize| {
        let pairs = l.joined.iter().copied();
        pairs.filter_map(move |(a, b)| (a == i).then_some(b).or((b == i).then_some(a)))
    };
    let linked =
        |i: usize, j: usize| next(i).any(|n| n == j || !is_leg(&n) && next(n).any(|m| m == j));
    let apart = |legs: &[usize]| {
        let mut pairs = legs.iter().flat_map(|&i| legs.iter().map(move |&j| (i, j)));
        pairs.any(|(i, j)| i < j && !linked(i, j))
    };
    let legs_at = |faces: &[usize], on: &dyn Fn(&Face) -> bool| -> Vec<usize> {
        let near = neighbours(brep, faces);
        let near = near.iter().filter_map(|&i| brep.faces.get(i));
        let near = near.filter(|f| f.kind == "plane" && on(f));
        near.filter_map(|f| piece_of(l, f.id))
            .filter(is_leg)
            .collect()
    };
    let mut left: Vec<usize> = loose(part, l).iter().map(|f| f.id).collect();
    while let Some(first) = left.pop() {
        // The loose faces that hang together.
        let mut group = vec![first];
        loop {
            let near = neighbours(brep, &group);
            let (more, rest): (Vec<usize>, Vec<usize>) =
                left.iter().partition(|i| near.contains(*i));
            left = rest;
            if more.is_empty() {
                break;
            }
            group.extend(more);
        }
        if apart(&legs_at(&group, &|_| true)) {
            return true;
        }
    }
    // The wall of a round relief at a corner is hollow too, but no leg runs on into it.
    let hollow = |f: &&Face| cylinder(f).is_some_and(|c| c.3) && inside(brep, sh, f).is_none();
    let mut rounds = brep.faces.iter().filter(hollow);
    rounds.any(|f| apart(&legs_at(&[f.id], &|g| touches(f, g))))
}

/// The triangles of the piece in the flat.
fn triangles(brep: &Brep, (laid, faces): &(Laid, Vec<usize>)) -> Vec<[Flat; 3]> {
    let faces = faces.iter().filter_map(|&i| brep.faces.get(i));
    let all = faces.flat_map(|f| {
        let at = |i: usize| f.vertices.get(i).map(|q: &V| laid.flat(*q));
        f.triangles
            .iter()
            .filter_map(move |t| Some([at(t[0])?, at(t[1])?, at(t[2])?]))
    });
    all.collect()
}

/// Whether two legs lie on each other in the flat: a disc with the thickness as its radius fits into
/// what they share. Each leg ends at the middle of its own square bends, so the corner that two legs
/// share there does not count, and all that they share anywhere else does.
pub(super) fn laps(part: (&Brep, &Sheet, f64), l: &Laying) -> bool {
    let legs = l.pieces.iter().filter(|(x, _)| x.round.is_none());
    let legs: Vec<Outline> = legs
        .map(|p| Outline::new(&triangles(part.0, p), creases::ends(part, (&p.0, &p.1))))
        .collect();
    let t = part.1.thickness;
    let mut pairs = legs.iter().enumerate();
    pairs.any(|(i, a)| legs.iter().skip(i + 1).any(|b| share_a_disc(a, b, t)))
}
