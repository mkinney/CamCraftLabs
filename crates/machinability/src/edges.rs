//! MACH-EDGE-ROUND (CamCraftLabs#291): outside edge rounds. A round of a stock corner-rounding
//! radius is one pass per edge (a note); any other radius is 3D finishing in many ball-end passes
//! (costly). Chamfers are MACH-EDGE-CHAMFER's (chamfers.rs, CamCraftLabs#425). Provenance: our
//! own rule; the stock radii are those of Machinery's Handbook 29th ed. p. 812 (ANSI corner
//! rounding cutters), the Shars 2022 Tool Catalog p. 44 and Little Machine Shop catalog 33 p. 20,
//! named in data/machinability/rules.json; the geometry is in edgegeo.rs.

use crate::access::Access;
use crate::brep::Brep;
use crate::edgegeo::{self, Round};
use crate::geom::{V, dot};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::{Settings, label};
use crate::text::{f0, f1, f2, faces_near, sentences, tr};
use findings::Severity;

pub const RULE: &str = "MACH-EDGE-ROUND";

/// Stock corner-rounding end mill radii, in inches, smallest first: the Shars 2022 Tool Catalog
/// p. 44 sells 1/32 to 3/4 in. The ANSI form relieved cutters of Machinery's Handbook 29th ed.
/// p. 812 (1/16 to 1/2 in) and Little Machine Shop catalog 33 p. 20 (1/16, 1/8, 1/4) are among
/// them. No catalogue read lists a metric radius (0.5, 1, 2, 3 or 5 mm), so none is here.
pub const STOCK_RADII_IN: [(u32, u32); 15] = [
    (1, 32),
    (1, 16),
    (3, 32),
    (1, 8),
    (5, 32),
    (3, 16),
    (1, 4),
    (9, 32),
    (5, 16),
    (3, 8),
    (7, 16),
    (1, 2),
    (9, 16),
    (5, 8),
    (3, 4),
];
/// Scallop (cusp) height for the pass estimate of 3D finishing, mm (the issue's example).
pub const SCALLOP: f64 = 0.01;

fn radius_mm((n, d): (u32, u32)) -> f64 {
    25.4 * f64::from(n) / f64::from(d)
}

/// The stock corner-rounding radius that `r` is, as `(n, d)` inches: within 0.01 mm for an exact
/// radius, within 2 % for one estimated from the mesh.
pub fn stock_radius(r: f64, exact: bool) -> Option<(u32, u32)> {
    let tol = if exact { 0.01 } else { 0.02 * r };
    STOCK_RADII_IN
        .iter()
        .copied()
        .find(|s| (radius_mm(*s) - r).abs() <= tol)
}

/// A radius in the words of a finding: 1/8 in is 3.175 mm, and that is R3.18, also when the file's
/// number lies a rounding error below it (CamCraftLabs#1638).
pub fn radius_words(r: f64) -> String {
    f2(r + 1e-6)
}

/// The stock radii in words, for the limit of a finding.
fn stock_words() -> String {
    let list: Vec<String> = STOCK_RADII_IN
        .iter()
        .map(|(n, d)| format!("{n}/{d}"))
        .collect();
    tr!("round.limit", list = list.join(", "))
}

/// The directions that reach a face over at least half its area: those of the setups first.
pub(crate) fn reaching(acc: &Access, face: usize, set: &[usize], s: &Settings) -> Vec<usize> {
    let mut ks: Vec<usize> = set.to_vec();
    ks.extend((0..s.directions.len()).filter(|k| !set.contains(k)));
    ks.retain(|&k| acc.face_reach(face, k) >= 0.5);
    ks
}

/// The rounds of a part as findings.
pub fn check(rules: &Rules, brep: &Brep, acc: &Access, set: &[usize], s: &Settings) -> Vec<Hit> {
    round_hits(rules, brep, acc, set, s, edgegeo::rounds(brep))
}

/// The findings of the rounds. A round along a setup direction is a plain profile (the side of
/// an end mill cuts it) and is left out before the chains are made: a corner sphere would else
/// join it to the top-edge rounds, and the chain, led by the profile round, would hide them.
fn round_hits(
    rules: &Rules,
    brep: &Brep,
    acc: &Access,
    set: &[usize],
    s: &Settings,
    mut rounds: Vec<Round>,
) -> Vec<Hit> {
    rounds.retain(|r| !profile(r, set, s));
    chains(brep, rounds)
        .iter()
        .filter_map(|c| round_hit(rules, brep, acc, set, s, c))
        .collect()
}

/// A round whose axis is a setup direction: a plain profile.
fn profile(r: &Round, set: &[usize], s: &Settings) -> bool {
    r.axis
        .is_some_and(|a| set.iter().any(|&k| dot(a, s.directions[k]).abs() > 0.9999))
}

/// Two rounds have the same radius: within 0.01 mm when both radii are exact, else within 2 %
/// of the larger (the looser tolerance of the two, so that the order does not matter).
fn same_radius(a: &Round, b: &Round) -> bool {
    let tol = if a.exact && b.exact {
        0.01
    } else {
        0.02 * a.radius.max(b.radius)
    };
    (a.radius - b.radius).abs() <= tol
}

/// Round faces that touch and share a radius are one rounded edge (a chain round a profile).
/// A round that joins two chains makes them one, so the result does not depend on the order of
/// the faces. In each chain the exact rounds come first, then by face id: the head (whose radius,
/// axis and face the finding uses) is an exact radius when the chain has one, whatever the order.
fn chains(brep: &Brep, rounds: Vec<Round>) -> Vec<Vec<Round>> {
    let mut chains: Vec<Vec<Round>> = Vec::new();
    for r in rounds {
        let joins = |c: &Vec<Round>| {
            c.iter().any(|o| {
                same_radius(o, &r)
                    && brep
                        .edges
                        .iter()
                        .any(|e| e.faces.contains(&o.face) && e.faces.contains(&r.face))
            })
        };
        let hits: Vec<usize> = (0..chains.len()).filter(|&i| joins(&chains[i])).collect();
        let Some(&first) = hits.first() else {
            chains.push(vec![r]);
            continue;
        };
        // The later chains it touches move into the first one, which keeps its place.
        for &i in hits.iter().skip(1).rev() {
            let c = chains.remove(i);
            chains[first].extend(c);
        }
        chains[first].push(r);
    }
    for c in &mut chains {
        c.sort_by_key(|r| (!r.exact, r.face));
    }
    chains
}

/// The side a direction faces, and the note for a side other than the top: the part is turned
/// for it, and that side is one of the setups (MACH-SETUPS), or, when the setups chosen for the
/// rest of the part do not include it, one setup more.
pub(crate) fn side(s: &Settings, set: &[usize], k: usize) -> (String, String) {
    let d: V = s.directions[k];
    let name = label(d);
    let flipped = if dot(d, [0.0, 0.0, 1.0]) > 0.9999 {
        String::new()
    } else if set.contains(&k) {
        tr!("round.turned_counted")
    } else {
        tr!("round.turned_extra")
    };
    (name, flipped)
}

fn round_hit(
    rules: &Rules,
    brep: &Brep,
    acc: &Access,
    set: &[usize],
    s: &Settings,
    chain: &[Round],
) -> Option<Hit> {
    // A face that no direction reaches is MACH-UNDERCUT's: it does not hide the rest of its chain
    // (CamCraftLabs#1638).
    let open = |r: &&Round| !reaching(acc, r.face, set, s).is_empty();
    let chain: Vec<&Round> = chain.iter().filter(open).collect();
    let first = *chain.first()?;
    let mut faces: Vec<usize> = chain.iter().map(|r| r.face).collect();
    faces.sort_unstable();
    let k = *reaching(acc, first.face, set, s).first()?;
    let (from, flipped) = side(s, set, k);
    let length: f64 = chain.iter().map(|r| r.length).sum();
    let angle = chain.iter().map(|r| r.angle).fold(0.0, f64::max);
    let r = first.radius;
    let radius = if first.exact {
        format!("R{}", radius_words(r))
    } else {
        tr!("round.about", r = radius_words(r))
    };
    // A sphere corner alone has no length along an edge.
    let place = if length > 0.05 {
        tr!("round.on_edge", length = f1(length))
    } else {
        tr!("round.at_corner")
    };
    let at = edgegeo::middle(brep, &faces);
    let ids: Vec<String> = faces.iter().map(usize::to_string).collect();
    let detail = faces_near(&ids.join(", "), &p3(at));
    let limit = stock_words();
    let spec = match stock_radius(r, first.exact) {
        Some((n, d)) => {
            let inch = format!("{n}/{d}");
            HitSpec {
                rule: RULE,
                severity: Some(Severity::Note),
                what: tr!(
                    "round.stock.what",
                    radius = radius,
                    inch = inch,
                    place = place,
                    side = from
                ),
                detail,
                measure: Some((
                    tr!("round.stock.measure", radius = radius, inch = inch),
                    limit,
                )),
                extra: sentences(&[tr!("round.stock.why", inch = inch, side = from), flipped]),
                faces,
                at,
            }
        }
        None => {
            let ball = s.tool_min_radius;
            let size = match STOCK_RADII_IN.last() {
                Some(&(n, d)) if r > radius_mm((n, d)) + 0.01 => {
                    tr!("round.too_large", inch = format!("{n}/{d}"))
                }
                _ => String::new(),
            };
            let est = match edgegeo::passes(r, angle, ball, SCALLOP) {
                Some((step, n)) => tr!(
                    "round.passes",
                    n = n,
                    ball = ball,
                    scallop = SCALLOP,
                    step = f2(step * r),
                    arc = f0(angle.to_degrees())
                ),
                None if ball <= SCALLOP => tr!("round.no_passes", ball = ball, scallop = SCALLOP),
                None => String::new(),
            };
            HitSpec {
                rule: RULE,
                severity: Some(Severity::Costly),
                what: tr!(
                    "round.odd.what",
                    radius = radius,
                    place = place,
                    side = from
                ),
                detail,
                measure: Some((tr!("round.odd.measure", radius = radius), limit)),
                extra: sentences(&[tr!("round.odd.why"), size, est, flipped]),
                faces,
                at,
            }
        }
    };
    Some(hit(rules, spec))
}

#[cfg(test)]
#[path = "edges_tests.rs"]
mod tests;
