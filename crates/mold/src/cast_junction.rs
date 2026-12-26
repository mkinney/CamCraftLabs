//! Hot spots where the walls of a casting meet (CAST-JUNCTION, CamCraftLabs#646), by the method
//! of inscribed circles: behind each straight inside corner the part is cut square to the corner
//! (`section`), and the largest circle that fits in the junction is compared with the walls that
//! leave it. Two walls at an angle are an L, three a T, four or more an X. The same comparison is
//! made where a riser or an ingate of `mold make` stands on a wall.
//! Provenance: our own geometry; the method was read against the rule text in the US Navy
//! Foundry Manual (1958), PDF p. 19 "Wall Junctions", and Campbell's Castings Practice (2004),
//! pp. 132-133 (CamCraftLabs#646), the limit is our own choice.

use crate::cast::Feeder;
use crate::cast_part::also_from;
use crate::catalog::{f2, sentences, t, tr};
use crate::corner_out::bisector;
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::round_radius::straight;
use crate::rules::Rules;
use crate::section::{Arm, P, Section, square_to};
use crate::topo::{cluster, is_concave_edge, is_sharp_edge, near, pair};
use findings::{Confidence, Suggestion};
use machinability::brep::Brep;
use machinability::cyl::{self, CylGroup};
use machinability::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use std::collections::BTreeSet;

const RULE: &str = "CAST-JUNCTION";
/// Where along an inside corner the part is cut, as shares of its length.
const CUTS: [f64; 3] = [0.2, 0.5, 0.8];
/// How far round a corner the cut looks, in nominal walls.
const REACH: f64 = 12.0;
/// Two walls closer to a straight line than this (the cosine of the angle between them) are one
/// wall with a step in it, not a corner.
const STRAIGHT: f64 = -0.87;
/// Cuts in the gap between two inside corners on one line, to see if the junction runs on there.
const GAP_CUTS: usize = 7;
/// Directions of a half turn in which a wall is looked for under a round riser (15 degrees apart).
const TURNS: usize = 12;

/// A place on a straight inside corner: a point of it, the way into the material, its direction
/// and the two ends of the corner.
struct Corner {
    at: V,
    into: V,
    axis: V,
    ends: [V; 2],
    faces: Vec<usize>,
}

/// A junction in one cut: the circle's centre and diameter and the walls that leave it.
struct Spot {
    at: V,
    axis: V,
    ends: [V; 2],
    circle: f64,
    walls: Vec<f64>,
    faces: Vec<usize>,
}

impl Spot {
    fn widest(&self) -> f64 {
        self.walls.iter().copied().fold(0.0, f64::max)
    }

    fn ratio(&self) -> f64 {
        self.circle / self.widest()
    }

    /// Where the corner of this cut starts and ends along `axis`, measured from `from`.
    fn span(&self, from: V, axis: V) -> (f64, f64) {
        let [a, b] = self.ends.map(|p| dot(sub(p, from), axis));
        (a.min(b), a.max(b))
    }

    fn kind(&self) -> &'static str {
        match self.walls.len() {
            2 => t("cast_junction.kind.l"),
            3 => t("cast_junction.kind.t"),
            _ => t("cast_junction.kind.x"),
        }
    }
}

/// The straight inside corners of the part: sharp inside edges, and the inside roundings (a
/// concave cylinder that is no hole, a straight freeform one). A corner round a boss is not
/// straight and is left out; its thick section is CAST-RISER's.
fn corners(brep: &Brep) -> Vec<Corner> {
    let mut out = Vec::new();
    let mut add_cuts = |a: V, b: V, into: V, faces: Vec<usize>| {
        let axis = unit(sub(b, a));
        if len(into) < 0.5 || len(axis) < 0.5 {
            return;
        }
        out.extend(CUTS.iter().map(|k| Corner {
            at: add(a, scale(sub(b, a), *k)),
            into,
            axis,
            ends: [a, b],
            faces: faces.clone(),
        }));
    };
    for e in brep.edges.iter().filter(|e| e.line) {
        let Some((a, b)) = pair(brep, e) else {
            continue;
        };
        if !is_sharp_edge(e, a, b) || !is_concave_edge(e, a, b) {
            continue;
        }
        if let (Some((_, na)), Some((_, nb))) = (near(a, e.mid), near(b, e.mid)) {
            add_cuts(e.a, e.b, unit(scale(add(na, nb), -1.0)), e.faces.clone());
        }
    }
    for g in cyl::groups(brep).into_iter().filter(|g| !g.is_hole()) {
        let axis = unit(g.axis);
        // Face by face: a group can hold roundings with a gap between them along the axis.
        for f in g.faces.iter().filter_map(|f| brep.faces.get(*f)) {
            let one = CylGroup {
                faces: vec![f.id],
                ..g.clone()
            };
            let Some(into) = bisector(brep, &one) else {
                continue;
            };
            let (lo, hi) = f
                .vertices
                .iter()
                .map(|v| dot(sub(*v, g.centre), axis))
                .fold((f64::MAX, f64::MIN), |(l, h), t| (l.min(t), h.max(t)));
            let mid = add(g.centre, scale(into, g.radius));
            add_cuts(
                add(mid, scale(axis, lo)),
                add(mid, scale(axis, hi)),
                into,
                vec![f.id],
            );
        }
    }
    // An inside round that is a freeform face (CamCraftLabs#1081).
    for r in straight(brep).into_iter().filter(|r| r.round.inside) {
        add_cuts(r.ends[0], r.ends[1], r.out, vec![r.face]);
    }
    out
}

/// True when the metal runs on along the corner, through the whole circle, for at least the
/// circle's diameter. At the short end of a rib it does not: the cut there runs along the rib, and
/// the circle measures the rib's length and height, not its thickness.
fn runs_on(mesh: &Mesh, s: &Section, (p, r): (P, f64), axis: V) -> bool {
    let long = |q: P| {
        let o = s.space(q);
        let to = |d: V| mesh.hit(o, d).map_or(f64::INFINITY, |(t, _)| t);
        to(axis) + to(scale(axis, -1.0)) >= 2.0 * r
    };
    long(p)
        && (0..8).all(|k| {
            let t = f64::from(k) * std::f64::consts::FRAC_PI_4;
            long([p[0] + 0.7 * r * t.cos(), p[1] + 0.7 * r * t.sin()])
        })
}

/// The junction behind an inside corner, if two or more walls meet there at an angle.
fn spot(mesh: &Mesh, c: Corner, nominal: f64) -> Option<Spot> {
    let s = Section::cut(mesh, c.at, c.axis, REACH * nominal);
    let (p, r) = s.circle(s.flat(c.at), s.flat_dir(c.into)?, nominal)?;
    let arms: Vec<Arm> = s.arms(p, r);
    let straight = match arms[..] {
        [] | [_] => true,
        [a, b] => a.dir[0] * b.dir[0] + a.dir[1] * b.dir[1] < STRAIGHT,
        _ => false,
    };
    if straight || arms.iter().any(|a| !a.wall.is_finite()) || !runs_on(mesh, &s, (p, r), c.axis) {
        return None;
    }
    Some(Spot {
        at: s.space(p),
        axis: c.axis,
        ends: c.ends,
        circle: 2.0 * r,
        walls: arms.iter().map(|a| a.wall).collect(),
        faces: c.faces,
    })
}

/// True when two cuts are of one junction: their centres stand on one line along it, and their
/// corners run side by side, or the junction runs on through the gap between them, as it does
/// where another wall crosses. In a notch, or between two separate parts of the casting, the
/// circle does not fit and they are two junctions.
fn same(mesh: &Mesh, a: &Spot, b: &Spot) -> bool {
    if dot(a.axis, b.axis).abs() <= 0.99
        || square_to(sub(a.at, b.at), a.axis) >= a.circle.max(b.circle) / 2.0
    {
        return false;
    }
    // `to` is the far side of the gap, along `axis` from a's centre towards b.
    let ahead = dot(sub(b.at, a.at), a.axis) >= 0.0;
    let axis = if ahead { a.axis } else { scale(a.axis, -1.0) };
    let (from, to) = (a.span(a.at, axis).1, b.span(a.at, axis).0);
    if to - from < 1e-3 {
        return true;
    }
    // The line of centres stays in the metal up to there, and the circle fits all the way.
    let r = 0.98 * a.circle.min(b.circle) / 2.0;
    mesh.hit(a.at, axis).is_some_and(|(s, _)| s >= to)
        && (1..=GAP_CUTS).all(|k| {
            let t = from + (to - from) * k as f64 / (GAP_CUTS + 1) as f64;
            let cut = Section::cut(mesh, add(a.at, scale(axis, t)), axis, 2.0 * a.circle);
            cut.dist([0.0; 2]) >= r
        })
}

/// The hot spots at the wall junctions of a part. A junction within the feeding distance of a
/// feeder that CAST-RISER asks for, measured across the pull, is fed and gives no finding.
pub fn check(
    rules: &Rules,
    brep: &Brep,
    mesh: &Mesh,
    nominal: f64,
    feeders: &[Feeder],
    pull: V,
) -> Result<Vec<Hit>, String> {
    let ratio = rules.limit(RULE, "wall_ratio")?;
    let reach = rules.limit(RULE, "feed_distance_ratio")?;
    let fed = |at: V| {
        feeders
            .iter()
            .filter(|f| !f.faces.is_empty())
            .any(|f| square_to(sub(at, f.at), pull) <= reach * f.section)
    };
    let over: Vec<Spot> = corners(brep)
        .into_iter()
        .filter_map(|c| spot(mesh, c, nominal))
        .filter(|s| s.ratio() > ratio + 1e-6 && !fed(s.at))
        .collect();
    let mut out = Vec::new();
    for group in cluster(over.len(), |i, j| same(mesh, &over[i], &over[j])) {
        let Some(worst) = group
            .iter()
            .map(|&k| &over[k])
            .max_by(|a, b| a.ratio().total_cmp(&b.ratio()))
        else {
            continue;
        };
        let faces: BTreeSet<usize> = group.iter().flat_map(|&k| over[k].faces.clone()).collect();
        let faces: Vec<usize> = faces.into_iter().collect();
        let place = tr!(
            "cast_junction.place",
            faces = face_list(&faces),
            at = p3(worst.at)
        );
        out.push(finding(rules, worst, ratio, place, faces));
    }
    Ok(out)
}

fn finding(rules: &Rules, s: &Spot, ratio: f64, detail: String, faces: Vec<usize>) -> Hit {
    let (d, wall) = (s.circle, s.widest());
    let walls: Vec<String> = s.walls.iter().map(|w| format!("{w:.2}")).collect();
    let why = tr!("cast_junction.why", walls = walls.join(", "), ratio = ratio);
    // A lug or a rib on a wall (CamCraftLabs#1406): one founder's practice, and the text says so.
    let lug = if s.walls.len() == 3 {
        t("cast_junction.lug")
    } else {
        ""
    };
    let stagger = (s.walls.len() > 3).then(|| Suggestion {
        fix: t("cast_junction.fix").into(),
        trade_off: t("cast_junction.cost").into(),
        confidence: Confidence::Sure,
    });
    let mut h = hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: None,
            what: tr!(
                "cast_junction.what",
                kind = s.kind(),
                d = f2(d),
                ratio = f2(d / wall),
                wall = f2(wall)
            ),
            detail,
            measure: Some((
                tr!(
                    "cast_junction.measure",
                    d = f2(d),
                    ratio = f2(d / wall),
                    wall = f2(wall)
                ),
                tr!("cast_junction.limit", max = f2(ratio * wall), ratio = ratio),
            )),
            extra: sentences(&[why, lug.to_string()]),
            first_fix: stagger,
            faces,
            at: s.at,
        },
    );
    if !lug.is_empty() {
        also_from(rules, &mut h, "w-olfoundryman");
    }
    h
}

/// A riser or an ingate where it meets the part, in the part's frame.
pub struct Contact {
    pub name: &'static str,
    pub at: V,
    /// The unit direction from it into the part.
    pub into: V,
    /// The unit direction across its smaller width; None for a round one.
    pub across: Option<V>,
    /// The smaller width, or the diameter, in mm.
    pub width: f64,
}

/// True when the wall under a contact runs past it on both sides: across the smaller width, or for
/// a round one in some direction square to `into` and in the two next to it. A wall is open that
/// wide however it lies; the corners of a small pad are not.
fn runs_past(c: &Contact, past: impl Fn(V) -> bool) -> bool {
    let both = |d: V| past(d) && past(scale(d, -1.0));
    if let Some(across) = c.across {
        return both(across);
    }
    let k = (0..3)
        .min_by(|i, j| c.into[*i].abs().total_cmp(&c.into[*j].abs()))
        .unwrap_or(0);
    let mut e = [0.0; 3];
    e[k] = 1.0;
    let u = unit(cross(c.into, e));
    let v = cross(c.into, u);
    let open: Vec<bool> = (0..TURNS)
        .map(|i| std::f64::consts::PI * i as f64 / TURNS as f64)
        .map(|t| both(add(scale(u, t.cos()), scale(v, t.sin()))))
        .collect();
    (0..TURNS).any(|i| (0..3).all(|j| open[(i + j) % TURNS]))
}

/// The junctions that the feed system makes: a riser or an ingate planted on a wall that runs
/// past it on both sides is a T. One that stands on the end of a section, as its extension, is
/// not. The circle in a sharp T of a wall t and a width w is t + w^2 / (4 t), at most w once w is
/// over 2 t (our own geometry: the circle touches the far side and both corners).
pub fn contacts(rules: &Rules, mesh: &Mesh, all: &[Contact]) -> Result<Vec<Hit>, String> {
    let ratio = rules.limit(RULE, "wall_ratio")?;
    let mut out = Vec::new();
    for c in all {
        let Some((distance, _)) = mesh.hit(add(c.at, scale(c.into, 1e-3)), c.into) else {
            continue;
        };
        let wall = distance + 1e-3;
        let mid = add(c.at, scale(c.into, wall / 2.0));
        let past = |d: V| {
            mesh.hit(mid, d)
                .is_some_and(|(s, _)| s > (c.width + wall) / 2.0)
        };
        let circle = if c.width > 2.0 * wall {
            c.width
        } else {
            wall + c.width * c.width / (4.0 * wall)
        };
        if circle <= ratio * wall + 1e-6 || !runs_past(c, past) {
            continue;
        }
        out.push(hit(
            rules,
            HitSpec {
                rule: RULE,
                severity: None,
                what: tr!(
                    "cast_junction.contact.what",
                    name = c.name,
                    width = f2(c.width),
                    wall = f2(wall),
                    circle = f2(circle)
                ),
                detail: tr!("cast_junction.contact.place", name = c.name, at = p3(c.at)),
                measure: Some((
                    tr!(
                        "cast_junction.measure",
                        d = f2(circle),
                        ratio = f2(circle / wall),
                        wall = f2(wall)
                    ),
                    tr!("cast_junction.limit", max = f2(ratio * wall), ratio = ratio),
                )),
                extra: t("cast_junction.contact.why").into(),
                first_fix: Some(Suggestion {
                    fix: tr!("cast_junction.contact.fix", name = c.name),
                    trade_off: t("cast_junction.contact.cost").into(),
                    confidence: Confidence::Sure,
                }),
                faces: Vec::new(),
                at: c.at,
            },
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
