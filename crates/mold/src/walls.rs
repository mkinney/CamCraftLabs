//! Walls (MOLD-WALL), steps in the wall (MOLD-WALL-UNIFORM) and thick sections (MOLD-THICK),
//! from the wall measures and sections of `sample::Field`.
//! Provenance: our own geometry; the limits are in data/mold/rules.json and materials.json.

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::material::Material;
use crate::rules::Rules;
use crate::sample::{Field, dist};
use crate::topo::{adjacency, cluster, connected, middle};
use findings::Severity;
use machinability::brep::Brep;
use machinability::geom::{dot, scale};
use std::collections::BTreeSet;

/// A face is part of a thick section when more than this share of its samples are thick.
const THICK_SHARE: f64 = 0.25;
/// Two wall measures differ when they differ by more than this (mm) plus a tenth of the
/// thinner one (our measuring tolerance, not a design limit).
const STEP_TOL_MM: f64 = 0.1;
/// Step pairs closer than this (mm) are one place in the part.
const STEP_JOIN_MM: f64 = 5.0;

/// The median wall measure of each face (None when the face measures no wall).
pub fn face_wall(field: &Field, face: usize) -> Option<f64> {
    let mut w: Vec<f64> = field
        .of_face(face)
        .into_iter()
        .filter_map(|i| field.wall(i))
        .collect();
    if w.is_empty() {
        return None;
    }
    w.sort_by(f64::total_cmp);
    Some(w[w.len() / 2])
}

/// MOLD-WALL; the faces of `exempt` (a marked living hinge, MOLD-HINGE) are not measured.
pub fn wall(
    rules: &Rules,
    brep: &Brep,
    field: &Field,
    nominal: f64,
    mat: (&str, &Material),
    exempt: &[usize],
) -> Vec<Hit> {
    let (id, m) = mat;
    let Some([lo, hi]) = m.wall_mm else {
        return vec![not_checked(rules, brep, nominal, mat)];
    };
    let thin: Vec<usize> = brep
        .faces
        .iter()
        .filter(|f| !exempt.contains(&f.id))
        .filter(|f| face_wall(field, f.id).is_some_and(|t| t < lo - 1e-6))
        .map(|f| f.id)
        .collect();
    let (what, measured, severity, faces) = if nominal < lo - 1e-6 {
        (
            format!("the nominal wall is {nominal:.2} mm, thinner than {id} fills"),
            format!("nominal wall {nominal:.2} mm"),
            Severity::WillFail,
            thin,
        )
    } else if nominal > hi + 1e-6 {
        let thick: Vec<usize> = brep
            .faces
            .iter()
            .filter(|f| !exempt.contains(&f.id))
            .filter(|f| face_wall(field, f.id).is_some_and(|t| t > hi + 1e-6))
            .map(|f| f.id)
            .collect();
        (
            format!("the nominal wall is {nominal:.2} mm, thicker than {id} takes"),
            format!("nominal wall {nominal:.2} mm"),
            Severity::Costly,
            thick,
        )
    } else if !thin.is_empty() {
        let least = thin
            .iter()
            .filter_map(|f| face_wall(field, *f))
            .fold(f64::MAX, f64::min);
        (
            format!(
                "faces {} are {least:.2} mm thick, thinner than {id} fills",
                face_list(&thin)
            ),
            format!("wall {least:.2} mm"),
            Severity::WillFail,
            thin,
        )
    } else {
        return Vec::new();
    };
    let at = if faces.is_empty() {
        let (a, b) = brep.bbox();
        scale(machinability::geom::add(a, b), 0.5)
    } else {
        middle(
            &faces
                .iter()
                .filter_map(|f| brep.faces.get(*f))
                .map(|f| brep.centre(f))
                .collect::<Vec<_>>(),
        )
    };
    vec![hit(
        rules,
        HitSpec {
            rule: "MOLD-WALL",
            severity: Some(severity),
            what,
            detail: if faces.is_empty() {
                format!("whole part, centre {}", p3(at))
            } else {
                format!("faces {} near {}", face_list(&faces), p3(at))
            },
            measure: Some((measured, format!("{lo} to {hi} mm for {id}"))),
            extra: format!("The range for {} is {lo} to {hi} mm.", m.name),
            first_fix: None,
            faces,
            at,
        },
    )]
}

/// The note that the wall is not checked, when no checked source gives the material's wall
/// range (CamCraftLabs#609): said, never left out in silence.
fn not_checked(rules: &Rules, brep: &Brep, nominal: f64, mat: (&str, &Material)) -> Hit {
    let (id, m) = mat;
    let open = m.wall_open.as_deref().unwrap_or("no source");
    let (a, b) = brep.bbox();
    let at = scale(machinability::geom::add(a, b), 0.5);
    hit(
        rules,
        HitSpec {
            rule: "MOLD-WALL",
            severity: Some(Severity::Note),
            what: format!("the wall is not checked: no wall range is known for {id}"),
            detail: format!("whole part, centre {}", p3(at)),
            measure: Some((
                format!("nominal wall {nominal:.2} mm"),
                format!("not known for {id} ({open})"),
            )),
            extra: format!(
                "No checked source gives a wall range for {} ({open}); check the wall with the resin maker's data.",
                m.name
            ),
            first_fix: None,
            faces: Vec::new(),
            at,
        },
    )
}

/// The section above which a sample is thick: the nominal wall over the ratio, plus half the
/// sample spacing (the ball is measured on the sample points).
pub fn thick_limit(rules: &Rules, field: &Field, nominal: f64) -> Result<f64, String> {
    Ok(nominal / rules.limit("MOLD-THICK", "wall_ratio")? + field.spacing / 2.0)
}

pub fn thick(rules: &Rules, brep: &Brep, field: &Field, nominal: f64) -> Result<Vec<Hit>, String> {
    let ratio = rules.limit("MOLD-THICK", "wall_ratio")?;
    let limit = thick_limit(rules, field, nominal)?;
    let mut faces = Vec::new();
    for f in &brep.faces {
        let idx = field.of_face(f.id);
        let n = idx.iter().filter(|&&i| field.section(i) > limit).count();
        if !idx.is_empty() && n as f64 > THICK_SHARE * idx.len() as f64 {
            faces.push(f.id);
        }
    }
    let adj = adjacency(brep);
    let mut out = Vec::new();
    for group in connected(&faces, &adj) {
        let (mut most, mut points) = (0.0f64, Vec::new());
        for (i, sm) in field.samples.iter().enumerate() {
            if group.contains(&sm.face) && field.section(i) > limit {
                most = most.max(field.section(i));
                points.push(sm.p);
            }
        }
        let at = middle(&points);
        out.push(hit(
            rules,
            HitSpec {
                rule: "MOLD-THICK",
                severity: None,
                what: format!(
                    "the section at faces {} is {most:.2} mm across",
                    face_list(&group)
                ),
                detail: format!("faces {} near {}", face_list(&group), p3(at)),
                measure: Some((
                    format!("section {most:.2} mm"),
                    format!(
                        "at most {:.2} mm (nominal wall {nominal:.2} mm / {ratio})",
                        nominal / ratio
                    ),
                )),
                extra: format!("The nominal wall of the part is {nominal:.2} mm."),
                first_fix: None,
                faces: group,
                at,
            },
        ));
    }
    Ok(out)
}

pub fn uniform(rules: &Rules, field: &Field, nominal: f64) -> Result<Vec<Hit>, String> {
    let taper = rules.limit("MOLD-WALL-UNIFORM", "taper_ratio")?;
    let top = thick_limit(rules, field, nominal)?;
    let walls: Vec<(usize, f64)> = (0..field.samples.len())
        .filter_map(|i| field.wall(i).filter(|t| *t <= top).map(|t| (i, t)))
        .collect();
    // (i, j, change, distance): the steepest change seen from each sample
    let mut pairs: Vec<(usize, usize, f64, f64)> = Vec::new();
    for (a, &(i, ti)) in walls.iter().enumerate() {
        let (pi, ni) = (field.samples[i].p, field.samples[i].n);
        let mut best: Option<(usize, usize, f64, f64)> = None;
        for &(j, tj) in &walls[a + 1..] {
            let change = (ti - tj).abs();
            if change <= STEP_TOL_MM + 0.1 * ti.min(tj) || dot(ni, field.samples[j].n) < 0.99 {
                continue;
            }
            let d = dist(pi, field.samples[j].p);
            if d < taper * change && best.is_none_or(|b| change / d.max(1e-9) > b.2 / b.3.max(1e-9))
            {
                best = Some((i, j, change, d));
            }
        }
        pairs.extend(best);
    }
    let mid = |k: usize| {
        let (i, j, _, _) = pairs[k];
        scale(
            machinability::geom::add(field.samples[i].p, field.samples[j].p),
            0.5,
        )
    };
    let mut out = Vec::new();
    for group in cluster(pairs.len(), |a, b| dist(mid(a), mid(b)) <= STEP_JOIN_MM) {
        let faces: BTreeSet<usize> = group
            .iter()
            .flat_map(|&k| {
                [
                    field.samples[pairs[k].0].face,
                    field.samples[pairs[k].1].face,
                ]
            })
            .collect();
        let faces: Vec<usize> = faces.into_iter().collect();
        let Some(&w) = group
            .iter()
            .max_by(|&&a, &&b| pairs[a].2.total_cmp(&pairs[b].2))
        else {
            continue;
        };
        let (i, j, change, d) = pairs[w];
        let (ti, tj) = (field.wall(i).unwrap_or(0.0), field.wall(j).unwrap_or(0.0));
        let at = middle(&group.iter().map(|&k| mid(k)).collect::<Vec<_>>());
        out.push(hit(
            rules,
            HitSpec {
                rule: "MOLD-WALL-UNIFORM",
                severity: None,
                what: format!(
                    "the wall goes from {:.2} to {:.2} mm within {d:.2} mm",
                    ti.max(tj),
                    ti.min(tj)
                ),
                detail: format!("faces {} near {}", face_list(&faces), p3(at)),
                measure: Some((
                    format!("change {change:.2} mm within {d:.2} mm"),
                    format!(
                        "taper over at least {:.2} mm ({taper} x the change)",
                        taper * change
                    ),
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
