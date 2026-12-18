//! RUBBER-KNIFE-EDGE (CamCraftLabs#619): a rubber edge that runs out to a point, or to a flat
//! narrower than the limit, tears at demolding or deflashing. An edge is a knife edge when the two
//! faces that meet at it form a wedge narrower than the wedge limit (no flat at all), or when a
//! flat narrower than the limit joins two faces that form such a wedge (a lip cut short by a
//! sliver of a flat). The flat of a long thin face is read from its area and the length of its
//! edges, as for a rectangle.
//! Provenance: our own geometry on the B-rep of machinability's reader; the limits and their
//! source (Minnesota Rubber and Plastics, 2011, p. 2-5) are in data/mold/rules.json.

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::sample::dist;
use crate::topo::{cluster, is_concave, is_sharp, middle, near, pair};
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, dot, len, sub, unit};

/// One knife edge: the faces of the wedge, a point on it and the width of its flat in mm (0: it
/// runs out to a line). `edges` are the indexes of `brep.edges` that make it.
pub struct Knife {
    pub faces: Vec<usize>,
    pub at: V,
    pub flat: f64,
    pub wedge: f64,
    pub edges: Vec<usize>,
}

/// The outward normal of `f` at `p`.
fn normal(f: &Face, p: V) -> Option<V> {
    if f.kind == "plane" && len(f.normal) > 1e-9 {
        return Some(unit(f.normal));
    }
    near(f, p).map(|(_, n)| n)
}

/// The angle in degrees of the wedge that faces `a` and `b` form at `p`: 180 less the angle
/// between their outward normals (a square corner is 90).
fn wedge_deg(a: &Face, b: &Face, p: V) -> Option<f64> {
    let (na, nb) = (normal(a, p)?, normal(b, p)?);
    Some(180.0 - dot(na, nb).clamp(-1.0, 1.0).acos().to_degrees())
}

/// True when `a` and `b` meet at an angle at `p` and form an outside (convex) edge.
fn outside_edge(a: &Face, b: &Face, p: V) -> bool {
    is_sharp(a, b, p) && !is_concave(a, b, p)
}

fn chord(e: &Edge) -> f64 {
    len(sub(e.b, e.a))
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
                outside_edge(a, b, e.mid)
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
        });
    }
    // A wedge that ends in a flat narrower than the limit.
    for f in &brep.faces {
        if let Some(k) = narrow_flat(brep, f, flat_min, wedge_max) {
            out.push(k);
        }
    }
    out
}

/// The flat `f` as a knife edge, when it is a thin strip under `flat_min` wide between two faces
/// that form a wedge under `wedge_max`.
fn narrow_flat(brep: &Brep, f: &Face, flat_min: f64, wedge_max: f64) -> Option<Knife> {
    let mut own: Vec<(usize, &Edge)> = brep
        .edges
        .iter()
        .enumerate()
        .filter(|(_, e)| e.faces.len() == 2 && e.faces.contains(&f.id))
        .collect();
    if own.len() < 3 || !(f.area.is_finite() && f.area > 0.0) {
        return None;
    }
    let perimeter: f64 = own.iter().map(|(_, e)| chord(e)).sum();
    let disc = perimeter * perimeter - 16.0 * f.area;
    if disc < 0.0 {
        return None;
    }
    let width = (perimeter - disc.sqrt()) / 4.0;
    if !(width.is_finite() && width < flat_min - 1e-6) {
        return None;
    }
    own.sort_by(|a, b| chord(b.1).total_cmp(&chord(a.1)));
    let sides: Vec<(usize, &Edge, &Face)> = own[..2]
        .iter()
        .filter_map(|(i, e)| {
            let other = e.faces.iter().copied().find(|&x| x != f.id)?;
            Some((*i, *e, brep.faces.get(other)?))
        })
        .collect();
    let [(ia, ea, a), (ib, eb, b)] = sides.as_slice() else {
        return None;
    };
    if a.id == b.id || !outside_edge(f, a, ea.mid) || !outside_edge(f, b, eb.mid) {
        return None;
    }
    let at = middle(&[ea.mid, eb.mid]);
    let wedge = wedge_deg(a, b, at)?;
    (wedge < wedge_max - 1e-6).then(|| Knife {
        faces: vec![f.id, a.id, b.id],
        at,
        flat: width,
        wedge,
        edges: vec![*ia, *ib],
    })
}

/// RUBBER-KNIFE-EDGE for each knife edge of the part.
pub fn check(rules: &Rules, knives: &[Knife]) -> Result<Vec<Hit>, String> {
    let least = rules.limit("RUBBER-KNIFE-EDGE", "flat_min_mm")?;
    Ok(knives
        .iter()
        .map(|k| {
            let what = if k.flat > 0.0 {
                format!(
                    "faces {} end in a flat {:.2} mm wide, on a {:.0} degree wedge",
                    face_list(&k.faces),
                    k.flat,
                    k.wedge
                )
            } else {
                format!(
                    "faces {} meet in a {:.0} degree wedge that runs out to 0 mm",
                    face_list(&k.faces),
                    k.wedge
                )
            };
            hit(
                rules,
                HitSpec {
                    rule: "RUBBER-KNIFE-EDGE",
                    severity: None,
                    what,
                    detail: format!("faces {} near {}", face_list(&k.faces), p3(k.at)),
                    measure: Some((
                        format!("flat {:.2} mm", k.flat),
                        format!("flat at least {least} mm"),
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
