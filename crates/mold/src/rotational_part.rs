//! The corner measures of rotational molding (CamCraftLabs#618), read on the part's outside skin
//! (the side that the mold forms, `rotational_skin`): corner radius and corner angle. The size
//! measures are in `rotational_size`.
//! Provenance: our own geometry; the limits are in data/mold/rules.json (ROTO-*), from AMCP
//! 706-312, Engineering Design Handbook: Rotational Molding of Plastic Powders (1975).

use crate::catalog::{f0, f1, f2, faces_near, tr};
use crate::fit::MM_PER_IN;
use crate::hit::{Hit, HitSpec, face_list, hit};
use crate::round_radius::round_of;
use crate::rules::Rules;
use crate::sharp::radius_across;
use crate::topo::{cluster, is_concave_edge, is_sharp_edge, middle, near, pair};
use crate::whole_round::whole_rounds;
use machinability::brep::{Brep, Face};
use machinability::geom::{V, dot, unit};
use std::collections::BTreeSet;

/// A round that covers this angle (rad) or more goes all the way round: a post or a hole, not
/// a corner (as `bosses`).
const FULL_ROUND: f64 = 5.2;
/// A convex round over this angle (deg) is the rounded end of a fin, not a corner (our own
/// choice); the span check measures a fin.
const FIN_END_DEG: f64 = 175.0;
/// Measuring tolerance of an angle read from the mesh, deg (our own).
const ANGLE_TOL_DEG: f64 = 0.5;
/// The angle that a cylinder face goes round, in radians (its area over radius times length).
fn covered(f: &Face) -> Option<f64> {
    let (a, r) = (unit(f.axis?), f.radius?);
    let (mut t0, mut t1) = (f64::MAX, f64::MIN);
    for v in &f.vertices {
        t0 = t0.min(dot(*v, a));
        t1 = t1.max(dot(*v, a));
    }
    (t1 - t0 > 1e-6 && r > 0.0).then_some(f.area / (r * (t1 - t0)))
}

/// One measured place: its faces, the value and a point.
type Place = (Vec<usize>, f64, V);

/// True when faces `f` and `g` are the same, neighbours, or neighbours of one face (two rounds
/// that meet at a corner patch).
fn close(adj: &[Vec<usize>], f: usize, g: usize) -> bool {
    let (Some(a), Some(b)) = (adj.get(f), adj.get(g)) else {
        return f == g;
    };
    f == g || a.contains(&g) || a.iter().any(|x| b.contains(x))
}

/// Places that share a face or touch one another are one finding; each group keeps the least
/// value.
fn grouped(places: Vec<Place>, adj: &[Vec<usize>]) -> Vec<Place> {
    let near_place =
        |a: &Place, b: &Place| a.0.iter().any(|f| b.0.iter().any(|g| close(adj, *f, *g)));
    cluster(places.len(), |i, j| near_place(&places[i], &places[j]))
        .into_iter()
        .map(|g| {
            let faces: BTreeSet<usize> = g.iter().flat_map(|&k| places[k].0.clone()).collect();
            let least = g.iter().map(|&k| places[k].1).fold(f64::MAX, f64::min);
            let at = middle(&g.iter().map(|&k| places[k].2).collect::<Vec<_>>());
            (faces.into_iter().collect(), least, at)
        })
        .collect()
}

fn outside_pair<'a>(
    brep: &'a Brep,
    e: &machinability::brep::Edge,
    out: &BTreeSet<usize>,
) -> Option<(&'a Face, &'a Face)> {
    pair(brep, e).filter(|(a, b)| out.contains(&a.id) && out.contains(&b.id))
}

/// The least radius of the rounds that meet at the tangent edge of `a` and `b`; `f64::MAX` for none.
/// A torus has the radius of its tube from the file, and next to it a flat, a cylinder or a cone is
/// no round across the edge: the mesh there says nothing better (CamCraftLabs#1081). Else the round
/// is measured from the exact normals and from the mesh at the edge (CamCraftLabs#1064), and the
/// smaller one counts: a freeform round can be tighter at its edge than over its whole turn.
fn across(brep: &Brep, a: &Face, b: &Face, at: V) -> f64 {
    let known = |f: &Face| f.kind == "torus" && f.radius.is_some();
    let beside = known(a) || known(b);
    let of = |f: &Face| {
        let round = round_of(brep, f).map(|r| r.radius);
        let straight = matches!(f.kind.as_str(), "plane" | "cylinder" | "cone");
        let mesh = !known(f) && !(beside && straight);
        [round, mesh.then(|| radius_across(f, at)).flatten()]
    };
    let all = of(a).into_iter().chain(of(b)).flatten();
    all.fold(f64::MAX, f64::min)
}

/// ROTO-CORNER: sharp edges and round faces of the outside skin with a radius under 3/16 in.
/// Sphere faces carry no radius in the reader's data and are not measured; a torus or freeform
/// rounding is measured at its tangent edges (`across`).
pub fn corners(
    rules: &Rules,
    brep: &Brep,
    out: &BTreeSet<usize>,
    adj: &[Vec<usize>],
) -> Result<Vec<Hit>, String> {
    let limit = rules.limit("ROTO-CORNER", "radius_min_in")? * MM_PER_IN;
    let whole = whole_rounds(brep);
    let mut places: Vec<Place> = Vec::new();
    for e in &brep.edges {
        let Some((a, b)) = outside_pair(brep, e, out) else {
            continue;
        };
        if is_sharp_edge(e, a, b) {
            places.push((vec![a.id, b.id], 0.0, e.mid));
            continue;
        }
        // The wall of a hole or of a post, as for the cylinders below.
        if whole.contains(&a.id) || whole.contains(&b.id) {
            continue;
        }
        let r = across(brep, a, b, e.mid);
        if r < limit - 1e-6 {
            places.push((vec![a.id, b.id], r, e.mid));
        }
    }
    for f in brep.faces.iter().filter(|f| out.contains(&f.id)) {
        if f.kind != "cylinder" || covered(f).is_none_or(|c| c >= FULL_ROUND) {
            continue;
        }
        if let Some(r) = f.radius.filter(|r| *r < limit - 1e-6) {
            places.push((vec![f.id], r, brep.centre(f)));
        }
    }
    Ok(grouped(places, adj)
        .into_iter()
        .map(|(faces, r, at)| {
            let what = if r <= 0.0 {
                tr!("roto.corner.sharp.what", faces = face_list(&faces))
            } else {
                tr!("roto.corner.what", r = f2(r), faces = face_list(&faces))
            };
            hit(
                rules,
                HitSpec {
                    rule: "ROTO-CORNER",
                    severity: None,
                    what,
                    detail: faces_near(&faces, at),
                    measure: Some((
                        tr!("roto.corner.measure", r = f2(r)),
                        tr!("roto.corner.limit", min = f2(limit)),
                    )),
                    extra: String::new(),
                    first_fix: None,
                    faces,
                    at,
                },
            )
        })
        .collect())
}

/// ROTO-ANGLE: outside corners of the part (sharp convex edges, convex rounds) narrower than
/// the limit, the angle between the two faces that meet there.
pub fn angles(
    rules: &Rules,
    brep: &Brep,
    out: &BTreeSet<usize>,
    adj: &[Vec<usize>],
) -> Result<Vec<Hit>, String> {
    let least = rules.limit("ROTO-ANGLE", "included_min_deg")?;
    let mut places: Vec<Place> = Vec::new();
    for e in &brep.edges {
        let Some((a, b)) = outside_pair(brep, e, out) else {
            continue;
        };
        if !is_sharp_edge(e, a, b) || is_concave_edge(e, a, b) {
            continue;
        }
        if let (Some((_, na)), Some((_, nb))) = (near(a, e.mid), near(b, e.mid)) {
            let turn = dot(na, nb).clamp(-1.0, 1.0).acos().to_degrees();
            places.push((vec![a.id, b.id], 180.0 - turn, e.mid));
        }
    }
    for f in brep.faces.iter().filter(|f| out.contains(&f.id)) {
        if f.kind != "cylinder" || f.concave != Some(false) {
            continue;
        }
        if let Some(c) = covered(f).map(f64::to_degrees).filter(|c| *c < FIN_END_DEG) {
            places.push((vec![f.id], 180.0 - c, brep.centre(f)));
        }
    }
    places.retain(|p| p.1 < least - ANGLE_TOL_DEG);
    Ok(grouped(places, adj)
        .into_iter()
        .map(|(faces, a, at)| {
            hit(
                rules,
                HitSpec {
                    rule: "ROTO-ANGLE",
                    severity: None,
                    what: tr!("roto.angle.what", deg = f0(a), faces = face_list(&faces)),
                    detail: faces_near(&faces, at),
                    measure: Some((
                        tr!("roto.angle.measure", deg = f1(a)),
                        tr!("roto.angle.limit", min = f0(least)),
                    )),
                    extra: String::new(),
                    first_fix: None,
                    faces,
                    at,
                },
            )
        })
        .collect())
}
