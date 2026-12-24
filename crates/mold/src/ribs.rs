//! Ribs (MOLD-RIB): two opposite plane faces that stand on the same wall (each meets it at an
//! inside edge, or through an inside fillet), at least three times as long as the gap between
//! them and at least as high, are a rib. Its thickness and height are compared with the
//! nominal wall; the spacing of neighbouring ribs is checked in `rib_spacing`.
//! Provenance: our own geometry; the limits are in data/mold/rules.json.

use crate::catalog::{f1, f2, rib_place, sentences, tr};
use crate::hit::{Hit, HitSpec, face_list, hit};
use crate::rules::Rules;
use crate::sample::Field;
use crate::topo::{adjacency, is_concave_edge, is_sharp_edge, middle, pair};
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, sub, unit};
use std::collections::{BTreeMap, BTreeSet};

/// A rib is at least this many times as long as it is thick (our own definition of a rib).
const RIB_LENGTH: f64 = 3.0;

#[derive(Debug, Clone)]
pub struct Rib {
    pub sides: [usize; 2],
    pub base: usize,
    /// Every face that both sides meet at an inside corner and that is square to them: the one
    /// the rib stands on (also one that the rib splits in two), and any wall it runs into.
    pub bases: Vec<usize>,
    pub thickness: f64,
    pub height: f64,
    pub length: f64,
    pub at: V,
    /// The normal of the first side, and the direction along the rib.
    pub normal: V,
    pub along: V,
}

/// For each face, the faces it meets at an inside corner, directly or through an inside fillet.
pub(crate) fn inside_neighbours(brep: &Brep) -> Vec<BTreeSet<usize>> {
    let n = brep.faces.len();
    let mut direct = vec![BTreeSet::new(); n];
    for e in &brep.edges {
        if let Some((a, b)) = pair(brep, e)
            && is_sharp_edge(e, a, b)
            && is_concave_edge(e, a, b)
        {
            direct[a.id].insert(b.id);
            direct[b.id].insert(a.id);
        }
    }
    let adj = adjacency(brep);
    let mut out = direct.clone();
    for f in &brep.faces {
        if f.kind == "cylinder" && f.concave == Some(true) {
            for &a in &adj[f.id] {
                for &b in &adj[f.id] {
                    if a != b {
                        out[a].insert(b);
                    }
                }
            }
        }
    }
    out
}

/// The opposite face that the inward rays of a face meet most often, and the median distance.
pub(crate) fn opposite(field: &Field, face: usize) -> Option<(usize, f64)> {
    let mut count: BTreeMap<usize, usize> = BTreeMap::new();
    let mut ts = Vec::new();
    for i in field.of_face(face) {
        if let Some((t, f)) = field.ray[i] {
            *count.entry(f).or_default() += 1;
            ts.push((f, t));
        }
    }
    let (&b, _) = count.iter().max_by_key(|(_, n)| **n)?;
    let mut t: Vec<f64> = ts
        .into_iter()
        .filter(|(f, _)| *f == b)
        .map(|(_, t)| t)
        .collect();
    t.sort_by(f64::total_cmp);
    Some((b, t[t.len() / 2]))
}

/// The floor of a rib that runs from wall to wall and so splits it: a face that side `a` meets
/// at an inside corner, in one plane with a different face that side `b` meets.
fn split_floor(brep: &Brep, inside: &[BTreeSet<usize>], a: &Face, b: &Face) -> Vec<usize> {
    let planes = |side: usize| {
        inside[side]
            .iter()
            .filter_map(|p| brep.faces.get(*p))
            .filter(|p| p.kind == "plane" && dot(p.normal, a.normal).abs() < 0.2)
    };
    planes(a.id)
        .filter(|p| {
            planes(b.id).any(|q| {
                p.id != q.id
                    && dot(p.normal, q.normal) > 0.999
                    && dot(sub(brep.centre(p), brep.centre(q)), p.normal).abs() < 1e-3
            })
        })
        .map(|p| p.id)
        .collect()
}

pub fn find(brep: &Brep, field: &Field, pull: V) -> Vec<Rib> {
    let inside = inside_neighbours(brep);
    // a gusset is its own rule (MOLD-GUSSET), not a rib that is too short
    let gusset: BTreeSet<usize> = crate::gussets::find(brep, field, pull)
        .iter()
        .flat_map(|g| g.sides)
        .collect();
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for a in brep
        .faces
        .iter()
        .filter(|f| f.kind == "plane" && !gusset.contains(&f.id))
    {
        let Some((bid, w)) = opposite(field, a.id) else {
            continue;
        };
        let Some(b) = brep.faces.get(bid).filter(|b| b.kind == "plane") else {
            continue;
        };
        if dot(a.normal, b.normal) > -0.97 || !seen.insert((a.id.min(b.id), a.id.max(b.id))) {
            continue;
        }
        let mut bases: Vec<usize> = inside[a.id]
            .intersection(&inside[b.id])
            .copied()
            .filter(|p| {
                brep.faces
                    .get(*p)
                    .is_some_and(|p| p.kind == "plane" && dot(p.normal, a.normal).abs() < 0.2)
            })
            .collect();
        let Some(&base) = bases.first() else { continue };
        bases.extend(split_floor(brep, &inside, a, b));
        let pn = brep.faces[base].normal;
        let along = unit(cross(a.normal, pn));
        let (length, height) = (brep.extent(a, along), brep.extent(a, pn));
        if length < RIB_LENGTH * w || height < w {
            continue;
        }
        out.push(Rib {
            sides: [a.id, b.id],
            base,
            bases,
            thickness: w,
            height,
            length,
            at: middle(&[brep.centre(a), brep.centre(b)]),
            normal: a.normal,
            along,
        });
    }
    out
}

pub fn check(
    rules: &Rules,
    brep: &Brep,
    field: &Field,
    nominal: f64,
    pull: V,
    limits: &crate::rib_limits::Limits,
) -> Result<Vec<Hit>, String> {
    let tr = rules.limit("MOLD-RIB", "thickness_ratio")?;
    let hr = rules.limit("MOLD-RIB", "height_ratio")?;
    let ribs = find(brep, field, pull);
    let mut out = Vec::new();
    for r in &ribs {
        let (tr, source) = limits.ratio(&[r.base], tr, rules);
        let faces = vec![r.sides[0], r.sides[1]];
        let place = rib_place(&faces, r.base, r.at);
        let mut add = |what: String, measured: String, limit: String| {
            out.push(hit(
                rules,
                HitSpec {
                    rule: "MOLD-RIB",
                    severity: None,
                    what,
                    detail: place.clone(),
                    measure: Some((measured, limit)),
                    extra: sentences(&[
                        tr!(
                            "rib.why",
                            t = f2(r.thickness),
                            height = f1(r.height),
                            length = f1(r.length),
                            nominal = f2(nominal)
                        ),
                        source.clone(),
                    ]),
                    first_fix: None,
                    faces: faces.clone(),
                    at: r.at,
                },
            ));
        };
        if nominal > 1.0 + 1e-6 && r.thickness > tr * nominal + 1e-6 {
            add(
                tr!(
                    "rib.thick.what",
                    faces = face_list(&faces),
                    t = f2(r.thickness)
                ),
                tr!("rib.thick.measure", t = f2(r.thickness)),
                tr!("rib.thick.limit", max = f2(tr * nominal), ratio = tr),
            );
        }
        if r.height > hr * nominal + 1e-6 {
            add(
                tr!(
                    "rib.tall.what",
                    faces = face_list(&faces),
                    height = f1(r.height)
                ),
                tr!("rib.tall.measure", height = f1(r.height)),
                tr!("rib.tall.limit", max = f1(hr * nominal), ratio = hr),
            );
        }
    }
    out.extend(crate::rib_spacing::check(rules, brep, &ribs, nominal)?);
    Ok(out)
}
