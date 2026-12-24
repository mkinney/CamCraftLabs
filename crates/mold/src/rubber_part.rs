//! The geometry rules of molded rubber that need no wall or undercut measure (CamCraftLabs#619):
//! RUBBER-HOLE (a round hole's depth against its diameter, and its diameter), RUBBER-CORNER (the
//! radius of a corner seen along the pull, that is of an edge or a round that runs along the
//! pull) and RUBBER-PARTING-EDGE (a round on an edge that lies on the parting plane).
//! Provenance: our own geometry on the B-rep of machinability's reader; the numbers and their
//! source (Minnesota Rubber and Plastics, 2011, pp. 2-4 and 2-5) are in data/mold/rules.json.

use crate::catalog::{f1, f2, t, tr};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::round_radius::straight;
use crate::rubber_round::rings;
use crate::rules::Rules;
use crate::sample::dist;
use crate::topo::{cluster, is_sharp_edge, middle, pair};
use findings::Severity;
use machinability::brep::{Brep, Edge, Face};
use machinability::cyl::{self, CylGroup};
use machinability::geom::{V, cross, dot, len, scale, sub, unit};
use std::collections::BTreeSet;

/// A line or axis counts as along the pull (or across it) within this cosine (about 0.8 degree).
const ALONG: f64 = 0.9999;
const ACROSS: f64 = 0.01;
/// A round that spans more than this many degrees is a post or a boss, not a corner or an edge
/// radius.
const ROUND_SPAN: f64 = 100.0;
/// The slack on a limit, in the unit of the limit.
const SLACK: f64 = 1e-6;

/// RUBBER-HOLE for each round hole: deeper than `depth_ratio` x its diameter, or narrower than
/// `dia_min_mm`.
pub fn holes(rules: &Rules, holes: &[CylGroup]) -> Result<Vec<Hit>, String> {
    let ratio = rules.limit("RUBBER-HOLE", "depth_ratio")?;
    let least = rules.limit("RUBBER-HOLE", "dia_min_mm")?;
    let mut out = Vec::new();
    for g in holes {
        let d = 2.0 * g.radius;
        if !(d.is_finite() && d > 0.0 && g.depth.is_finite()) {
            continue;
        }
        let deep = g.depth / d;
        let place = tr!(
            "rubber.part.place.faces",
            faces = face_list(&g.faces),
            at = p3(g.centre)
        );
        let mut push = |what: String, measure: (String, String)| {
            out.push(hit(
                rules,
                HitSpec {
                    rule: "RUBBER-HOLE",
                    severity: None,
                    what,
                    detail: place.clone(),
                    measure: Some(measure),
                    extra: String::new(),
                    first_fix: None,
                    faces: g.faces.clone(),
                    at: g.centre,
                },
            ));
        };
        if deep > ratio + SLACK {
            push(
                tr!(
                    "rubber.part.hole.deep.what",
                    d = f2(d),
                    depth = f1(g.depth),
                    faces = face_list(&g.faces),
                    deep = f1(deep)
                ),
                (
                    tr!("rubber.part.hole.deep.measure", deep = f1(deep)),
                    tr!("rubber.part.hole.deep.limit", ratio = ratio),
                ),
            );
        }
        if d < least - SLACK {
            push(
                tr!(
                    "rubber.part.hole.narrow.what",
                    d = f2(d),
                    faces = face_list(&g.faces)
                ),
                (
                    tr!("rubber.part.hole.narrow.measure", d = f2(d)),
                    tr!("rubber.part.hole.narrow.limit", least = least),
                ),
            );
        }
    }
    Ok(out)
}

/// The angle in degrees that the vertices of cylinder face `f` span about its axis.
fn span_deg(f: &Face) -> Option<f64> {
    let (axis, origin) = (unit(f.axis?), f.origin?);
    let radial = |v: V| {
        let d = sub(v, origin);
        sub(d, scale(axis, dot(d, axis)))
    };
    let first = f
        .vertices
        .iter()
        .map(|v| radial(*v))
        .find(|r| len(*r) > 1e-9)?;
    let (e1, e2) = (unit(first), cross(axis, unit(first)));
    let angles: Vec<f64> = f
        .vertices
        .iter()
        .map(|v| radial(*v))
        .filter(|r| len(*r) > 1e-9)
        .map(|r| dot(r, e2).atan2(dot(r, e1)).to_degrees())
        .collect();
    let lo = angles.iter().copied().fold(f64::MAX, f64::min);
    let hi = angles.iter().copied().fold(f64::MIN, f64::max);
    Some(hi - lo)
}

/// The sharp edges of the part that run along the pull, grouped where they meet: a sharp corner
/// of the outline seen along the pull. `skip` are edges that another finding has (a knife edge).
fn sharp_corners<'a>(brep: &'a Brep, pull: V, skip: &[usize]) -> Vec<Vec<&'a Edge>> {
    let edges: Vec<&Edge> = brep
        .edges
        .iter()
        .enumerate()
        .filter(|(i, _)| !skip.contains(i))
        .map(|(_, e)| e)
        .filter(|e| {
            let d = sub(e.b, e.a);
            e.line
                && len(d) > 1e-6
                && dot(unit(d), pull).abs() > ALONG
                && pair(brep, e).is_some_and(|(a, b)| is_sharp_edge(e, a, b))
        })
        .collect();
    let touches = |i: usize, j: usize| {
        let (a, b) = (edges[i], edges[j]);
        a.faces.iter().any(|f| b.faces.contains(f))
            && [a.a, a.b]
                .iter()
                .any(|p| dist(*p, b.a) < 1e-3 || dist(*p, b.b) < 1e-3)
    };
    cluster(edges.len(), touches)
        .into_iter()
        .map(|g| g.into_iter().map(|k| edges[k]).collect())
        .collect()
}

/// RUBBER-CORNER for the corners seen along `pull`: a sharp edge along the pull, or a round
/// about an axis along it (a convex round, or a concave one that is not a hole) of radius under
/// `radius_better_mm`: costly under `radius_min_mm`, a note between the two limits.
pub fn corners(
    rules: &Rules,
    brep: &Brep,
    pull: V,
    skip_edges: &[usize],
) -> Result<Vec<Hit>, String> {
    let least = rules.limit("RUBBER-CORNER", "radius_min_mm")?;
    let better = rules.limit("RUBBER-CORNER", "radius_better_mm")?;
    let need = tr!("rubber.part.corner.limit", least = least, better = better);
    let mut out = Vec::new();
    for group in sharp_corners(brep, pull, skip_edges) {
        let faces: BTreeSet<usize> = group.iter().flat_map(|e| e.faces.clone()).collect();
        let faces: Vec<usize> = faces.into_iter().collect();
        let at = middle(&group.iter().map(|e| e.mid).collect::<Vec<_>>());
        out.push(hit(
            rules,
            HitSpec {
                rule: "RUBBER-CORNER",
                severity: None,
                what: tr!(
                    "rubber.part.corner.sharp.what",
                    count = group.len(),
                    faces = face_list(&faces)
                ),
                detail: tr!(
                    "rubber.part.place.edges",
                    faces = face_list(&faces),
                    at = p3(at)
                ),
                measure: Some((t("rubber.part.corner.sharp.measure").into(), need.clone())),
                extra: String::new(),
                first_fix: None,
                faces,
                at,
            },
        ));
    }
    let mut rounds: Vec<(Vec<usize>, f64, V)> = Vec::new();
    for g in cyl::groups(brep).into_iter().filter(|g| !g.is_hole()) {
        if dot(g.axis, pull).abs() > ALONG && g.angle.to_degrees() <= ROUND_SPAN {
            rounds.push((g.faces, g.radius, g.centre));
        }
    }
    for f in &brep.faces {
        let along = f
            .axis
            .is_some_and(|a| len(a) > 1e-9 && dot(unit(a), pull).abs() > ALONG);
        if f.kind == "cylinder"
            && f.concave != Some(true)
            && along
            && let Some(r) = f.radius
            && span_deg(f).is_some_and(|s| s <= ROUND_SPAN)
        {
            rounds.push((vec![f.id], r, f.origin.unwrap_or([0.0; 3])));
        }
    }
    // The same round as a freeform face (CamCraftLabs#1081).
    for r in straight(brep) {
        let along = dot(unit(sub(r.ends[1], r.ends[0])), pull).abs() > ALONG;
        if along && r.turn <= ROUND_SPAN {
            rounds.push((vec![r.face], r.round.radius, middle(&r.ends)));
        }
    }
    for (faces, r, at) in rounds {
        if !r.is_finite() || r >= better - SLACK {
            continue;
        }
        let severity = if r < least - SLACK {
            Severity::Costly
        } else {
            Severity::Note
        };
        out.push(hit(
            rules,
            HitSpec {
                rule: "RUBBER-CORNER",
                severity: Some(severity),
                what: tr!(
                    "rubber.part.corner.round.what",
                    r = f2(r),
                    faces = face_list(&faces)
                ),
                detail: tr!(
                    "rubber.part.place.faces",
                    faces = face_list(&faces),
                    at = p3(at)
                ),
                measure: Some((
                    tr!("rubber.part.corner.round.measure", r = f2(r)),
                    need.clone(),
                )),
                extra: String::new(),
                first_fix: None,
                faces,
                at,
            },
        ));
    }
    Ok(out)
}

/// RUBBER-PARTING-EDGE for each convex round that spans no more than a corner round and has a
/// point on the parting plane `parting` (along `pull`): an edge on the parting line that is rounded
/// instead of square. A straight edge has a cylinder about an axis across the pull, the edge of a
/// round part a torus about an axis along it (rubber_round).
pub fn parting_edges(rules: &Rules, brep: &Brep, pull: V, parting: f64) -> Vec<Hit> {
    let on_plane = |f: &Face| -> Vec<V> {
        let on = |v: &&V| (dot(**v, pull) - parting).abs() < 1e-4;
        f.vertices.iter().filter(on).copied().collect()
    };
    let mut rounds: Vec<(Vec<usize>, f64, V)> = Vec::new();
    for f in &brep.faces {
        let across = f
            .axis
            .is_some_and(|a| len(a) > 1e-9 && dot(unit(a), pull).abs() < ACROSS);
        if f.kind != "cylinder" || f.concave == Some(true) || !across {
            continue;
        }
        let Some(r) = f.radius else { continue };
        let on = on_plane(f);
        if !on.is_empty() && span_deg(f).is_some_and(|s| s <= ROUND_SPAN) {
            rounds.push((vec![f.id], r, middle(&on)));
        }
    }
    for g in rings(brep, pull, on_plane) {
        if g.span <= ROUND_SPAN {
            rounds.push((g.faces, g.radius, g.at));
        }
    }
    rounds
        .into_iter()
        .map(|(faces, r, at)| {
            let list = face_list(&faces);
            hit(
                rules,
                HitSpec {
                    rule: "RUBBER-PARTING-EDGE",
                    severity: None,
                    what: tr!("rubber.part.parting.what", r = f2(r), faces = list),
                    detail: tr!("rubber.part.place.face", face = list, at = p3(at)),
                    measure: Some((
                        tr!("rubber.part.parting.measure", r = f2(r)),
                        t("rubber.part.parting.limit").into(),
                    )),
                    extra: String::new(),
                    first_fix: None,
                    faces,
                    at,
                },
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A convex round of radius 2 about the axis along +Y through (0, 0, 2 + `lift`): a quarter
    /// circle (or 270 degrees) whose lowest points are `lift` above z = 0.
    fn round(lift: f64, quarter: bool) -> Brep {
        let (steps, span) = if quarter {
            (8, 90.0_f64)
        } else {
            (16, 270.0_f64)
        };
        let mut vertices = Vec::new();
        for i in 0..=steps {
            let t = (-90.0 - span * i as f64 / steps as f64).to_radians();
            for y in [0.0, 5.0] {
                vertices.push([2.0 * t.cos(), y, 2.0 + lift + 2.0 * t.sin()]);
            }
        }
        let face = Face {
            tolerance: 0.0,
            id: 0,
            kind: "cylinder".into(),
            area: 1.0,
            normal: [0.0, 0.0, -1.0],
            origin: Some([0.0, 0.0, 2.0 + lift]),
            axis: Some([0.0, 1.0, 0.0]),
            radius: Some(2.0),
            concave: Some(false),
            vertices,
            triangles: Vec::new(),
        };
        Brep {
            volume: 1.0,
            faces: vec![face],
            edges: Vec::new(),
        }
    }

    #[test]
    fn a_round_on_the_parting_plane_is_a_finding_and_one_off_it_is_not() {
        let rules = crate::rules::rules().expect("rules");
        let up = [0.0, 0.0, 1.0];
        let on = parting_edges(&rules, &round(0.0, true), up, 0.0);
        assert_eq!(on.len(), 1);
        assert_eq!(on[0].finding.rule_id, "RUBBER-PARTING-EDGE");
        assert_eq!(on[0].finding.severity, Severity::Costly);
        // The round is 1 mm above the parting plane: the edge is not on the parting line.
        assert!(parting_edges(&rules, &round(1.0, true), up, 0.0).is_empty());
        // A round of 270 degrees is a post, not an edge radius.
        assert!(parting_edges(&rules, &round(0.0, false), up, 0.0).is_empty());
    }
}
