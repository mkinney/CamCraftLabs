//! Bosses (MOLD-BOSS): an outside cylinder that goes round and stands on a plane face square to
//! its axis (an inside edge between them) is a boss; its wall is its radius less the largest
//! hole on the same axis, or its whole radius when it has no hole. The wall is compared with
//! the nominal wall. Provenance: our own geometry; the limit is in data/mold/rules.json.

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::topo::{is_concave, pair};
use machinability::brep::Brep;
use machinability::cyl;
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};

/// A cylinder group that covers at least this angle (radians) goes round (as cyl::is_hole).
const ROUND: f64 = 5.2;

#[derive(Debug, Clone)]
pub struct Boss {
    pub faces: Vec<usize>,
    pub hole_faces: Vec<usize>,
    pub radius: f64,
    pub hole: Option<f64>,
    pub height: f64,
    pub at: V,
}

impl Boss {
    pub fn wall(&self) -> f64 {
        self.radius - self.hole.unwrap_or(0.0)
    }
}

/// The distance between two lines with unit directions (parallel lines).
fn line_gap(o1: V, a: V, o2: V) -> f64 {
    let d = sub(o2, o1);
    len(sub(d, scale(a, dot(d, a))))
}

pub fn find(brep: &Brep) -> Vec<Boss> {
    // (axis, origin, radius) -> faces, angle, extent along the axis
    struct G {
        axis: V,
        origin: V,
        radius: f64,
        faces: Vec<usize>,
        angle: f64,
        t: (f64, f64),
    }
    let mut groups: Vec<G> = Vec::new();
    for f in &brep.faces {
        let (Some(a), Some(o), Some(r), Some(false)) = (f.axis, f.origin, f.radius, f.concave)
        else {
            continue;
        };
        let a = unit(a);
        let (mut t0, mut t1) = (f64::MAX, f64::MIN);
        for v in &f.vertices {
            t0 = t0.min(dot(*v, a));
            t1 = t1.max(dot(*v, a));
        }
        if t1 - t0 < 1e-6 || r <= 0.0 {
            continue;
        }
        let angle = f.area / (r * (t1 - t0));
        let same = |g: &G| {
            len(cross(g.axis, a)) < 1e-4
                && line_gap(g.origin, g.axis, o) < 1e-3
                && (g.radius - r).abs() < 1e-4
        };
        match groups.iter_mut().find(|g| same(g)) {
            Some(g) => {
                g.faces.push(f.id);
                g.angle += angle;
                g.t = (g.t.0.min(t0), g.t.1.max(t1));
            }
            None => groups.push(G {
                axis: a,
                origin: o,
                radius: r,
                faces: vec![f.id],
                angle,
                t: (t0, t1),
            }),
        }
    }
    let holes = cyl::groups(brep);
    let mut out = Vec::new();
    for g in groups.into_iter().filter(|g| g.angle >= ROUND) {
        let stands = brep.edges.iter().any(|e| {
            pair(brep, e).is_some_and(|(x, y)| {
                let (cylf, other) = if g.faces.contains(&x.id) {
                    (x, y)
                } else {
                    (y, x)
                };
                g.faces.contains(&cylf.id)
                    && other.kind == "plane"
                    && dot(other.normal, g.axis).abs() > 0.99
                    && is_concave(cylf, other, e.mid)
            })
        });
        if !stands {
            continue;
        }
        let inner: Vec<&cyl::CylGroup> = holes
            .iter()
            .filter(|h| {
                h.is_hole()
                    && h.radius < g.radius
                    && len(cross(h.axis, g.axis)) < 1e-4
                    && line_gap(g.origin, g.axis, h.centre) < 1e-3
            })
            .collect();
        let hole = inner
            .iter()
            .map(|h| h.radius)
            .fold(None, |m: Option<f64>, r| Some(m.map_or(r, |m| m.max(r))));
        let mid = (g.t.0 + g.t.1) / 2.0;
        let at = add(
            sub(g.origin, scale(g.axis, dot(g.origin, g.axis))),
            scale(g.axis, mid),
        );
        out.push(Boss {
            faces: g.faces,
            hole_faces: inner.iter().flat_map(|h| h.faces.clone()).collect(),
            radius: g.radius,
            hole,
            height: g.t.1 - g.t.0,
            at,
        });
    }
    out
}

pub fn check(rules: &Rules, bosses: &[Boss], nominal: f64) -> Result<Vec<Hit>, String> {
    let ratio = rules.limit("MOLD-BOSS", "wall_ratio")?;
    let mut out = Vec::new();
    for b in bosses {
        let wall = b.wall();
        if wall <= ratio * nominal + 1e-6 {
            continue;
        }
        let mut faces = b.faces.clone();
        faces.extend(&b.hole_faces);
        let kind = match b.hole {
            Some(h) => format!("D{:.2} boss with a D{:.2} hole", 2.0 * b.radius, 2.0 * h),
            None => format!("solid D{:.2} boss", 2.0 * b.radius),
        };
        out.push(hit(
            rules,
            HitSpec {
                rule: "MOLD-BOSS",
                severity: None,
                what: format!("{kind}, {:.1} mm high, has a {wall:.2} mm wall", b.height),
                detail: format!("faces {} near {}", face_list(&faces), p3(b.at)),
                measure: Some((
                    format!("boss wall {wall:.2} mm"),
                    format!(
                        "at most {:.2} mm ({ratio} x the nominal wall {nominal:.2} mm)",
                        ratio * nominal
                    ),
                )),
                extra: String::new(),
                first_fix: None,
                faces,
                at: b.at,
            },
        ));
    }
    Ok(out)
}
