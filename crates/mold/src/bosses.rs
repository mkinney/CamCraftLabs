//! Bosses (MOLD-BOSS): an outside cylinder that goes round and stands on a plane face square to
//! its axis (an inside edge between them) is a boss; its wall is its radius less the largest
//! hole on the same axis, or its whole radius when it has no hole. The wall is compared with
//! the nominal wall. A cylinder that goes at least half round and meets a wall or rib face
//! along its axis at a sharp inside edge is a boss joined to that face (CamCraftLabs#568); when
//! the joint is a thick section, the finding asks for a thin connecting rib instead.
//! Provenance: our own geometry; the limits are in data/mold/rules.json.

use crate::boss_height;
use crate::catalog::{f1, f2, faces_near, sure, tr};
use crate::hit::{Hit, HitSpec, face_list, hit};
use crate::rules::Rules;
use crate::sample::Field;
use crate::topo::{is_concave_edge, is_sharp_edge, pair};
use crate::walls::thick_limit;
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
    /// From the plane it stands on to its top, over a rounded or chamfered edge.
    pub height: f64,
    /// The middle of that height, on the axis.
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

/// (axis, origin, radius) -> faces, angle, extent along the axis.
pub(crate) struct G {
    pub(crate) axis: V,
    pub(crate) origin: V,
    pub(crate) radius: f64,
    pub(crate) faces: Vec<usize>,
    angle: f64,
    pub(crate) t: (f64, f64),
}

pub fn find(brep: &Brep) -> Vec<Boss> {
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
                    && is_sharp_edge(e, cylf, other)
                    && is_concave_edge(e, cylf, other))
                .then_some(other.id)
            })
            .collect();
        joined.sort_unstable();
        joined.dedup();
        if g.angle < ROUND && joined.is_empty() {
            continue;
        }
        let stands: Vec<usize> = brep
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
                    && dot(other.normal, g.axis).abs() > 0.99
                    && is_concave_edge(e, cylf, other))
                .then_some(other.id)
            })
            .collect();
        if stands.is_empty() {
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
        // Over the edge at the top, from the plane it stands on (CamCraftLabs#1112).
        let (low, high) = boss_height::span(brep, &g, &stands, &joined);
        let at = add(
            sub(g.origin, scale(g.axis, dot(g.origin, g.axis))),
            scale(g.axis, (low + high) / 2.0),
        );
        out.push(Boss {
            faces: g.faces,
            hole_faces: inner.iter().flat_map(|h| h.faces.clone()).collect(),
            radius: g.radius,
            hole,
            height: high - low,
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
                && is_concave_edge(e, a, c))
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
        out.push(hit(
            rules,
            HitSpec {
                rule: "MOLD-BOSS",
                severity: None,
                what: tr!(
                    "boss.wall.what",
                    boss = name(b),
                    height = f1(b.height),
                    t = f2(wall)
                ),
                detail: faces_near(&faces, b.at),
                measure: Some((
                    tr!("boss.wall.measure", t = f2(wall)),
                    tr!(
                        "boss.wall.limit",
                        max = f2(ratio * nominal),
                        ratio = ratio,
                        nominal = f2(nominal)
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

/// What the findings call the boss.
fn name(b: &Boss) -> String {
    match b.hole {
        Some(h) => tr!("boss.cored", d = f2(2.0 * b.radius), hole = f2(2.0 * h)),
        None => tr!("boss.solid", d = f2(2.0 * b.radius)),
    }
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
        out.push(hit(
            rules,
            HitSpec {
                rule: "MOLD-BOSS",
                severity: None,
                what: tr!(
                    "boss.joint.what",
                    boss = name(b),
                    faces = face_list(&b.joined),
                    section = f2(most)
                ),
                detail: faces_near(&faces, b.at),
                measure: Some((
                    tr!("boss.joint.measure", section = f2(most)),
                    tr!(
                        "boss.joint.limit",
                        max = f2(nominal / ratio),
                        nominal = f2(nominal),
                        ratio = ratio
                    ),
                )),
                extra: tr!("boss.joint.why", reach = f2(reach), nominal = f2(nominal)),
                first_fix: Some(sure(
                    tr!("boss.joint.fix", t = f2(rib * nominal), ratio = rib),
                    tr!("boss.joint.cost"),
                )),
                faces,
                at: b.at,
            },
        ));
    }
    Ok(out)
}
