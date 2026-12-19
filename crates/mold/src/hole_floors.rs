//! Blind-hole floors along the pull; provenance: own mesh geometry, DSM Design Guide,
//! Performance and Value with Engineering Plastics, printed p. 18, figure 38.

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::material::Material;
use crate::rules::Rules;
use findings::Severity;
use machinability::brep::Brep;
use machinability::cyl::CylGroup;
use machinability::geom::{Mesh, V, add, dot, len, scale, sub};
use std::collections::BTreeSet;

const START: f64 = 1e-5;

pub struct Context<'a> {
    pub pull: V,
    pub nominal: Option<f64>,
    pub spacing: f64,
    pub material: &'a Material,
}

/// Faces closing one end: stay within the hole's radius and follow fillets to the floor.
/// A smaller cylindrical bore continues the hole, so its shoulder is not a floor.
fn cap(brep: &Brep, g: &CylGroup, direction: V) -> Option<BTreeSet<usize>> {
    let near = |id: usize| {
        brep.faces.get(id).is_some_and(|f| {
            !f.vertices.is_empty()
                && f.vertices.iter().all(|p| {
                    let delta = sub(*p, g.centre);
                    let axial = dot(delta, direction);
                    len(sub(delta, scale(direction, axial))) <= g.radius + 1e-3
                        && (axial - g.depth / 2.0).abs() <= g.radius + 1e-3
                })
        })
    };
    let mut found = BTreeSet::new();
    let mut pending = g.faces.clone();
    while let Some(id) = pending.pop() {
        for e in brep.edges.iter().filter(|e| e.faces.contains(&id)) {
            for &other in &e.faces {
                if g.faces.contains(&other) || found.contains(&other) {
                    continue;
                }
                let f = brep.faces.get(other)?;
                // Check the joint before the extent test: even a long smaller bore opens
                // this end, and must not be mistaken for the floor below a counterbore.
                if dot(sub(e.mid, g.centre), direction) > g.depth / 2.0 - 1e-3
                    && f.kind == "cylinder"
                    && f.concave == Some(true)
                {
                    return None;
                }
                if near(other) {
                    found.insert(other);
                    pending.push(other);
                }
            }
        }
    }
    (!found.is_empty()).then_some(found)
}

struct Floor {
    thickness: f64,
    faces: Vec<usize>,
    at: V,
}

fn measure(brep: &Brep, mesh: &Mesh, g: &CylGroup, d: V, spacing: f64) -> Option<Floor> {
    let cap = cap(brep, g, d)?;
    // The axis must meet this cap first: an open annulus is not a closed hole.
    let (_, first) = mesh.hit(g.centre, d)?;
    if !cap.contains(&mesh.tris.get(first)?.face) {
        return None;
    }
    let cap_mesh = Mesh {
        tris: mesh
            .tris
            .iter()
            .filter(|t| cap.contains(&t.face))
            .copied()
            .collect(),
        ..Mesh::default()
    };
    let mut floor = Floor {
        thickness: f64::MAX,
        faces: g.faces.iter().copied().chain(cap.iter().copied()).collect(),
        at: g.centre,
    };
    let mut opposite = BTreeSet::new();
    for sample in crate::sample::samples(&cap_mesh, spacing.min(g.radius / 4.0)) {
        if dot(sample.n, d) >= -0.05 {
            continue;
        }
        let Some((distance, tri)) = mesh.hit(add(sample.p, scale(d, START)), d) else {
            continue;
        };
        let target = mesh.tris.get(tri)?;
        // Only the first exit from the material counts, never a sum across an air gap.
        // A drafted side is still an exit, even when almost parallel to the ray.
        // An unusable sample must not discard thinner valid samples elsewhere.
        if dot(target.n, d) <= 0.0 || cap.contains(&target.face) {
            continue;
        }
        let thickness = distance + START;
        opposite.insert(target.face);
        if thickness < floor.thickness {
            floor.thickness = thickness;
            floor.at = sample.p;
        }
    }
    if floor.thickness == f64::MAX {
        return None;
    }
    floor.faces.extend(opposite);
    floor.faces.sort_unstable();
    floor.faces.dedup();
    Some(floor)
}

/// Add the measured floors, merging a thin floor into an existing failing MOLD-WALL report.
pub fn check(
    rules: &Rules,
    brep: &Brep,
    mesh: &Mesh,
    holes: &[CylGroup],
    context: &Context<'_>,
    hits: &mut Vec<Hit>,
) -> Result<(), String> {
    let ratio = rules.limit("MOLD-HOLE-FLOOR", "diameter_ratio")?;
    for g in holes {
        if dot(g.axis, context.pull).abs() < 0.9999 {
            continue;
        }
        for d in [g.axis, scale(g.axis, -1.0)] {
            let Some(floor) = measure(brep, mesh, g, d, context.spacing) else {
                continue;
            };
            let diameter = 2.0 * g.radius;
            let minimum = ratio * diameter;
            let thin = context
                .material
                .wall_mm
                .is_some_and(|[lo, _]| floor.thickness < lo - 1e-6);
            let (rule, severity, limit) = if thin {
                let lo = context.material.wall_mm.map_or(0.0, |[lo, _]| lo);
                (
                    "MOLD-WALL",
                    Severity::WillFail,
                    format!("at least {lo:.2} mm for {}", context.material.name),
                )
            } else if floor.thickness < minimum - 1e-6 {
                (
                    "MOLD-HOLE-FLOOR",
                    Severity::Costly,
                    format!("at least {minimum:.2} mm ({ratio} x diameter)"),
                )
            } else if let Some(wall) = context.nominal.filter(|t| floor.thickness < t - 1e-6) {
                (
                    "MOLD-HOLE-FLOOR",
                    Severity::Note,
                    format!("nominal wall {wall:.2} mm; diameter minimum {minimum:.2} mm"),
                )
            } else {
                continue;
            };
            let what = format!(
                "D{diameter:.2} blind hole has a {:.2} mm floor; {limit}",
                floor.thickness
            );
            let measured = format!(
                "floor {:.2} mm ({:.1}% of diameter)",
                floor.thickness,
                100.0 * floor.thickness / diameter
            );
            if thin
                && let Some(wall) = hits.iter_mut().find(|h| {
                    h.finding.rule_id == "MOLD-WALL" && h.finding.severity == Severity::WillFail
                })
            {
                wall.finding.what.push_str(&format!("; {what}"));
                wall.finding
                    .why
                    .text
                    .push_str(&format!(" {measured}; {limit}."));
                wall.faces.extend(floor.faces);
                wall.faces.sort_unstable();
                wall.faces.dedup();
                continue;
            }
            hits.push(hit(rules, HitSpec {
                rule,
                severity: Some(severity),
                what,
                detail: format!("faces {} near {}", face_list(&floor.faces), p3(floor.at)),
                measure: Some((measured, limit)),
                extra: "Thickness is sampled along the pull through the floor. The nominal-wall note is our screening choice. A thin floor may mark the opposite surface; keep a uniform wall and round the inside floor corner (MOLD-CORNER).".into(),
                first_fix: thin.then(|| findings::Suggestion {
                    fix: "Make the hole shallower, use a through hole, or core the opposite face to leave a uniform floor.".into(),
                    trade_off: "A through hole changes function; coring the other side changes its surface.".into(),
                    confidence: findings::Confidence::Sure,
                }),
                faces: floor.faces,
                at: floor.at,
            }));
        }
    }
    Ok(())
}
