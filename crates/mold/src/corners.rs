//! Inside corners (MOLD-CORNER): sharp inside edges, joined into one finding where they meet,
//! and inside radii (concave arcs that do not go round) below the limit.
//! Provenance: our own geometry; the limits are in data/mold/rules.json.

use crate::catalog::{f2, faces_near, tr};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::round_radius::inside_under;
use crate::rules::Rules;
use crate::sample::dist;
use crate::topo::{cluster, is_concave_edge, is_sharp_edge, middle, pair};
use machinability::brep::{Brep, Edge};
use machinability::cyl;
use std::collections::BTreeSet;

/// The smallest inside radius for a nominal wall (none known: the absolute minimum).
pub fn radius_limit(rules: &Rules, nominal: Option<f64>) -> Result<f64, String> {
    let ratio = rules.limit("MOLD-CORNER", "inside_ratio")?;
    let least = rules.limit("MOLD-CORNER", "inside_min_mm")?;
    Ok(nominal.map(|t| ratio * t).unwrap_or(0.0).max(least))
}

/// Two sharp inside edges are one corner finding when they meet or share a face (the floor
/// edges of a pocket, the four corners of a window).
fn touches(a: &Edge, b: &Edge) -> bool {
    a.faces.iter().any(|f| b.faces.contains(f))
        || [a.a, a.b]
            .iter()
            .any(|p| dist(*p, b.a) < 1e-3 || dist(*p, b.b) < 1e-3)
}

/// MOLD-CORNER; an edge or radius on a face of `skip` is left out (the faces of lettering that
/// a MOLD-TEXT note stands for, CamCraftLabs#620).
pub fn check(
    rules: &Rules,
    brep: &Brep,
    nominal: Option<f64>,
    skip: &[usize],
) -> Result<Vec<Hit>, String> {
    let limit = radius_limit(rules, nominal)?;
    Ok(check_limit(rules, brep, "MOLD-CORNER", limit, skip))
}

/// Sharp inside edges and inside radii under `limit` mm, as findings of `rule` (MOLD-CORNER,
/// or CAST-FILLET for a casting mold); none on a face of `skip`.
pub fn check_limit(
    rules: &Rules,
    brep: &Brep,
    rule: &'static str,
    limit: f64,
    skip: &[usize],
) -> Vec<Hit> {
    let keep = |faces: &[usize]| !faces.iter().any(|f| skip.contains(f));
    limit_where(rules, brep, rule, limit, &keep)
}

/// MOLD-CORNER on the faces `on` only: the edges and radii that touch one of them (the
/// findings that a MOLD-TEXT note stands for, CamCraftLabs#620).
pub fn on_faces(
    rules: &Rules,
    brep: &Brep,
    nominal: Option<f64>,
    on: &[usize],
) -> Result<Vec<Hit>, String> {
    let limit = radius_limit(rules, nominal)?;
    let keep = |faces: &[usize]| faces.iter().any(|f| on.contains(f));
    Ok(limit_where(rules, brep, "MOLD-CORNER", limit, &keep))
}

/// Sharp inside edges and inside radii under `limit` mm whose faces `keep` takes.
fn limit_where(
    rules: &Rules,
    brep: &Brep,
    rule: &'static str,
    limit: f64,
    keep: &dyn Fn(&[usize]) -> bool,
) -> Vec<Hit> {
    let need = tr!("corner.limit", min = f2(limit));
    let sharp: Vec<&Edge> = brep
        .edges
        .iter()
        .filter(|e| keep(&e.faces))
        .filter(|e| {
            pair(brep, e).is_some_and(|(a, b)| is_sharp_edge(e, a, b) && is_concave_edge(e, a, b))
        })
        .collect();
    let mut out = Vec::new();
    for group in cluster(sharp.len(), |i, j| touches(sharp[i], sharp[j])) {
        let faces: BTreeSet<usize> = group.iter().flat_map(|&k| sharp[k].faces.clone()).collect();
        let faces: Vec<usize> = faces.into_iter().collect();
        let at = middle(&group.iter().map(|&k| sharp[k].mid).collect::<Vec<_>>());
        out.push(hit(
            rules,
            HitSpec {
                rule,
                severity: None,
                what: tr!(
                    "corner.sharp.what",
                    n = group.len(),
                    faces = face_list(&faces)
                ),
                detail: tr!("corner.sharp.place", faces = face_list(&faces), at = p3(at)),
                measure: Some((tr!("corner.sharp.measure"), need.clone())),
                extra: String::new(),
                first_fix: None,
                faces,
                at,
            },
        ));
    }
    let rounds = cyl::groups(brep)
        .into_iter()
        .filter(|g| !g.is_hole() && g.radius < limit - 1e-6)
        .map(|g| (g.faces, g.radius, g.centre))
        .chain(inside_under(brep, limit - 1e-6));
    for (faces, r, at) in rounds {
        if !keep(&faces) {
            continue;
        }
        out.push(hit(
            rules,
            HitSpec {
                rule,
                severity: None,
                what: tr!("corner.round.what", r = f2(r), faces = face_list(&faces)),
                detail: faces_near(&faces, at),
                measure: Some((tr!("corner.round.measure", r = f2(r)), need.clone())),
                extra: String::new(),
                first_fix: None,
                faces,
                at,
            },
        ));
    }
    out
}
