//! The size measures of rotational molding (CamCraftLabs#618), read on the part's outside skin:
//! the span across the mold where a hollow rib or passage is, the least wall, solid bosses and
//! large flat panels.
//! Provenance: our own geometry; the limits are in data/mold/rules.json (ROTO-*), from AMCP
//! 706-312, Engineering Design Handbook: Rotational Molding of Plastic Powders (1975).

use crate::bosses::Boss;
use crate::catalog::{f0, f1, f2, faces_near, tr};
use crate::fit::MM_PER_IN;
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::sample::{Field, WALL_OPPOSITE};
use crate::topo::{cluster, connected, middle};
use crate::walls::face_wall;
use machinability::brep::{Brep, Face};
use machinability::geom::{Mesh, V, add, cross, dot, len, scale, unit};
use std::collections::{BTreeMap, BTreeSet};

/// Directions across a flat face tried for its width: every 5 deg.
const PANEL_STEPS: usize = 36;

/// The span, the sample point and the face across, of each sample of each outside face whose
/// wall has the hollow behind it.
type Spans = BTreeMap<usize, Vec<(f64, V, usize)>>;

/// The spans across the mold from the outside skin to the outside skin (see `passages`).
fn skin_spans(brep: &Brep, field: &Field, out: &BTreeSet<usize>) -> Spans {
    let skin = Brep {
        volume: 0.0,
        faces: brep
            .faces
            .iter()
            .filter(|f| out.contains(&f.id))
            .cloned()
            .collect(),
        edges: Vec::new(),
    };
    let mesh = Mesh::from_brep(&skin);
    let mut spans = Spans::new();
    for (i, sm) in field.samples.iter().enumerate() {
        let behind = field.ray.get(i).copied().flatten();
        if !out.contains(&sm.face) || behind.is_none_or(|(_, f)| out.contains(&f)) {
            continue;
        }
        let o = add(sm.p, scale(sm.n, -1e-3));
        if let Some((t, k)) = mesh.hit(o, scale(sm.n, -1.0))
            && let Some(tri) = mesh.tris.get(k)
            && dot(sm.n, tri.n) <= WALL_OPPOSITE
        {
            spans
                .entry(sm.face)
                .or_default()
                .push((t + 1e-3, sm.p, tri.face));
        }
    }
    spans
}

/// ROTO-PASSAGE: where the wall has the hollow behind it, the span across the part from the
/// outside skin to the outside skin (the width of the mold there) under 4 x the nominal wall.
/// A span with no hollow behind the wall (a solid web, a kiss-off, a part with one skin) is not
/// a passage. A face counts by the median of its samples.
pub fn passages(
    rules: &Rules,
    brep: &Brep,
    field: &Field,
    out: &BTreeSet<usize>,
    adj: &[Vec<usize>],
    nominal: f64,
) -> Result<Vec<Hit>, String> {
    let ratio = rules.limit("ROTO-PASSAGE", "width_ratio")?;
    let need = ratio * nominal;
    let mut narrow: BTreeMap<usize, (f64, V, BTreeSet<usize>)> = BTreeMap::new();
    for (face, mut s) in skin_spans(brep, field, out) {
        s.sort_by(|a, b| a.0.total_cmp(&b.0));
        if let Some(mid) = s.get(s.len() / 2)
            && mid.0 < need - 1e-6
        {
            let across = s.iter().filter(|x| x.0 < need).map(|x| x.2).collect();
            narrow.insert(face, (mid.0, mid.1, across));
        }
    }
    // The faces of one passage: neighbours, or faces that look at each other across it.
    let ids: Vec<usize> = narrow.keys().copied().collect();
    let joined = |i: usize, j: usize| {
        let (f, g) = (ids[i], ids[j]);
        connected(&[f, g], adj).len() == 1
            || narrow.get(&f).is_some_and(|x| x.2.contains(&g))
            || narrow.get(&g).is_some_and(|x| x.2.contains(&f))
    };
    let mut hits = Vec::new();
    for group in cluster(ids.len(), joined) {
        let group: Vec<usize> = group.iter().map(|&k| ids[k]).collect();
        let least = group
            .iter()
            .filter_map(|f| narrow.get(f).map(|x| x.0))
            .fold(f64::MAX, f64::min);
        let at = middle(
            &group
                .iter()
                .filter_map(|f| narrow.get(f).map(|x| x.1))
                .collect::<Vec<_>>(),
        );
        hits.push(hit(
            rules,
            HitSpec {
                rule: "ROTO-PASSAGE",
                severity: None,
                what: tr!(
                    "roto.passage.what",
                    width = f1(least),
                    faces = face_list(&group),
                    times = f1(least / nominal),
                    nominal = f2(nominal)
                ),
                detail: faces_near(&group, at),
                measure: Some((
                    tr!("roto.passage.measure", width = f2(least)),
                    tr!("roto.passage.limit", min = f2(need), ratio = ratio),
                )),
                extra: String::new(),
                first_fix: None,
                faces: group,
                at,
            },
        ));
    }
    Ok(hits)
}

/// ROTO-WALL: the faces whose wall measure is under the least wall, as one finding.
pub fn wall(rules: &Rules, brep: &Brep, field: &Field) -> Result<Vec<Hit>, String> {
    let least = rules.limit("ROTO-WALL", "wall_min_in")? * MM_PER_IN;
    let thin: Vec<(usize, f64, V)> = brep
        .faces
        .iter()
        .filter_map(|f| Some((f.id, face_wall(field, f.id)?, brep.centre(f))))
        .filter(|(_, t, _)| *t < least - 1e-6)
        .collect();
    if thin.is_empty() {
        return Ok(Vec::new());
    }
    let t = thin.iter().map(|x| x.1).fold(f64::MAX, f64::min);
    let faces: Vec<usize> = thin.iter().map(|x| x.0).collect();
    let at = middle(&thin.iter().map(|x| x.2).collect::<Vec<_>>());
    Ok(vec![hit(
        rules,
        HitSpec {
            rule: "ROTO-WALL",
            severity: None,
            what: tr!("roto.wall.what", t = f2(t), faces = face_list(&faces)),
            detail: faces_near(&faces, at),
            measure: Some((
                tr!("roto.wall.measure", t = f2(t)),
                tr!("roto.wall.limit", min = f2(least)),
            )),
            extra: String::new(),
            first_fix: None,
            faces,
            at,
        },
    )])
}

/// ROTO-BOSS: a boss of the outside skin whose wall is more than the limit times the nominal
/// wall is solid.
pub fn bosses(
    rules: &Rules,
    found: &[Boss],
    out: &BTreeSet<usize>,
    nominal: f64,
) -> Result<Vec<Hit>, String> {
    let ratio = rules.limit("ROTO-BOSS", "solid_ratio")?;
    Ok(found
        .iter()
        .filter(|b| b.faces.iter().any(|f| out.contains(f)))
        .filter(|b| b.wall() > ratio * nominal + 1e-6)
        .map(|b| {
            hit(
                rules,
                HitSpec {
                    rule: "ROTO-BOSS",
                    severity: None,
                    what: tr!(
                        "roto.boss.what",
                        r = f2(b.radius),
                        faces = face_list(&b.faces),
                        t = f2(b.wall())
                    ),
                    detail: faces_near(&b.faces, b.at),
                    measure: Some((
                        tr!("roto.boss.measure", t = f2(b.wall())),
                        tr!("roto.boss.limit", max = f2(ratio * nominal), ratio = ratio),
                    )),
                    extra: String::new(),
                    first_fix: None,
                    faces: b.faces.clone(),
                    at: b.at,
                },
            )
        })
        .collect())
}

/// The width and the length of a flat face: its least and its greatest extent across it.
pub fn spans(f: &Face) -> Option<(f64, f64)> {
    let n = unit(f.normal);
    let seed = if n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let e1 = unit(cross(n, seed));
    let e2 = cross(n, e1);
    if len(e1) < 0.5 || f.vertices.is_empty() {
        return None;
    }
    let (mut least, mut most) = (f64::MAX, 0.0f64);
    for k in 0..PANEL_STEPS {
        let a = std::f64::consts::PI * k as f64 / PANEL_STEPS as f64;
        let u = add(scale(e1, a.cos()), scale(e2, a.sin()));
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        for v in &f.vertices {
            let t = dot(*v, u);
            lo = lo.min(t);
            hi = hi.max(t);
        }
        least = least.min(hi - lo);
        most = most.max(hi - lo);
    }
    Some((least, most))
}

/// ROTO-PANEL: a flat face of the outside skin wider than the limit in every direction.
pub fn panels(rules: &Rules, brep: &Brep, out: &BTreeSet<usize>) -> Result<Vec<Hit>, String> {
    let limit = rules.limit("ROTO-PANEL", "span_max_mm")?;
    let mut hits = Vec::new();
    for f in brep
        .faces
        .iter()
        .filter(|f| out.contains(&f.id) && f.kind == "plane")
    {
        let Some((w, l)) = spans(f).filter(|(w, _)| *w > limit + 1e-6) else {
            continue;
        };
        let at = brep.centre(f);
        hits.push(hit(
            rules,
            HitSpec {
                rule: "ROTO-PANEL",
                severity: None,
                what: tr!(
                    "roto.panel.what",
                    face = f.id,
                    length = f0(l),
                    width = f0(w)
                ),
                detail: tr!("roto.panel.place", face = f.id, at = p3(at)),
                measure: Some((
                    tr!("roto.panel.measure", width = f0(w)),
                    tr!("roto.panel.limit", max = f0(limit)),
                )),
                extra: String::new(),
                first_fix: None,
                faces: vec![f.id],
                at,
            },
        ));
    }
    Ok(hits)
}
