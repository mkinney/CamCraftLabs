//! Bosses (MOLD-BOSS): an outside cylinder that goes round and stands on a plane face square to
//! its axis (an inside edge between them) is a boss; its wall is its radius less the largest
//! hole on the same axis, or its whole radius when it has no hole. The wall is compared with
//! the nominal wall. A cylinder that goes at least half round and meets a wall or rib face
//! along its axis at a sharp inside edge is a boss joined to that face (CamCraftLabs#568); when
//! the joint is a thick section, the finding asks for a thin connecting rib instead.
//! Provenance: our own geometry; the limits are in data/mold/rules.json.

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::sample::Field;
use crate::topo::{is_concave, is_sharp, pair};
use crate::walls::thick_limit;
use findings::{Confidence, Suggestion};
use machinability::brep::Brep;
use machinability::cyl;
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};

/// A cylinder group that covers at least this angle (radians) goes round (as cyl::is_hole).
const ROUND: f64 = 5.2;
/// A boss joined to a wall or rib must still go at least half round (our own choice: less is
/// a bump on the wall, not a boss).
const HALF_ROUND: f64 = std::f64::consts::PI;
/// A face is along the axis when its normal is this close to square to it.
const ALONG: f64 = 0.05;

#[derive(Debug, Clone)]
pub struct Boss {
    pub faces: Vec<usize>,
    pub hole_faces: Vec<usize>,
    pub radius: f64,
    pub hole: Option<f64>,
    pub height: f64,
    pub at: V,
    pub axis: V,
    /// The plane faces along the axis that the boss meets at a sharp inside edge: the wall or
    /// rib it is joined to. Empty for a free-standing boss.
    pub joined: Vec<usize>,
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
    for g in groups.into_iter().filter(|g| g.angle >= HALF_ROUND) {
        let mut joined: Vec<usize> = brep
            .edges
            .iter()
            .filter_map(|e| {
                let (x, y) = pair(brep, e)?;
                let (cylf, other) = if g.faces.contains(&x.id) {
                    (x, y)
                } else {
                    (y, x)
                };
                (g.faces.contains(&cylf.id)
                    && other.kind == "plane"
                    && dot(other.normal, g.axis).abs() < ALONG
                    && is_sharp(cylf, other, e.mid)
                    && is_concave(cylf, other, e.mid))
                .then_some(other.id)
            })
            .collect();
        joined.sort_unstable();
        joined.dedup();
        if g.angle < ROUND && joined.is_empty() {
            continue;
        }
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
            axis: g.axis,
            joined,
        });
    }
    out
}

fn supporting_faces(brep: &Brep, b: &Boss) -> Vec<usize> {
    brep.edges
        .iter()
        .filter_map(|e| {
            let (a, c) = pair(brep, e)?;
            let other = if b.faces.contains(&a.id) {
                c
            } else if b.faces.contains(&c.id) {
                a
            } else {
                return None;
            };
            (other.kind == "plane"
                && dot(other.normal, b.axis).abs() > 0.99
                && is_concave(a, c, e.mid))
            .then_some(other.id)
        })
        .collect()
}

pub fn check(
    rules: &Rules,
    bosses: &[Boss],
    nominal: f64,
    brep: &Brep,
    limits: &crate::rib_limits::Limits,
) -> Result<Vec<Hit>, String> {
    let ratio = rules.limit("MOLD-BOSS", "wall_ratio")?;
    if nominal <= 1.0 + 1e-6 {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for b in bosses {
        let bases = supporting_faces(brep, b);
        let (ratio, source) = limits.ratio(&bases, ratio, rules);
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
                extra: source,
                first_fix: None,
                faces,
                at: b.at,
            },
        ));
    }
    Ok(out)
}

/// The distance of `p` from the axis of `b`.
fn off_axis(b: &Boss, p: V) -> f64 {
    let d = sub(p, b.at);
    len(sub(d, scale(b.axis, dot(d, b.axis))))
}

/// Bosses joined to a wall or rib whose joint is a thick section (CamCraftLabs#568). The joint
/// is measured on the samples of the boss, its hole and the faces it joins, within its radius
/// plus one nominal wall of its axis (our own measure), against the MOLD-THICK section limit.
/// The fix is a connecting rib of the MOLD-RIB thickness; no boss-to-wall distance is given,
/// as the cited books give none.
pub fn joints(
    rules: &Rules,
    field: &Field,
    bosses: &[Boss],
    nominal: f64,
    limits: &crate::rib_limits::Limits,
    brep: &Brep,
) -> Result<Vec<Hit>, String> {
    let limit = thick_limit(rules, field, nominal)?;
    let ratio = rules.limit("MOLD-THICK", "wall_ratio")?;
    let rib = rules.limit("MOLD-RIB", "thickness_ratio")?;
    let mut out = Vec::new();
    for b in bosses.iter().filter(|b| !b.joined.is_empty()) {
        let (rib, _) = limits.ratio(&supporting_faces(brep, b), rib, rules);
        let mut faces = b.faces.clone();
        faces.extend(&b.hole_faces);
        faces.extend(&b.joined);
        let reach = b.radius + nominal;
        let most = field
            .samples
            .iter()
            .enumerate()
            .filter(|(_, s)| faces.contains(&s.face) && off_axis(b, s.p) <= reach)
            .map(|(i, _)| field.section(i))
            .fold(0.0f64, f64::max);
        if most <= limit {
            continue;
        }
        let kind = match b.hole {
            Some(h) => format!("D{:.2} boss with a D{:.2} hole", 2.0 * b.radius, 2.0 * h),
            None => format!("solid D{:.2} boss", 2.0 * b.radius),
        };
        out.push(hit(
            rules,
            HitSpec {
                rule: "MOLD-BOSS",
                severity: None,
                what: format!(
                    "{kind} merges into faces {} as a section {most:.2} mm across",
                    face_list(&b.joined)
                ),
                detail: format!("faces {} near {}", face_list(&faces), p3(b.at)),
                measure: Some((
                    format!("joint section {most:.2} mm"),
                    format!(
                        "at most {:.2} mm (nominal wall {nominal:.2} mm / {ratio})",
                        nominal / ratio
                    ),
                )),
                extra: format!(
                    "The boss is joined to the wall or rib as one thick lump. The joint is our own measure: the thickest section within {reach:.2} mm of the boss axis. The nominal wall of the part is {nominal:.2} mm."
                ),
                first_fix: Some(Suggestion {
                    fix: format!(
                        "Stand the boss free of the wall and join the two with a rib about {:.2} mm thick ({rib} x the wall, the MOLD-RIB thickness limit).",
                        rib * nominal
                    ),
                    trade_off: "A thin rib and a strip of mold steel between boss and wall."
                        .into(),
                    confidence: Confidence::Sure,
                }),
                faces,
                at: b.at,
            },
        ));
    }
    Ok(out)
}
