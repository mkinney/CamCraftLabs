//! Tori and freeform faces that together go all the way round: the wall of a hole (a bent bore, a
//! hole written as B-splines) or of a pin. Such a round is no corner, as machinability's
//! `CylGroup::is_hole` has it for cylinders, so the rules with a least corner radius leave it out
//! (CamCraftLabs#1081). Provenance: our own geometry on the B-rep of machinability's reader.

use crate::edge_normals::{is_sharp_edge, normal_on};
use crate::round_radius::{Round, round_of, tightest};
use crate::topo::{cluster, pair};
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, add, dot, len, scale, sub, unit};
use std::collections::BTreeSet;

/// A round that turns by this much (rad, about 300 degrees) or more goes all the way round (as
/// `CylGroup::is_hole`).
const WHOLE: f64 = 5.2;
/// The ends of an arc across a round lie this near to its circle, as a share of the radius: a cubic
/// Bezier leaves a quarter circle by 0.0003 of it.
const ON: f64 = 5e-3;
/// Two pieces side by side are of one round wall when the larger radius is at most this many times
/// the smaller one (our own choice). The tight end of an egg-shaped pocket stays a corner.
const LIKE: f64 = 1.5;

/// One face of a round: how far it turns (rad), and the two edges along it, one on each side.
struct Piece<'a> {
    face: usize,
    round: Round,
    turn: f64,
    sides: Vec<&'a Edge>,
}

/// The angle (rad) that `e` goes round the circle of the round, when `e` is an arc across it: its
/// two ends lie on the circle of the round through its middle, where the face has the normal `n`.
/// The circle at the foot of a ring runs along the round, and its ends lie off that circle.
fn across(e: &Edge, n: V, round: Round) -> Option<f64> {
    // The outward normal of an inside round looks at its centre.
    let to_centre = if round.inside { 1.0 } else { -1.0 };
    let centre = add(e.mid, scale(n, to_centre * round.radius));
    let from = |p: V| sub(p, centre);
    let on = |p: V| (len(from(p)) - round.radius).abs() <= ON * round.radius;
    if e.line || !on(e.a) || !on(e.b) {
        return None;
    }
    let half = |p: V| {
        let cos = dot(unit(from(p)), unit(from(e.mid)));
        cos.clamp(-1.0, 1.0).acos()
    };
    Some(half(e.a) + half(e.b))
}

fn piece<'a>(brep: &'a Brep, f: &Face) -> Option<Piece<'a>> {
    let round = round_of(brep, f)?;
    let turn = |e: &Edge| across(e, normal_on(e, f)?, round);
    let own = brep.edges.iter().filter(|e| e.faces.contains(&f.id));
    let arc = own.filter_map(&turn).max_by(f64::total_cmp);
    // The two sides of a torus are across the tube from each other, not across the ring. In a tight
    // bend an arc at its end can seem to be across a smaller round from a side.
    let two = tightest(brep, f, |e| turn(e).is_none()).filter(|(r, _)| {
        r.inside == round.inside && (r.radius - round.radius).abs() <= 2.0 * ON * round.radius
    });
    let between = two.map(|(_, [(_, n), (_, m)])| dot(n, m).clamp(-1.0, 1.0).acos());
    Some(Piece {
        face: f.id,
        round,
        turn: arc.or(between)?,
        sides: two.map_or(Vec::new(), |(_, [(e, _), (g, _)])| vec![e, g]),
    })
}

/// The faces of the rounds that go all the way round. Pieces are joined where they meet tangent at
/// an edge along both; the pieces of a long fillet, or of the ring at the foot of a cup, meet at an
/// edge across it and are not.
pub(crate) fn whole_rounds(brep: &Brep) -> BTreeSet<usize> {
    let pieces: Vec<Piece> = brep.faces.iter().filter_map(|f| piece(brep, f)).collect();
    let tangent = |e: &Edge| pair(brep, e).is_some_and(|(a, b)| !is_sharp_edge(e, a, b));
    let joined = |i: usize, j: usize| {
        let (p, q) = (&pieces[i], &pieces[j]);
        let (r, s) = (p.round.radius, q.round.radius);
        p.round.inside == q.round.inside
            && r.max(s) <= LIKE * r.min(s)
            && (p.sides.iter()).any(|e| q.sides.iter().any(|g| std::ptr::eq(*e, *g)) && tangent(e))
    };
    cluster(pieces.len(), joined)
        .into_iter()
        .filter(|g| g.iter().map(|&k| pieces[k].turn).sum::<f64>() >= WHOLE)
        .flatten()
        .map(|k| pieces[k].face)
        .collect()
}

#[cfg(test)]
#[path = "whole_round_tests.rs"]
mod tests;
