//! The true radius of a round across its edges (CamCraftLabs#1081): a torus has the radius of its
//! tube from the file, a freeform round is measured from the exact normals at its edges. An edge
//! that these normals call tangent is no corner of radius 0, so each rule that has a least radius
//! asks here for the round next to it; the mesh next to such an edge can read far too large.
//! Provenance: our own geometry on the B-rep of machinability's reader.

use crate::edge_normals::{is_sharp_edge, normal_on};
use crate::topo::{cluster, pair};
use crate::whole_round::whole_rounds;
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, add, dot, len, scale, sub, unit};
use std::collections::BTreeMap;

/// The least difference of two unit normals of a round, as a length (about 10 degrees apart): a
/// smaller turn says little about the radius.
const TURN: f64 = 0.175;
/// The way from one edge of a round to the other runs along the difference of the two normals; the
/// cosine of the angle between them is at least this (about 25 degrees). Else the two are not
/// across the round from each other, or the face bends unevenly.
const ACROSS: f64 = 0.9;
/// Two pieces of one round have the same radius within this (mm).
const SAME: f64 = 1e-3;

/// The two edges of a straight round run side by side: the cosine of the angle between them is at
/// least this (about 0.8 degree).
const SIDE_BY_SIDE: f64 = 0.9999;

/// A round: its radius in mm, and whether it is an inside one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Round {
    pub radius: f64,
    pub inside: bool,
}

/// The radius of the round that `f` is. A torus: the reader's. A freeform face: on an arc of radius
/// r a point is its centre plus r times its outward normal, so two edges across the round from each
/// other, with the exact normals of the face at their middles, give r; the smallest one of all
/// pairs. That is the mean radius of a round that bends unevenly: somewhere it is no larger. None
/// for the other faces, and without exact normals.
pub(crate) fn round_of(brep: &Brep, f: &Face) -> Option<Round> {
    match f.kind.as_str() {
        "torus" => {
            let radius = f.radius.filter(|r| r.is_finite() && *r > 0.0)?;
            Some(Round {
                radius,
                inside: f.concave?,
            })
        }
        "other" => freeform(brep, f),
        _ => None,
    }
}

fn freeform(brep: &Brep, f: &Face) -> Option<Round> {
    tightest(brep, f, |_| true).map(|(r, _)| r)
}

/// The round between two edges of a freeform face, and those edges, each with the exact normal of
/// the face at its middle.
pub(crate) type Between<'a> = (Round, [(&'a Edge, V); 2]);

/// The tightest round between two edges of `f` that `take` takes.
pub(crate) fn tightest<'a>(
    brep: &'a Brep,
    f: &Face,
    take: impl Fn(&Edge) -> bool,
) -> Option<Between<'a>> {
    let at: Vec<(&Edge, V)> = brep
        .edges
        .iter()
        .filter(|e| e.faces.contains(&f.id) && take(e))
        .filter_map(|e| Some((e, normal_on(e, f)?)))
        .collect();
    let mut best: Option<Between> = None;
    for (i, &(p, n)) in at.iter().enumerate() {
        for &(q, m) in at.iter().skip(i + 1) {
            let (way, turn) = (sub(q.mid, p.mid), sub(m, n));
            let (l, t) = (len(way), len(turn));
            let along = dot(way, turn);
            if t < TURN || l <= 0.0 || along.abs() < ACROSS * l * t {
                continue;
            }
            let round = Round {
                radius: l / t,
                inside: along < 0.0,
            };
            if best.is_none_or(|(b, _)| round.radius < b.radius) {
                best = Some((round, [(p, n), (q, m)]));
            }
        }
    }
    best
}

/// A straight freeform round: a face between two straight edges side by side, at least one of them
/// tangent by the exact normals.
pub(crate) struct Straight {
    pub face: usize,
    pub round: Round,
    /// The angle it turns, in degrees.
    pub turn: f64,
    /// The two ends of the line along the middle of the round, on its surface.
    pub ends: [V; 2],
    /// From the centre of the round to that line: into the part for an inside round.
    pub out: V,
}

/// The straight freeform rounds of the part. A cylinder is not one of them: each rule reads those
/// from machinability's `cyl::groups` or from the face. The pieces of a hole or a pin are none either
/// ([`whole_rounds`]).
pub(crate) fn straight(brep: &Brep) -> Vec<Straight> {
    let tangent = |e: &Edge| pair(brep, e).is_some_and(|(a, b)| !is_sharp_edge(e, a, b));
    let one = |f: &Face| {
        let (round, [(e, n), (g, m)]) = tightest(brep, f, |e| e.line)?;
        let side = |e: &Edge| unit(sub(e.b, e.a));
        if dot(side(e), side(g)).abs() < SIDE_BY_SIDE || !(tangent(e) || tangent(g)) {
            return None;
        }
        // The outward normal looks away from the centre of an outside round.
        let sign = if round.inside { -1.0 } else { 1.0 };
        let out = unit(scale(add(n, m), sign));
        let to_centre = scale(n, -sign * round.radius);
        // As far out as the face itself goes: a round that bends unevenly leaves the mean circle.
        let far = f.vertices.iter().map(|v| dot(sub(*v, e.mid), out));
        let far = far.fold(0.0, f64::max);
        let shift = add(to_centre, scale(out, far - dot(to_centre, out)));
        (len(out) > 0.5).then_some(Straight {
            face: f.id,
            round,
            turn: dot(n, m).clamp(-1.0, 1.0).acos().to_degrees(),
            ends: [add(e.a, shift), add(e.b, shift)],
            out,
        })
    };
    let whole = whole_rounds(brep);
    let freeform = (brep.faces.iter()).filter(|f| f.kind == "other" && !whole.contains(&f.id));
    freeform.filter_map(one).collect()
}

/// The tori that round the inside corner of two walls: inside ones with a smaller radius than the
/// `nominal` wall that run tangent into another face. The way through the part there goes to the
/// corner; it is the thickness of neither wall. The bend of a bore is no such corner.
pub(crate) fn root_rounds(brep: &Brep, nominal: f64) -> Vec<usize> {
    let tangent = |f: &Face| {
        let mut own = brep.edges.iter().filter(|e| e.faces.contains(&f.id));
        own.any(|e| {
            let exact = normal_on(e, f).is_some();
            exact && pair(brep, e).is_some_and(|(a, b)| !is_sharp_edge(e, a, b))
        })
    };
    let small = |f: &&Face| {
        f.kind == "torus" && round_of(brep, f).is_some_and(|r| r.inside && r.radius < nominal)
    };
    let whole = whole_rounds(brep);
    let tori = brep.faces.iter().filter(small);
    tori.filter(|f| !whole.contains(&f.id) && tangent(f))
        .map(|f| f.id)
        .collect()
}

/// The inside rounds of the part with a radius under `limit` that are no cylinder (those are in
/// machinability's `cyl::groups`): their faces, the radius and a point of the round. A face counts
/// when one of its edges is tangent by the exact normals; the pieces of one round, that meet at an
/// edge and have the same radius, are one. The wall of a hole is no corner ([`whole_rounds`]).
pub(crate) fn inside_under(brep: &Brep, limit: f64) -> Vec<(Vec<usize>, f64, V)> {
    let whole = whole_rounds(brep);
    let mut found: BTreeMap<usize, (f64, V)> = BTreeMap::new();
    for e in &brep.edges {
        let Some((a, b)) = pair(brep, e) else {
            continue;
        };
        if normal_on(e, a).is_none() || normal_on(e, b).is_none() || is_sharp_edge(e, a, b) {
            continue;
        }
        for f in [a, b] {
            if !found.contains_key(&f.id)
                && !whole.contains(&f.id)
                && let Some(r) = round_of(brep, f)
                && r.inside
                && r.radius < limit
            {
                found.insert(f.id, (r.radius, e.mid));
            }
        }
    }
    let rows: Vec<(usize, f64, V)> = found.into_iter().map(|(f, (r, p))| (f, r, p)).collect();
    let meet = |f: usize, g: usize| {
        let both = |e: &Edge| e.faces.contains(&f) && e.faces.contains(&g);
        brep.edges.iter().any(both)
    };
    cluster(rows.len(), |i, j| {
        let ((f, r, _), (g, s, _)) = (rows[i], rows[j]);
        (r - s).abs() < SAME && meet(f, g)
    })
    .into_iter()
    .filter_map(|g| {
        let first = rows.get(*g.first()?)?;
        let faces = g.iter().map(|&i| rows[i].0).collect();
        Some((faces, first.1, first.2))
    })
    .collect()
}

#[cfg(test)]
#[path = "round_radius_tests.rs"]
mod tests;
