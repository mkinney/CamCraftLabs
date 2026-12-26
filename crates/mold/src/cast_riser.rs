//! CAST-RISER of the casting part check (CamCraftLabs#235): a feeder on each thick section, or the
//! finding that none can stand there, with the way of the feed from the nearest place that can
//! have one (`cast_path`, CamCraftLabs#1406).
//! Provenance: our own geometry; the rule and its sources are in data/mold/rules/CAST-RISER.json.

use crate::cast::Feeder;
use crate::cast_path::{Way, way};
use crate::catalog::{f1, faces_near, sentences, t, tr};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::sample::Field;
use crate::voxels::Grid;
use findings::Severity;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, dot, scale, sub};

/// Voxels in the nominal wall, for the way of the feed.
const PER_WALL: f64 = 4.0;

/// The feeders of the thick sections `thick`, the faces of those that can have none, and the
/// findings.
pub struct Risers {
    pub hits: Vec<Hit>,
    pub feeders: Vec<Feeder>,
    pub unfed: Vec<Vec<usize>>,
}

pub fn check(
    rules: &Rules,
    (brep, mesh, field): (&Brep, &Mesh, &Field),
    thick: Vec<Hit>,
    nominal: f64,
    pull: V,
) -> Risers {
    let (mut hits, mut feeders, mut without) = (Vec::new(), Vec::new(), Vec::new());
    for h in thick {
        match top_point(mesh, field, &h.faces, pull) {
            Some((at, section)) => {
                hits.push(riser_note(rules, &h, section));
                feeders.push(Feeder {
                    at,
                    section,
                    faces: h.faces,
                });
            }
            None => without.push(h),
        }
    }
    if !without.is_empty() {
        let heaviest = heaviest(brep, mesh, field, pull);
        let places = if feeders.is_empty() {
            heaviest.as_slice()
        } else {
            &feeders
        };
        let grid = Grid::build(mesh, Grid::size_for(mesh, nominal / PER_WALL));
        for h in &without {
            let way = heart(field, &h.faces).and_then(|p| way(&grid, p, places, pull));
            hits.push(unfed_hit(rules, h, way));
        }
    }
    Risers {
        hits,
        feeders,
        unfed: without.into_iter().map(|h| h.faces).collect(),
    }
}

/// The middle of the thickest section behind `faces`.
fn heart(field: &Field, faces: &[usize]) -> Option<V> {
    let of = |i: &usize| faces.contains(&field.samples[*i].face);
    let i = (0..field.samples.len())
        .filter(of)
        .max_by(|a, b| field.section(*a).total_cmp(&field.section(*b)))?;
    let s = &field.samples[i];
    Some(sub(s.p, scale(s.n, field.section(i) / 2.0)))
}

/// The heaviest place of the part that an open feeder can stand on.
pub fn heaviest(brep: &Brep, mesh: &Mesh, field: &Field, pull: V) -> Option<Feeder> {
    let all: Vec<usize> = brep.faces.iter().map(|f| f.id).collect();
    top_point(mesh, field, &all, pull).map(|(at, section)| Feeder {
        at,
        section,
        faces: Vec::new(),
    })
}

/// The thickest place among `faces` that looks up the pull (within about 8 degrees) with
/// nothing of the part above it: where an open feeder can stand.
fn top_point(mesh: &Mesh, field: &Field, faces: &[usize], pull: V) -> Option<(V, f64)> {
    let mut best: Option<(V, f64)> = None;
    for (i, sm) in field.samples.iter().enumerate() {
        if !faces.contains(&sm.face) || dot(sm.n, pull) < 0.99 {
            continue;
        }
        if mesh.blocked(add(sm.p, scale(sm.n, 1e-3)), pull) {
            continue;
        }
        let sec = field.section(i);
        if best.is_none_or(|(_, b)| sec > b + 1e-9) {
            best = Some((sm.p, sec));
        }
    }
    best
}

fn riser_note(rules: &Rules, h: &Hit, section: f64) -> Hit {
    let what = tr!(
        "cast_check.riser",
        faces = face_list(&h.faces),
        section = format!("{section:.2}")
    );
    riser(rules, h, Some(Severity::Note), what, String::new())
}

fn unfed_hit(rules: &Rules, h: &Hit, way: Option<Way>) -> Hit {
    let way = match way {
        None => String::new(),
        Some(Way {
            feeder,
            neck: Some((at, thick)),
        }) => tr!(
            "cast_path.narrow",
            feeder = p3(feeder),
            thick = f1(thick),
            at = p3(at)
        ),
        Some(Way { feeder, neck: None }) => tr!("cast_path.open", feeder = p3(feeder)),
    };
    let what = tr!("cast_check.unfed", faces = face_list(&h.faces));
    let extra = sentences(&[t("cast_check.unfed_fix").to_string(), way]);
    riser(rules, h, None, what, extra)
}

fn riser(rules: &Rules, h: &Hit, severity: Option<Severity>, what: String, extra: String) -> Hit {
    let why = &h.finding.why;
    hit(
        rules,
        HitSpec {
            rule: "CAST-RISER",
            severity,
            what,
            detail: faces_near(&h.faces, h.at),
            measure: why.measured.clone().zip(why.limit.clone()),
            extra,
            first_fix: None,
            faces: h.faces.clone(),
            at: h.at,
        },
    )
}
