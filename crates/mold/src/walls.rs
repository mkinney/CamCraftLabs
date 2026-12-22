//! Walls (MOLD-WALL), steps in the wall (MOLD-WALL-UNIFORM) and thick sections (MOLD-THICK),
//! from the wall measures and sections of `sample::Field`.
//! Provenance: our own geometry; the limits are in data/mold/rules.json and materials.json.

use crate::catalog::{f1, f2, faces_near, tr};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::material::Material;
use crate::rules::Rules;
use crate::sample::{Field, dist};
use crate::topo::{adjacency, cluster, connected, middle};
use findings::Severity;
use machinability::brep::Brep;
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};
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
            tr!("wall.thin.what", t = f2(nominal), material = id),
            tr!("wall.nominal.measure", t = f2(nominal)),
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
            tr!("wall.thick.what", t = f2(nominal), material = id),
            tr!("wall.nominal.measure", t = f2(nominal)),
            Severity::Costly,
            thick,
        )
    } else if !thin.is_empty() {
        let least = thin
            .iter()
            .filter_map(|f| face_wall(field, *f))
            .fold(f64::MAX, f64::min);
        (
            tr!(
                "wall.faces.what",
                faces = face_list(&thin),
                t = f2(least),
                material = id
            ),
            tr!("wall.faces.measure", t = f2(least)),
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
                tr!("place.part", at = p3(at))
            } else {
                faces_near(&faces, at)
            },
            measure: Some((
                measured,
                tr!("wall.limit", min = lo, max = hi, material = id),
            )),
            extra: tr!("wall.why", material = m.name, min = lo, max = hi),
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
    let source = m.wall_open.clone().unwrap_or_else(|| tr!("source.none"));
    let (a, b) = brep.bbox();
    let at = scale(machinability::geom::add(a, b), 0.5);
    hit(
        rules,
        HitSpec {
            rule: "MOLD-WALL",
            severity: Some(Severity::Note),
            what: tr!("wall.unknown.what", material = id),
            detail: tr!("place.part", at = p3(at)),
            measure: Some((
                tr!("wall.nominal.measure", t = f2(nominal)),
                tr!("wall.unknown.limit", material = id, source = source),
            )),
            extra: tr!("wall.unknown.why", material = m.name, source = source),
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
                what: tr!("thick.what", faces = face_list(&group), section = f2(most)),
                detail: faces_near(&group, at),
                measure: Some((
                    tr!("thick.measure", section = f2(most)),
                    tr!(
                        "thick.limit",
                        max = f2(nominal / ratio),
                        nominal = f2(nominal),
                        ratio = ratio
                    ),
                )),
                extra: tr!("thick.why", nominal = f2(nominal)),
                first_fix: None,
                faces: group,
                at,
            },
        ));
    }
    Ok(out)
}

/// Findings of this rule that repeat over a regular pattern about the pull axis are one row
/// (CamCraftLabs#967): the worst value, the number of places and all the faces. Two findings are
/// the same repeated feature when they stand at the same distance from the pull axis and within
/// this many mm of each other along it: the sampled places of one step can be a few spacings
/// apart along the pull, and the window keeps steps at other heights apart.
const REPEAT_JOIN_MM: f64 = 7.5;
/// A group of at least three findings is a regular pattern when its angles about the pull axis
/// are equally spaced within this share of the mean gap (our own choice: the 16 places of the
/// fluted cup of CamCraftLabs#966 are within 18 % of 22.5 degrees, which is the sampling noise
/// on the places of one step).
const REGULAR_SHARE: f64 = 0.25;

pub fn uniform(
    rules: &Rules,
    brep: &Brep,
    field: &Field,
    nominal: f64,
    pull: V,
) -> Result<Vec<Hit>, String> {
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
        scale(add(field.samples[i].p, field.samples[j].p), 0.5)
    };
    // One cluster of step pairs: one place of the part, with the numbers of its steepest pair.
    struct Place {
        faces: Vec<usize>,
        at: V,
        thick: f64,
        thin: f64,
        change: f64,
        d: f64,
    }
    let mut places = Vec::new();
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
        let Some(&w) = group
            .iter()
            .max_by(|&&a, &&b| pairs[a].2.total_cmp(&pairs[b].2))
        else {
            continue;
        };
        let (i, j, change, d) = pairs[w];
        let (ti, tj) = (field.wall(i).unwrap_or(0.0), field.wall(j).unwrap_or(0.0));
        let at = middle(&group.iter().map(|&k| mid(k)).collect::<Vec<_>>());
        places.push(Place {
            faces: faces.into_iter().collect(),
            at,
            thick: ti.max(tj),
            thin: ti.min(tj),
            change,
            d,
        });
    }
    // The places that repeat over a regular pattern about the pull axis are one row
    // (CamCraftLabs#967): the worst value, the number of places and all the faces.
    let (lo, hi) = brep.bbox();
    let axis = scale(add(lo, hi), 0.5);
    let e0 = if dot(pull, [1.0, 0.0, 0.0]).abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let e1 = unit(sub(e0, scale(pull, dot(e0, pull))));
    let e2 = cross(pull, e1);
    // A place in polar form about the pull axis: (distance from the axis, height along it,
    // angle around it).
    let polar = |p: V| {
        let v = sub(p, axis);
        let h = dot(v, pull);
        let w = sub(v, scale(pull, h));
        (len(w), h, f64::atan2(dot(w, e2), dot(w, e1)))
    };
    let mut out = Vec::new();
    for group in cluster(places.len(), |x, y| {
        let (rx, _, hx) = polar(places[x].at);
        let (ry, _, hy) = polar(places[y].at);
        (rx - ry).abs() <= REPEAT_JOIN_MM && (hx - hy).abs() <= REPEAT_JOIN_MM
    }) {
        let Some(&w) = group
            .iter()
            .max_by(|&&x, &&y| places[x].change.total_cmp(&places[y].change))
        else {
            continue;
        };
        let place = &places[w];
        let faces: Vec<usize> = group
            .iter()
            .flat_map(|&x| places[x].faces.iter().copied())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let base = tr!(
            "uniform.what",
            thick = f2(place.thick),
            thin = f2(place.thin),
            d = f2(place.d)
        );
        let what = if group.len() < 2 {
            base
        } else {
            let mut angles: Vec<f64> = group.iter().map(|&x| polar(places[x].at).2).collect();
            angles.sort_by(f64::total_cmp);
            let repeat = if group.len() >= 3 && regular(&angles) {
                tr!(
                    "uniform.repeat.every",
                    n = group.len(),
                    gap = f1(std::f64::consts::TAU.to_degrees() / group.len() as f64)
                )
            } else {
                tr!("uniform.repeat", n = group.len())
            };
            format!("{base}. {repeat}")
        };
        out.push(hit(
            rules,
            HitSpec {
                rule: "MOLD-WALL-UNIFORM",
                severity: None,
                what,
                detail: faces_near(&faces, place.at),
                measure: Some((
                    tr!(
                        "uniform.measure",
                        change = f2(place.change),
                        d = f2(place.d)
                    ),
                    tr!(
                        "uniform.limit",
                        min = f2(taper * place.change),
                        ratio = taper
                    ),
                )),
                extra: String::new(),
                first_fix: None,
                faces,
                at: place.at,
            },
        ));
    }
    Ok(out)
}

/// True when the angles of the places of one group, sorted, are equally spaced around the pull
/// axis (CamCraftLabs#967): every gap is within REGULAR_SHARE of the mean gap.
fn regular(angles: &[f64]) -> bool {
    let mean = std::f64::consts::TAU / angles.len() as f64;
    let mut gaps: Vec<f64> = Vec::new();
    for k in 0..angles.len() {
        let next = if k + 1 < angles.len() {
            angles[k + 1]
        } else {
            angles[0] + std::f64::consts::TAU
        };
        gaps.push(next - angles[k]);
    }
    gaps.iter()
        .all(|g| (g - mean).abs() <= REGULAR_SHARE * mean)
}
