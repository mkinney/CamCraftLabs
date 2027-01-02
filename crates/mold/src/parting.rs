//! The default parting plane of a part whose lower edge is rounded or chamfered
//! (CamCraftLabs#971). `mold check` puts the parting plane at the part's lowest point; when the
//! lower edge of the part is rounded or chamfered, the rounding lies above that plane and curves
//! inward, so the undercut check reports it and the part reads as "cannot be made as designed".
//! A person puts the parting line at the top of the rounding, and the part molds normally. This
//! module moves the default plane there when every other held face lies above the new plane or is
//! freed by it, and the move holds nothing new, as with a straight through hole or a shallow recess
//! in the bottom (CamCraftLabs#1071): the plane goes to the top of the rounding, and the check
//! reports which height was used and why. A flat-bottomed part with a sharp edge keeps the lowest point, also
//! when its walls are drafted and none is vertical ([`CHAMFER`], [`rises_above`]), and a real
//! undercut (a side hole, a hook) is not held away by the move: the check runs again at the new
//! height and reports whatever still holds. The chord of the mesh at the tangent rim of the
//! rounding does not cancel the move (CamCraftLabs#1173): there the plane crosses the rounding,
//! the way out flips across it, and the mesh decides the sign of a sample's normal where the true
//! surface is tangent to the wall.
//! Provenance: our own geometry.

use crate::catalog::tr;
use crate::core_way::ways;
use crate::sample::Field;
use crate::topo::{adjacency, connected};
use crate::undercut::{held_faces, runs_along};
use machinability::brep::{Brep, Face};
use machinability::geom::{Sample, V, cross, dot, len, sub, unit};
use serde::Serialize;
use std::collections::BTreeSet;

/// Two heights this close count as the same height (mm; our own choice, the same scale as the
/// undercut check's own steps).
const SAME: f64 = 1e-6;

/// A face that leans less than this from horizontal is a bottom or a ceiling, not a chamfer (the
/// sine of the angle, about 0.06 degree: the same scale as [`runs_along`]'s tolerance).
const FLAT: f64 = 1e-3;

/// A straight face that leans less than this from the pull is a drafted wall, not a chamfer (the
/// sine of 15 degrees; our own choice, over the draft of a molded wall and under the 45 degrees
/// of a usual chamfer).
const CHAMFER: f64 = 0.258_819;

/// A face carries on the rounding below it when it starts at most this much flatter than that one
/// ends (the sine of 3 degrees; our own choice, over the noise of a mesh and under the turn of a
/// side that flares out over a rounding).
const CARRY: f64 = 0.052_336;

/// At most this many heights are tried for walls that lean outward, from the top down (our own
/// choice: each costs a whole look at the samples).
const HEIGHTS: usize = 4;

/// What the default parting plane was raised over: the height it would have had, the height it
/// has, and the faces of the rounding or chamfer under it.
#[derive(Debug, Clone, Serialize)]
pub struct Raised {
    /// The part's lowest point along the pull, in mm: where the default parting plane stands
    /// without the move.
    pub from: f64,
    /// The height the parting plane was raised to, in mm: the top of the rounding or chamfer.
    pub to: f64,
    /// The faces of the rounding or chamfer under the plane, by id; with `leaning` the faces that
    /// the plane at its first height would hold.
    pub faces: Vec<usize>,
    /// The plane was raised over walls that lean outward, not over a rounding or chamfer
    /// (CamCraftLabs#1670).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub leaning: bool,
}

/// The lowest and the highest point along the pull of the faces `ids`.
fn heights(brep: &Brep, ids: &[usize], pull: V) -> (f64, f64) {
    ids.iter()
        .filter_map(|id| brep.faces.get(*id))
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, pull))
        .fold((f64::MAX, f64::MIN), |(lo, hi), d| (lo.min(d), hi.max(d)))
}

/// How far face `f` leans at most: from horizontal, and from the pull, each as the sine of the
/// angle. A plane's own normal is exact; any other face is read from its triangles.
fn lean(f: &Face, pull: V) -> (f64, f64) {
    let of = |n: V| (len(cross(n, pull)), dot(n, pull).abs());
    if f.kind == "plane" {
        return of(unit(f.normal));
    }
    f.triangles
        .iter()
        .filter_map(|t| {
            let a = *f.vertices.get(t[0])?;
            let b = *f.vertices.get(t[1])?;
            let c = *f.vertices.get(t[2])?;
            let n = cross(sub(b, a), sub(c, a));
            (len(n) > 1e-12).then(|| of(unit(n)))
        })
        .fold((0.0, 0.0), |most, l| (most.0.max(l.0), most.1.max(l.1)))
}

/// True when face `f` can be part of an edge rounding or a chamfer: not the wall of a hole (a
/// concave cylinder), not horizontal (a bottom or a ceiling), and not a drafted wall. A plane or
/// a cone is a drafted wall when it leans less than [`CHAMFER`] from the pull. A curved face is
/// one only when it also stands on the bottom (`on_bottom`): the upper part of a rounding that is
/// cut into several faces is as steep as a wall.
fn rounding_or_chamfer(f: &Face, pull: V, on_bottom: bool) -> bool {
    let (from_flat, from_pull) = lean(f, pull);
    let straight = f.kind == "plane" || f.kind == "cone";
    !(f.kind == "cylinder" && f.concave == Some(true))
        && from_flat > FLAT
        && (from_pull >= CHAMFER || !(straight || on_bottom))
}

/// True when face `up` carries on the rounding of face `below`: it starts higher, and it is nowhere
/// flatter than the steepest part of `below`, as the next slice of a rounding that is cut into
/// several faces. A side that flares out again over a rounding does not.
fn carries_on(brep: &Brep, below: usize, up: usize, pull: V) -> bool {
    let (Some(b), Some(u)) = (brep.faces.get(below), brep.faces.get(up)) else {
        return false;
    };
    let steepest = (1.0 - lean(b, pull).0.powi(2)).max(0.0).sqrt();
    heights(brep, &[up], pull).0 > heights(brep, &[below], pull).0 + SAME
        && lean(u, pull).1 <= steepest + CARRY
}

/// True when a face next to the faces of `group` goes higher than `top`, the highest point of
/// them all: the wall that the rounding or chamfer leads to. A leaning side that ends at the top
/// of the part, or under a ledge, has none.
fn rises_above(brep: &Brep, adj: &[Vec<usize>], group: &[usize], top: f64, pull: V) -> bool {
    group
        .iter()
        .filter_map(|id| adj.get(*id))
        .flatten()
        .any(|id| heights(brep, &[*id], pull).1 > top + SAME)
}

/// The parting plane of the check: `given` as it stands, or else the default ([`default`]) from
/// the part's lowest point.
pub fn of(
    brep: &Brep,
    mesh: &machinability::geom::Mesh,
    field: &Field,
    pull: V,
    given: Option<f64>,
) -> (f64, Option<Raised>) {
    if let Some(p) = given {
        return (p, None);
    }
    let low = brep
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, pull))
        .fold(f64::MAX, f64::min);
    let (at, raised) = default(brep, mesh, field, pull, low);
    match over_leaning_walls(brep, mesh, field, pull, (low, at)) {
        Some(r) => (r.to, Some(r)),
        None => (at, raised),
    }
}

/// True when face `f` leans outward somewhere: it faces against the pull there, and it is neither
/// horizontal nor runs along the pull.
fn leans_out(f: &Face, pull: V) -> bool {
    let out = |n: V| dot(n, pull) < -FLAT && len(cross(n, pull)) > FLAT;
    if f.kind == "plane" || runs_along(f, pull) {
        return f.kind == "plane" && out(unit(f.normal));
    }
    f.triangles.iter().any(|t| {
        let [Some(a), Some(b), Some(c)] = t.map(|i| f.vertices.get(i)) else {
            return false;
        };
        let n = cross(sub(*b, *a), sub(*c, *a));
        len(n) > 1e-12 && out(unit(n))
    })
}

/// The sides of the part that lean outward from the plane at `at` up, as joined faces: each starts at
/// the plane or under it and goes on over it through faces that lean outward too. Left out is a
/// rounding or chamfer that leads to a wall: that is the lower edge, which [`default`] judges.
fn leaning_sides(brep: &Brep, pull: V, at: f64) -> Vec<usize> {
    let over = |id: &usize| heights(brep, &[*id], pull).1 > at + SAME;
    let out: Vec<usize> = (brep.faces.iter().enumerate())
        .filter_map(|(id, f)| (over(&id) && leans_out(f, pull)).then_some(id))
        .collect();
    if out.is_empty() {
        return out;
    }
    let adj = adjacency(brep);
    connected(&out, &adj)
        .into_iter()
        .filter(|group| {
            let (lo, hi) = heights(brep, group, pull);
            let edge = |id: &usize| rounding_or_chamfer(&brep.faces[*id], pull, true);
            lo <= at + SAME && !(group.iter().all(edge) && rises_above(brep, &adj, group, hi, pull))
        })
        .flatten()
        .collect()
}

/// The plane over walls that lean outward from the bottom of the part, as those of a tray or a cup
/// that is widest at its rim (CamCraftLabs#1670). At `at` such walls are held; the plane goes to the
/// top of one of their faces when that frees all of them and holds no face that was free. The height
/// that leaves the fewest faces held counts, and of two such the lower one. None: no side leans so,
/// or no height frees them. `low` is the lowest point of the part.
fn over_leaning_walls(
    brep: &Brep,
    mesh: &machinability::geom::Mesh,
    field: &Field,
    pull: V,
    (low, at): (f64, f64),
) -> Option<Raised> {
    // Most parts have no such side: no ray is needed for them.
    let sides = leaning_sides(brep, pull, at);
    let mut tops: Vec<f64> = sides
        .iter()
        .map(|id| heights(brep, &[*id], pull).1)
        .filter(|top| *top > at + SAME)
        .collect();
    if tops.is_empty() {
        return None;
    }
    let held_at = |h: f64| -> BTreeSet<usize> {
        let held = ways(brep, mesh, field, pull, h).held;
        held_faces(brep, field, &held).into_iter().collect()
    };
    let before = held_at(at);
    if !sides.iter().any(|id| before.contains(id)) {
        return None;
    }
    tops.sort_by(f64::total_cmp);
    tops.dedup_by(|a, b| (*a - *b).abs() <= SAME);
    let (to, after) = tops
        .into_iter()
        .rev()
        .take(HEIGHTS)
        .map(|top| (top, held_at(top)))
        .filter(|(_, after)| after.is_subset(&before) && !sides.iter().any(|id| after.contains(id)))
        .min_by(|a, b| a.1.len().cmp(&b.1.len()).then(a.0.total_cmp(&b.0)))?;
    Some(Raised {
        from: low,
        to,
        faces: before.difference(&after).copied().collect(),
        leaning: true,
    })
}

/// The default parting plane for a part whose lowest point along the pull is `low`: the top of
/// its lower edge rounding or chamfer when that holds the part at the default plane and the move
/// frees it without holding anything else, and `low` otherwise. The second result says which
/// height was used and on which faces, when the plane was raised.
pub fn default(
    brep: &Brep,
    mesh: &machinability::geom::Mesh,
    field: &Field,
    pull: V,
    low: f64,
) -> (f64, Option<Raised>) {
    // Most parts stand on no rounding at all: the rays are not needed for them.
    let stands_on = |(id, f): (usize, &Face)| {
        heights(brep, &[id], pull).0 <= low + SAME && rounding_or_chamfer(f, pull, true)
    };
    if !brep.faces.iter().enumerate().any(stands_on) {
        return (low, None);
    }
    let held_low = ways(brep, mesh, field, pull, low).held;
    let held: BTreeSet<usize> = field
        .samples
        .iter()
        .zip(&held_low)
        .filter_map(|(sm, h)| h.then_some(sm.face))
        .collect();
    // The first vertical wall: the lowest point any face running along the pull reaches. A face
    // that starts over it, when it starts over the bottom, is no part of the lower edge, unless it
    // carries on a rounding that is: the wall can be of a hole, far from that rounding.
    let wall = brep
        .faces
        .iter()
        .filter(|f| runs_along(f, pull))
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, pull))
        .fold(f64::MAX, f64::min);
    let over_wall = |lo: f64| wall > low + SAME && lo >= wall - SAME;
    let (round, mut others): (Vec<usize>, Vec<usize>) = held.into_iter().partition(|id| {
        let lo = heights(brep, &[*id], pull).0;
        brep.faces
            .get(*id)
            .is_some_and(|f| !runs_along(f, pull) && rounding_or_chamfer(f, pull, lo <= low + SAME))
    });
    let adj = adjacency(brep);
    let (mut over, mut rounds): (Vec<usize>, Vec<usize>) = round
        .into_iter()
        .partition(|id| over_wall(heights(brep, &[*id], pull).0));
    let mut i = 0;
    while let Some(below) = rounds.get(i).copied() {
        let near = adj.get(below).map_or(&[][..], Vec::as_slice);
        let (next, left): (Vec<usize>, Vec<usize>) = over
            .into_iter()
            .partition(|id| near.contains(id) && carries_on(brep, below, *id, pull));
        rounds.extend(next);
        over = left;
        i += 1;
    }
    others.extend(over);
    // A rounding can be several faces, one above the other: the joined faces that together stand
    // on the bottom must lead to a wall. Joined faces that start higher, or that lead to none (the
    // sloped side of a recess), are no lower edge.
    let (mut to, mut faces) = (low, Vec::new());
    for group in connected(&rounds, &adj) {
        let (lo, hi) = heights(brep, &group, pull);
        if lo <= low + SAME && rises_above(brep, &adj, &group, hi, pull) {
            to = to.max(hi);
            faces.extend(group);
        } else {
            others.extend(group);
        }
    }
    if faces.is_empty() {
        return (low, None);
    }
    faces.sort_unstable();
    // Another held face that lies whole above the raised plane has the same way out at both
    // heights, so the check still reports it there (a side hole stays found). One that touches the
    // rounding is its wall, which hooks itself, unless a vertical wall starts under it.
    let clear = |id: &usize| {
        let lo = heights(brep, &[*id], pull).0;
        let touches = adj
            .get(*id)
            .is_some_and(|near| near.iter().any(|n| faces.contains(n)));
        lo >= to - SAME && (!touches || over_wall(lo))
    };
    let unclear: BTreeSet<usize> = others.into_iter().filter(|id| !clear(id)).collect();
    // Any other held face (a recess in the bottom), or a vertical wall that starts under the raised
    // plane (a through hole, a sharp edge beside a rounded one), says that more than the rounding is
    // there: the plane rises only when the mold can leave all of that downward too, so it must free
    // those faces whole and hold nothing that was free (CamCraftLabs#1071).
    if !unclear.is_empty() || wall < to - SAME {
        let held_to = ways(brep, mesh, field, pull, to).held;
        // A sample of the rounding itself within one sampling spacing of the raised plane does
        // not count as newly held (CamCraftLabs#1173): the plane crosses the rounding at its
        // tangent rim there, the way out flips across the plane, and the chord of the mesh at
        // that rim decides the sign of the sample's normal where the true surface is tangent to
        // the wall and turns back along it. Such a sample is the mesh, not a hook: at the old
        // plane it left along the pull, and at the new one the true surface leaves against it.
        // A real hook on the rounding farther from the plane is still held and still cancels the
        // raise, and a hook on any other face is caught by the re-check as before.
        let at_rim =
            |sm: &Sample| faces.contains(&sm.face) && (dot(sm.p, pull) - to).abs() < field.spacing;
        let harms = field
            .samples
            .iter()
            .zip(held_low.iter().zip(&held_to))
            .any(|(sm, (was, now))| *now && ((!was && !at_rim(sm)) || unclear.contains(&sm.face)));
        if harms {
            return (low, None);
        }
    }
    (
        to,
        Some(Raised {
            from: low,
            to,
            faces,
            leaning: false,
        }),
    )
}

/// The note of a raised plane, for the report: which height was used and why.
pub fn raised_note(r: &Raised) -> String {
    if r.leaning {
        return tr!(
            "check.parting.leaning",
            from = format!("{:.2}", r.from),
            to = format!("{:.2}", r.to),
            faces = r.faces.len()
        );
    }
    tr!(
        "check.parting.raised",
        from = format!("{:.2}", r.from),
        to = format!("{:.2}", r.to),
        faces = r.faces.len()
    )
}
