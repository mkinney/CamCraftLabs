//! RUBBER-KNIFE-EDGE (CamCraftLabs#619): a rubber edge that runs out to a point, or to a flat
//! narrower than the limit, tears at demolding or deflashing. An edge is a knife edge when the two
//! faces that meet at it form a wedge narrower than the wedge limit (no flat at all), or when a
//! flat narrower than the limit joins two faces that form such a wedge (a lip cut short by a
//! sliver of a flat). The width of the flat is measured by rubber_flat, so a round lip counts the
//! same as a straight one. A lip that ends in a small round is in rubber_tip.
//! Provenance: our own geometry on the B-rep of machinability's reader; the limits and their
//! source (Minnesota Rubber and Plastics, 2011, p. 2-5) are in data/mold/rules.json.

use crate::catalog::{f0, f2, faces_near, tr};
use crate::hit::{Hit, HitSpec, face_list, hit};
use crate::rubber_flat::strip_under;
use crate::rubber_tip::tips;
use crate::rules::Rules;
use crate::sample::dist;
use crate::topo::{cluster, is_concave_edge, is_sharp_edge, middle, near, pair};
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, dot, len, unit};

/// The slack on the least flat, as a share of it: a flat drawn at the limit measures a little under
/// it in a mesh of chords (0.5 % for a ring of 32 segments).
pub const FLAT_SLACK: f64 = 0.01;
/// How far past the width of the flat its other side may lie from a point on this side, in mm: the
/// mesh of a round face is up to its deflection (0.05 mm) off the true surface.
const MESH_OFF: f64 = 0.1;

/// One knife edge: the faces of the wedge, a point on it and the width of its flat in mm (0: it
/// runs out to a line). `edges` are the indexes of `brep.edges` that make it.
pub struct Knife {
    pub faces: Vec<usize>,
    pub at: V,
    pub flat: f64,
    pub wedge: f64,
    pub edges: Vec<usize>,
    /// The tip is a round (or facets and flats that make one), and `flat` is its width across.
    pub round: bool,
}

/// The outward normal of `f` at `p`.
pub fn normal(f: &Face, p: V) -> Option<V> {
    if f.kind == "plane" && len(f.normal) > 1e-9 {
        return Some(unit(f.normal));
    }
    near(f, p).map(|(_, n)| n)
}

/// The angle in degrees of the wedge between two faces with the outward normals `na` and `nb`: 180
/// less the angle between the normals (a square corner is 90).
pub fn wedge_of(na: V, nb: V) -> f64 {
    180.0 - dot(na, nb).clamp(-1.0, 1.0).acos().to_degrees()
}

/// The angle in degrees of the wedge that faces `a` and `b` form at `p`.
fn wedge_deg(a: &Face, b: &Face, p: V) -> Option<f64> {
    Some(wedge_of(normal(a, p)?, normal(b, p)?))
}

/// True when `a` and `b` meet at an angle at `p` and form an outside (convex) edge.
fn outside_edge(e: &Edge, a: &Face, b: &Face) -> bool {
    is_sharp_edge(e, a, b) && !is_concave_edge(e, a, b)
}

/// The knife edges of the part: `flat_min` is the least flat in mm, `wedge_max` the widest wedge
/// in degrees that counts as a knife.
pub fn find(brep: &Brep, flat_min: f64, wedge_max: f64) -> Vec<Knife> {
    let mut out = Vec::new();
    // A wedge that runs out to a line.
    let sharp: Vec<usize> = (0..brep.edges.len())
        .filter(|&i| {
            let e = &brep.edges[i];
            pair(brep, e).is_some_and(|(a, b)| {
                outside_edge(e, a, b)
                    && wedge_deg(a, b, e.mid).is_some_and(|w| w < wedge_max - 1e-6)
            })
        })
        .collect();
    let touches = |i: usize, j: usize| {
        let (a, b) = (&brep.edges[sharp[i]], &brep.edges[sharp[j]]);
        [a.a, a.b]
            .iter()
            .any(|p| dist(*p, b.a) < 1e-3 || dist(*p, b.b) < 1e-3)
    };
    for group in cluster(sharp.len(), touches) {
        let edges: Vec<usize> = group.iter().map(|&k| sharp[k]).collect();
        let mut faces: Vec<usize> = edges
            .iter()
            .flat_map(|&i| brep.edges[i].faces.clone())
            .collect();
        faces.sort_unstable();
        faces.dedup();
        let mids: Vec<V> = edges.iter().map(|&i| brep.edges[i].mid).collect();
        let wedge = edges
            .iter()
            .filter_map(|&i| {
                let e = &brep.edges[i];
                let (a, b) = pair(brep, e)?;
                wedge_deg(a, b, e.mid)
            })
            .fold(f64::MAX, f64::min);
        out.push(Knife {
            faces,
            at: middle(&mids),
            flat: 0.0,
            wedge,
            edges,
            round: false,
        });
    }
    // A wedge that ends in a flat narrower than the limit. A flat that is itself a side of a sharp
    // wedge is already reported.
    let wedges: Vec<usize> = out.iter().flat_map(|k| k.faces.clone()).collect();
    let flats: Vec<Knife> = brep
        .faces
        .iter()
        .filter(|f| !wedges.contains(&f.id))
        .filter_map(|f| narrow_flat(brep, f, flat_min, wedge_max))
        .collect();
    out.extend(joined(brep, flats));
    // A wedge that ends in a small round, on the faces that no knife edge has yet.
    let used: Vec<usize> = out.iter().flat_map(|k| k.faces.clone()).collect();
    out.extend(tips(brep, flat_min, wedge_max, &used));
    out
}

/// The flats that meet at an edge as one knife edge: a round lip in halves is one lip. The first
/// face of a flat's `faces` is the flat itself.
fn joined(brep: &Brep, flats: Vec<Knife>) -> Vec<Knife> {
    let touch = |i: usize, j: usize| {
        let (f, g) = (flats[i].faces[0], flats[j].faces[0]);
        brep.edges
            .iter()
            .any(|e| e.faces.contains(&f) && e.faces.contains(&g))
    };
    let all = |group: &[usize], of: fn(&Knife) -> &Vec<usize>| {
        let mut ids: Vec<usize> = group.iter().flat_map(|&i| of(&flats[i]).clone()).collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    };
    let least = |group: &[usize], of: fn(&Knife) -> f64| {
        group
            .iter()
            .map(|&i| of(&flats[i]))
            .fold(f64::MAX, f64::min)
    };
    cluster(flats.len(), touch)
        .iter()
        .map(|g| Knife {
            faces: all(g, |k| &k.faces),
            at: flats[g[0]].at,
            flat: least(g, |k| k.flat),
            wedge: least(g, |k| k.wedge),
            edges: all(g, |k| &k.edges),
            round: false,
        })
        .collect()
}

/// The flat `f` as a knife edge, when it is a thin strip under `flat_min` wide between faces that
/// form a wedge under `wedge_max` across it. Each side of the strip may be one face or many (a
/// round lip in halves, or in the facets of a mesh file).
fn narrow_flat(brep: &Brep, f: &Face, flat_min: f64, wedge_max: f64) -> Option<Knife> {
    let width = strip_under(f, flat_min * (1.0 - FLAT_SLACK))?;
    // The outside edges of the strip, each with the face on its other side.
    let sides: Vec<(usize, &Edge, &Face)> = brep
        .edges
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let (a, b) = pair(brep, e)?;
            let other = match (a.id == f.id, b.id == f.id) {
                (true, false) => b,
                (false, true) => a,
                _ => return None,
            };
            outside_edge(e, f, other).then_some((i, e, other))
        })
        .collect();
    let reach = 2.0 * width + MESH_OFF;
    let mut faces = vec![f.id];
    let mut wedge = f64::MAX;
    let mut at = None;
    for (_, e, a) in &sides {
        for (_, _, b) in &sides {
            // Only the face straight across the strip, not one further along it.
            let Some((q, _)) = near(b, e.mid).filter(|(q, _)| dist(*q, e.mid) < reach) else {
                continue;
            };
            let Some(w) = wedge_deg(a, b, e.mid).filter(|w| *w < wedge_max - 1e-6) else {
                continue;
            };
            wedge = wedge.min(w);
            at.get_or_insert(middle(&[e.mid, q]));
            for id in [a.id, b.id] {
                if !faces.contains(&id) {
                    faces.push(id);
                }
            }
        }
    }
    let edges = sides
        .iter()
        .filter(|(_, _, o)| faces.contains(&o.id))
        .map(|(i, _, _)| *i)
        .collect();
    Some(Knife {
        faces,
        at: at?,
        flat: width,
        wedge,
        edges,
        round: false,
    })
}

/// RUBBER-KNIFE-EDGE for each knife edge of the part.
pub fn check(rules: &Rules, knives: &[Knife]) -> Result<Vec<Hit>, String> {
    let least = rules.limit("RUBBER-KNIFE-EDGE", "flat_min_mm")?;
    Ok(knives
        .iter()
        .map(|k| {
            let what = if k.round {
                tr!(
                    "rubber.knife.round.what",
                    faces = face_list(&k.faces),
                    width = f2(k.flat),
                    deg = f0(k.wedge)
                )
            } else if k.flat > 0.0 {
                tr!(
                    "rubber.knife.flat.what",
                    faces = face_list(&k.faces),
                    width = f2(k.flat),
                    deg = f0(k.wedge)
                )
            } else {
                tr!(
                    "rubber.knife.sharp.what",
                    faces = face_list(&k.faces),
                    deg = f0(k.wedge)
                )
            };
            hit(
                rules,
                HitSpec {
                    rule: "RUBBER-KNIFE-EDGE",
                    severity: None,
                    what,
                    detail: faces_near(&k.faces, k.at),
                    measure: Some((
                        if k.round {
                            tr!("rubber.knife.round.measure", width = f2(k.flat))
                        } else {
                            tr!("rubber.knife.flat.measure", width = f2(k.flat))
                        },
                        tr!("rubber.knife.limit", min = least),
                    )),
                    extra: String::new(),
                    first_fix: None,
                    faces: k.faces.clone(),
                    at: k.at,
                },
            )
        })
        .collect())
}

#[cfg(test)]
#[path = "rubber_knife_tests.rs"]
mod tests;
