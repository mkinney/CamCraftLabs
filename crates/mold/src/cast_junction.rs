//! Hot spots where the walls of a casting meet (CAST-JUNCTION, CamCraftLabs#646), by the method
//! of inscribed circles: behind each straight inside corner the part is cut square to the corner
//! (`section`), and the largest circle that fits in the junction is compared with the walls that
//! leave it. Two walls at an angle are an L, three a T, four or more an X. The same comparison is
//! made where a riser or an ingate of `mold make` stands on a wall.
//! Provenance: our own geometry; the method is the one CamCraftLabs#646 gives from the US Navy
//! Foundry Manual and Campbell's Castings Practice (pages not yet read: CAST-JUNCTION in
//! data/mold/rules.json), the limit is our own choice.

use crate::cast::Feeder;
use crate::corner_out::bisector;
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::section::{Arm, Section, square_to};
use crate::topo::{cluster, is_concave, is_sharp, near, pair};
use findings::{Confidence, Suggestion};
use machinability::brep::Brep;
use machinability::cyl::{self, CylGroup};
use machinability::geom::{Mesh, V, add, dot, len, scale, sub, unit};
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
            2 => "an L junction",
            3 => "a T junction",
            _ => "an X junction",
        }
    }
}

/// The straight inside corners of the part: sharp inside edges, and the inside roundings (a
/// concave cylinder that is no hole). A corner round a boss is not straight and is left out; its
/// thick section is CAST-RISER's.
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
        if !is_sharp(a, b, e.mid) || !is_concave(a, b, e.mid) {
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
    out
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
    if straight || arms.iter().any(|a| !a.wall.is_finite()) {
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
        let place = format!(
            "inside corners at faces {} near {}",
            face_list(&faces),
            p3(worst.at)
        );
        out.push(finding(rules, worst, ratio, place, faces));
    }
    Ok(out)
}

fn finding(rules: &Rules, s: &Spot, ratio: f64, detail: String, faces: Vec<usize>) -> Hit {
    let (d, wall) = (s.circle, s.widest());
    let walls: Vec<String> = s.walls.iter().map(|w| format!("{w:.2}")).collect();
    let stagger = (s.walls.len() > 3).then(|| Suggestion {
        fix: "Stagger the crossing walls so that they meet as two T junctions, or core a hole through the crossing.".into(),
        trade_off: "Each T is a smaller hot spot than the X, but still one: thin the wall that joins there too.".into(),
        confidence: Confidence::Sure,
    });
    hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: None,
            what: format!(
                "{} holds a circle of {d:.2} mm, {:.2} x the thickest wall that meets there ({wall:.2} mm)",
                s.kind(),
                d / wall
            ),
            detail,
            measure: Some((
                format!("circle {d:.2} mm ({:.2} x wall {wall:.2} mm)", d / wall),
                format!("at most {:.2} mm ({ratio} x the wall)", ratio * wall),
            )),
            extra: format!(
                "The walls that meet there are {} mm. The {ratio} x is our own choice, after CAST-RISER's modulus ratio.",
                walls.join(", ")
            ),
            first_fix: stagger,
            faces,
            at: s.at,
        },
    )
}

/// A riser or an ingate where it meets the part, in the part's frame.
pub struct Contact {
    pub name: &'static str,
    pub at: V,
    /// The unit direction from it into the part.
    pub into: V,
    /// The unit direction across its smaller width, and that width in mm.
    pub across: V,
    pub width: f64,
}

/// The junctions that the feed system makes: a riser or an ingate planted on a wall that runs
/// past it on both sides is a T. One that stands on the end of a section, as its extension, is
/// not. The circle in a sharp T of a wall t and a width w is t + w^2 / (4 t), at most w once w is
/// over 2 t (our own geometry: the circle touches the far side and both corners).
pub fn contacts(rules: &Rules, mesh: &Mesh, all: &[Contact]) -> Result<Vec<Hit>, String> {
    let ratio = rules.limit(RULE, "wall_ratio")?;
    let mut out = Vec::new();
    for c in all {
        let Some((t, _)) = mesh.hit(add(c.at, scale(c.into, 1e-3)), c.into) else {
            continue;
        };
        let wall = t + 1e-3;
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
        if circle <= ratio * wall + 1e-6 || !past(c.across) || !past(scale(c.across, -1.0)) {
            continue;
        }
        out.push(hit(
            rules,
            HitSpec {
                rule: RULE,
                severity: None,
                what: format!(
                    "the {} ({:.2} mm) stands on a wall of {wall:.2} mm that runs past it on both sides, a T junction that holds a circle of {circle:.2} mm",
                    c.name, c.width
                ),
                detail: format!("{} near {}", c.name, p3(c.at)),
                measure: Some((
                    format!("circle {circle:.2} mm ({:.2} x wall {wall:.2} mm)", circle / wall),
                    format!("at most {:.2} mm ({ratio} x the wall)", ratio * wall),
                )),
                extra: "A feeder or a gate planted on a wall makes a hot spot of its own.".into(),
                first_fix: Some(Suggestion {
                    fix: format!("Move the {} to the end or edge of a section, so that it extends the section and makes no T.", c.name),
                    trade_off: "The mold of mold make places it on the thick section or at the part's -X side; another place is cut by hand.".into(),
                    confidence: Confidence::Sure,
                }),
                faces: Vec::new(),
                at: c.at,
            },
        ));
    }
    Ok(out)
}
