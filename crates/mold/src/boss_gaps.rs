//! Boss gaps (MOLD-BOSS-GAP): a boss that stands close to a side wall without touching it, or
//! close to another boss, leaves a thin blade of mold steel that is hard to cool and a mass of
//! plastic that sinks (CamCraftLabs#625). The gap is measured clear, from the outside of the boss
//! to the inside face of the wall, or to the outside of the other boss (our own reading: the
//! sources do not say whether the distance runs to the boss side or to its centre). A wall that
//! the boss runs into (a gap of 0) is reported by MOLD-BOSS already, and a wall that a rib ties
//! to the boss passes; every other wall near the same boss is still measured.
//! A round stroke of molded lettering (a dot, an O) is no boss here: MOLD-TEXT judges it.
//! Provenance: our own geometry; the limits and the sources are in data/mold/rules.json.

use crate::bosses::Boss;
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::text_find::Lettering;
use findings::{Confidence, Suggestion};
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, len, scale, sub, unit};

/// A face is along the boss axis when its normal is this close to square to it.
const ALONG: f64 = 0.05;
/// A gap at or below this (mm) is a boss that touches: not measured here.
const TOUCH: f64 = 1e-3;
/// A wall counts only when it rises over at least this share of the boss height (our own
/// definition: a low lip is not a side wall).
const OVERLAP: f64 = 0.5;
/// A rib side that comes this close to the wall, as a share of the gap, has reached it.
const REACH: f64 = 0.5;
/// The two sides of a rib turn away from each other: the dot of their normals is below this
/// (room for draft on both sides).
const OPPOSITE: f64 = -0.95;

/// The bosses that are not strokes of molded lettering. `bosses::find` has no least height, so a
/// raised dot or an O with straight sides is a boss to it; the steel between such low strokes is
/// not the deep, thin blade of this rule. All lettering counts, with a MOLD-TEXT note or without.
pub fn outside_lettering(bosses: &[Boss], lettering: &[Lettering]) -> Vec<Boss> {
    let strokes: Vec<usize> = lettering.iter().flat_map(Lettering::faces).collect();
    bosses
        .iter()
        .filter(|b| !b.faces.iter().all(|f| strokes.contains(f)))
        .cloned()
        .collect()
}

/// The extent of vertices along a direction.
fn extent<'a>(vs: impl Iterator<Item = &'a V>, d: V) -> (f64, f64) {
    vs.fold((f64::MAX, f64::MIN), |(lo, hi), v| {
        (lo.min(dot(*v, d)), hi.max(dot(*v, d)))
    })
}

/// How far the ranges `a` and `b` overlap.
fn overlap(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.1.min(b.1) - a.0.max(b.0)).max(0.0)
}

/// The height range of a boss along the unit direction `d`, parallel to its axis. Two bosses
/// are compared along one direction: their axes may point opposite ways.
fn range(b: &Boss, d: V) -> (f64, f64) {
    let c = dot(b.at, d);
    (c - b.height / 2.0, c + b.height / 2.0)
}

/// The clear gap from the boss to the inside face of `f`, when `f` is a side wall that the
/// boss stands in front of: its normal turns to the boss and is square to the boss axis, it
/// rises over the boss, and the boss axis projects onto it.
fn wall_gap(b: &Boss, f: &Face) -> Option<f64> {
    let o = f.origin?;
    if f.kind != "plane" || dot(f.normal, b.axis).abs() > ALONG {
        return None;
    }
    let n = unit(f.normal);
    let dist = dot(sub(b.at, o), n);
    if dist <= 0.0 || f.vertices.is_empty() {
        return None;
    }
    let (r0, r1) = range(b, b.axis);
    let rises = overlap(extent(f.vertices.iter(), b.axis), (r0, r1));
    if rises < OVERLAP * b.height {
        return None;
    }
    let side = unit(cross(b.axis, n));
    let (lo, hi) = extent(f.vertices.iter(), side);
    let at = dot(b.at, side);
    if at < lo - 1e-6 || at > hi + 1e-6 {
        return None;
    }
    Some(dist - b.radius)
}

/// True when a rib ties the boss to the wall `f`, `gap` mm away. A rib is two faces that the boss
/// meets (`Boss::joined`) that turn away from each other with the metal between them; it ties the
/// boss to the wall when one of them runs over at least half of the gap (our own measure: a fillet
/// where the rib meets the wall ends the flat side early). One joined face alone is a wall that
/// the boss runs into, which ties it to no other wall.
fn tied(brep: &Brep, b: &Boss, f: &Face, gap: f64) -> bool {
    let Some(o) = f.origin else { return false };
    let n = unit(f.normal);
    let joined = || brep.faces.iter().filter(|s| b.joined.contains(&s.id));
    let reaches = |s: &Face| {
        let near = |v: &V| dot(sub(*v, o), n) <= REACH * gap;
        s.vertices.iter().any(near)
    };
    let rib = |s: &Face, t: &Face| {
        let (Some(p), Some(q)) = (s.origin, t.origin) else {
            return false;
        };
        let m = unit(s.normal);
        dot(m, unit(t.normal)) < OPPOSITE && dot(sub(q, p), m) < 0.0
    };
    joined().any(|s| reaches(s) && joined().any(|t| rib(s, t)))
}

fn kind(b: &Boss) -> String {
    format!("D{:.2} boss", 2.0 * b.radius)
}

fn fix_rib(rib: f64, nominal: f64, limit: f64, what: &str) -> Suggestion {
    Suggestion {
        fix: format!(
            "Join the boss to the {what} with a rib about {:.2} mm thick ({rib} x the wall), or move it out to a gap of {limit:.2} mm or more.",
            rib * nominal
        ),
        trade_off: "A rib adds a thin strip of steel and a little plastic.".into(),
        confidence: Confidence::Sure,
    }
}

pub fn check(
    rules: &Rules,
    brep: &Brep,
    bosses: &[Boss],
    nominal: f64,
) -> Result<Vec<Hit>, String> {
    let wall_limit = rules.limit("MOLD-BOSS-GAP", "wall_gap")?;
    let ratio = rules.limit("MOLD-BOSS-GAP", "boss_gap_ratio")?;
    let rib = rules.limit("MOLD-RIB", "thickness_ratio")?;
    let boss_limit = ratio * nominal;
    let mut out = Vec::new();
    for b in bosses {
        // Each wall is judged before the nearest is taken, so that a wall that a rib ties to the
        // boss, or a pocket face inside the boss (a gap below 0), hides no other wall.
        let nearest = brep
            .faces
            .iter()
            .filter_map(|f| wall_gap(b, f).map(|g| (g, f)))
            .filter(|(g, f)| *g > TOUCH && *g < wall_limit - 1e-6 && !tied(brep, b, f, *g))
            .min_by(|x, y| x.0.total_cmp(&y.0));
        let Some((gap, f)) = nearest else { continue };
        let mut faces = b.faces.clone();
        faces.push(f.id);
        out.push(hit(
            rules,
            HitSpec {
                rule: "MOLD-BOSS-GAP",
                severity: None,
                what: format!(
                    "{} stands {gap:.2} mm from the wall F{}, without touching it",
                    kind(b),
                    f.id
                ),
                detail: format!("faces {} near {}", face_list(&faces), p3(b.at)),
                measure: Some((
                    format!("boss to wall gap {gap:.2} mm"),
                    format!("at least {wall_limit:.2} mm, or joined to the wall by a rib"),
                )),
                extra: format!(
                    "The gap is clear, from the outside of the boss to the inside face of the wall (our own reading; the sources do not say if it runs to the side or the centre of the boss). The steel between boss and wall is hard to cool. The nominal wall of the part is {nominal:.2} mm."
                ),
                first_fix: Some(fix_rib(rib, nominal, wall_limit, "wall")),
                faces,
                at: b.at,
            },
        ));
    }
    for (i, a) in bosses.iter().enumerate() {
        for c in &bosses[i + 1..] {
            if len(cross(a.axis, c.axis)) > 1e-4 {
                continue;
            }
            if overlap(range(a, a.axis), range(c, a.axis)) < OVERLAP * a.height.min(c.height) {
                continue;
            }
            let d = sub(c.at, a.at);
            let off = len(sub(d, scale(a.axis, dot(d, a.axis))));
            let gap = off - a.radius - c.radius;
            if gap <= TOUCH || gap >= boss_limit - 1e-6 {
                continue;
            }
            let mut faces = a.faces.clone();
            faces.extend(&c.faces);
            out.push(hit(
                rules,
                HitSpec {
                    rule: "MOLD-BOSS-GAP",
                    severity: None,
                    what: format!(
                        "{} and {} stand {gap:.2} mm apart",
                        kind(a),
                        kind(c)
                    ),
                    detail: format!("faces {} near {}", face_list(&faces), p3(a.at)),
                    measure: Some((
                        format!("boss to boss gap {gap:.2} mm"),
                        format!("at least {boss_limit:.2} mm ({ratio} x the nominal wall {nominal:.2} mm)"),
                    )),
                    extra: format!(
                        "The gap is clear, from outside to outside. The blade of steel between the bosses is hard to cool and the plastic round it sinks. The nominal wall of the part is {nominal:.2} mm."
                    ),
                    first_fix: Some(Suggestion {
                        fix: format!(
                            "Join the two bosses into one cored boss, or move them apart to a gap of {boss_limit:.2} mm or more."
                        ),
                        trade_off: "One larger boss needs a thin core and ribs to stay thin.".into(),
                        confidence: Confidence::Sure,
                    }),
                    faces,
                    at: a.at,
                },
            ));
        }
    }
    Ok(out)
}
