//! Walls (MOLD-WALL), steps in the wall (MOLD-WALL-UNIFORM) and thick sections (MOLD-THICK),
//! from the wall measures and sections of `sample::Field`.
//! Provenance: our own geometry; the limits are in data/mold/rules.json and materials.json.

use crate::abrupt;
use crate::axis::Axis;
use crate::catalog::{f1, f2, faces_near, tr};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::material::Material;
use crate::readings::{apart, change_of, walls_of};
use crate::refine;
use crate::repeat::{rows, same_change, same_faces};
use crate::ring;
use crate::rounds::Rounds;
use crate::rules::Rules;
use crate::sample::Field;
use crate::topo::{adjacency, connected, middle};
use findings::Severity;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, scale};
use std::collections::BTreeSet;

/// A face is part of a thick section when more than this share of its samples are thick.
const THICK_SHARE: f64 = 0.25;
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
/// sample spacing (the ball is measured on the sample points). It is never under the limit of
/// MOLD-THICK itself, which takes the median of all wall measures of `field`: MOLD-WALL-VAR asks
/// with a nominal wall of its own that leaves the tapers out, and a wall between the two limits
/// was in neither rule (CamCraftLabs#1170).
pub fn thick_limit(rules: &Rules, field: &Field, nominal: f64) -> Result<f64, String> {
    let nominal = field.nominal().map_or(nominal, |all| all.max(nominal));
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

/// MOLD-WALL-UNIFORM, on samples of its own (`refine`, CamCraftLabs#967). On a large part, whose
/// samples are wider apart than the caller asked for, finer samples of the faces with a step decide.
/// A step that only `field` shows counts too, with none found within reach, or (without finer samples)
/// with only smaller ones there (`abrupt`).
pub fn uniform(
    rules: &Rules,
    brep: &Brep,
    mesh: &Mesh,
    field: &Field,
    nominal: f64,
    pull: V,
    asked: f64,
) -> Result<Vec<Hit>, String> {
    let taper = rules.limit("MOLD-WALL-UNIFORM", "taper_ratio")?;
    // One limit for both looks, the one of MOLD-THICK: a lower one for the finer samples would
    // leave a step to a section between the two limits to neither rule.
    let top = thick_limit(rules, field, nominal)?;
    let rounds = Rounds::of(brep, mesh);
    let mut found = refine::find(brep, mesh, (field.spacing, asked, top), taper, &rounds);
    abrupt::add_missed(field, (taper, top, STEP_JOIN_MM), &rounds, &mut found);
    let (field, pairs) = found;
    let mids: Vec<V> = pairs
        .iter()
        .map(|&(i, j, _, _)| scale(add(field.samples[i].p, field.samples[j].p), 0.5))
        .collect();
    // One cluster of step pairs: one place of the part, with the numbers of its steepest pair.
    struct Place {
        faces: Vec<usize>,
        at: V,
        thick: f64,
        thin: f64,
        change: f64,
        d: f64,
    }
    // The place `at`, on these faces, with the numbers of the pair `w`.
    let place = |faces: Vec<usize>, at: V, w: usize| {
        let [thin, thick] = walls_of(&field, &pairs[w]);
        Place {
            faces,
            at,
            thick,
            thin,
            change: change_of(&field, &pairs[w]),
            d: apart(&field, &pairs[w]),
        }
    };
    let steepest = |group: &[usize]| {
        let all = group.iter().copied();
        let change = |k: usize| change_of(&field, &pairs[k]);
        all.max_by(|&a, &b| change(a).total_cmp(&change(b)))
    };
    let mut places = Vec::new();
    // First the steps that are there on every copy of their faces about the pull axis; the other
    // ones by the places where the samples found them.
    let axis = Axis::of(mesh, pull);
    let axis = axis.steady(brep, mesh);
    let (repeats, rest) = ring::repeats((brep, mesh, &axis), &field, &pairs, STEP_JOIN_MM);
    let rest_mids: Vec<V> = rest.iter().map(|&k| mids[k]).collect();
    for group in refine::near_groups(&rest_mids, STEP_JOIN_MM) {
        let group: Vec<usize> = group.into_iter().map(|k| rest[k]).collect();
        let faces: BTreeSet<usize> = group
            .iter()
            .flat_map(|&k| {
                [
                    field.samples[pairs[k].0].face,
                    field.samples[pairs[k].1].face,
                ]
            })
            .collect();
        let Some(w) = steepest(&group) else {
            continue;
        };
        let at = middle(&group.iter().map(|&k| mids[k]).collect::<Vec<_>>());
        places.push(place(faces.into_iter().collect(), at, w));
    }
    // The places that repeat over a regular pattern about the pull axis are one row
    // (CamCraftLabs#967): the worst value, the number of places and all the faces.
    let polars: Vec<_> = places.iter().map(|p| axis.polar(p.at)).collect();
    // The same change on faces of one kind and size: the 16 flutes of a cup, not two other steps.
    let face_places = crate::faceids::places(brep);
    let shapes = |x: usize| -> Vec<(&str, f64)> {
        let faces = places[x]
            .faces
            .iter()
            .filter_map(|&id| crate::faceids::face(brep, &face_places, id));
        faces.map(|f| (f.kind.as_str(), f.area)).collect()
    };
    let alike = |x: usize, y: usize| {
        same_change(places[x].change, places[y].change) && same_faces(shapes(x), shapes(y))
    };
    // Each row: its place with the largest change and all the faces, the number of places it is
    // measured at, the turns of its pattern, and the range of the change at those places
    // (CamCraftLabs#1061).
    let mut found: Vec<(Place, usize, usize, (f64, f64))> = Vec::new();
    for repeat in repeats {
        let w = repeat.shown;
        found.push((
            place(repeat.faces, mids[w], w),
            repeat.count,
            repeat.turns,
            repeat.range,
        ));
    }
    for group in rows(&polars, alike) {
        let largest = |x: &&usize, y: &&usize| places[**x].change.total_cmp(&places[**y].change);
        let Some(&w) = group.iter().max_by(largest) else {
            continue;
        };
        let faces = group.iter().flat_map(|&x| places[x].faces.iter().copied());
        let faces: BTreeSet<usize> = faces.collect();
        let place = Place {
            faces: faces.into_iter().collect(),
            ..places[w]
        };
        let changes = group.iter().map(|&x| places[x].change);
        let range = (
            changes.clone().fold(f64::INFINITY, f64::min),
            changes.fold(f64::NEG_INFINITY, f64::max),
        );
        found.push((place, group.len(), group.len(), range));
    }
    let mut out = Vec::new();
    for (place, count, turns, range) in found {
        let faces = place.faces;
        let base = tr!(
            "uniform.what",
            thick = f2(place.thick),
            thin = f2(place.thin),
            d = f2(place.d)
        );
        let what = if count < 2 {
            base
        } else {
            let gap = f1(std::f64::consts::TAU.to_degrees() / turns as f64);
            // The steps of a row are "the same" only when they show the same change; when they
            // differ, the text gives the range rather than claiming one step (CamCraftLabs#1061).
            // A spacing only when the step is at every turn of its pattern: the places of a
            // partial one need not be evenly spaced (CamCraftLabs#1061 review).
            let (lo, hi) = range;
            let key = match (f2(lo) != f2(hi), count == turns) {
                (true, true) => "uniform.repeat.like",
                (true, false) => "uniform.repeat.like.some",
                (false, true) => "uniform.repeat.every",
                (false, false) => "uniform.repeat.some",
            };
            let (lo, hi) = (f2(lo), f2(hi));
            let repeat = tr!(key, lo = lo, hi = hi, n = count, gap = gap);
            format!("{base}{} {repeat}", machinability::text::full_stop())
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
