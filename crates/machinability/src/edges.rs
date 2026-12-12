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

/// The stock radii in words, for the limit of a finding.
fn stock_words() -> String {
    let list: Vec<String> = STOCK_RADII_IN
        .iter()
        .map(|(n, d)| format!("{n}/{d}"))
        .collect();
    format!("a stock corner-rounding radius: {} in", list.join(", "))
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
pub(crate) fn side(s: &Settings, set: &[usize], k: usize) -> (String, &'static str) {
    let d: V = s.directions[k];
    let name = label(d);
    let flipped = if dot(d, [0.0, 0.0, 1.0]) > 0.9999 {
        ""
    } else if set.contains(&k) {
        " The part is turned for this side; the side is counted in the setups."
    } else {
        " The part is turned for this side; it is one setup more than the setups of the rest of the part."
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
    let first = chain.first()?;
    let mut faces: Vec<usize> = chain.iter().map(|r| r.face).collect();
    faces.sort_unstable();
    let k = *reaching(acc, first.face, set, s).first()?;
    let (from, flipped) = side(s, set, k);
    let length: f64 = chain.iter().map(|r| r.length).sum();
    let angle = chain.iter().map(|r| r.angle).fold(0.0, f64::max);
    let r = first.radius;
    let about = if first.exact { "" } else { "about " };
    // A sphere corner alone has no length along an edge.
    let place = if length > 0.05 {
        format!("on an edge, {length:.1} mm long")
    } else {
        "at a corner".to_string()
    };
    let at = edgegeo::middle(brep, &faces);
    let ids: Vec<String> = faces.iter().map(usize::to_string).collect();
    let detail = format!("faces {} near {}", ids.join(", "), p3(at));
    let limit = stock_words();
    let spec = match stock_radius(r, first.exact) {
        Some((n, d)) => HitSpec {
            rule: RULE,
            severity: Some(Severity::Note),
            what: format!("{about}R{r:.2} mm ({n}/{d} in) round {place}, from the {from}"),
            detail,
            measure: Some((
                format!("{about}R{r:.2} mm round: {n}/{d} in, a stock corner-rounding radius"),
                limit,
            )),
            extra: format!(
                "Use a {n}/{d} in corner-rounding end mill from the {from}, one pass per edge.{flipped}"
            ),
            faces,
            at,
        },
        None => {
            let ball = s.tool_min_radius;
            let size = match STOCK_RADII_IN.last() {
                Some(&(n, d)) if r > radius_mm((n, d)) + 0.01 => {
                    format!(" It is larger than the largest stock cutter ({n}/{d} in).")
                }
                _ => String::new(),
            };
            let est = match edgegeo::passes(r, angle, ball, SCALLOP) {
                Some((step, n)) => format!(
                    " About {n} passes along the edge with an R{ball} ball end (the smallest tool radius) for a {SCALLOP} mm scallop: a step of {:.2} mm across the {:.0} deg arc.",
                    step * r,
                    angle.to_degrees()
                ),
                None if ball <= SCALLOP => format!(
                    " No pass count is given: the smallest tool radius (R{ball} mm) must be larger than the {SCALLOP} mm scallop."
                ),
                None => String::new(),
            };
            HitSpec {
                rule: RULE,
                severity: Some(Severity::Costly),
                what: format!(
                    "{about}R{r:.2} mm round {place}, from the {from}: no stock corner-rounding cutter"
                ),
                detail,
                measure: Some((
                    format!("{about}R{r:.2} mm round, not a stock corner-rounding radius"),
                    limit,
                )),
                extra: format!(
                    "No stock corner-rounding end mill has this radius, so it is finished in 3D with a ball or bull-nose end mill in many stepover passes.{size}{est}{flipped}"
                ),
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
