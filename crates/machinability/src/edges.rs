//! MACH-EDGE-ROUND (CamCraftLabs#291): outside edge rounds and chamfers. A round of a stock
//! corner-rounding radius, or a chamfer of a stock chamfer-tool angle, is one pass per edge (a
//! note); any other radius or angle is 3D finishing in many ball-end passes, or a tilted setup
//! (costly). Provenance: our own rule; the stock radii and angles are those of Machinery's
//! Handbook 29th ed. p. 812 (ANSI corner rounding cutters), the Shars 2022 Tool Catalog pp. 44,
//! 100 and Little Machine Shop catalog 33 pp. 18, 20, named in data/machinability/rules.json;
//! the geometry is in edgegeo.rs.

use crate::access::Access;
use crate::brep::Brep;
use crate::edgegeo::{self, Chamfer, Round};
use crate::geom::{V, cross, dot, len, sub};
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
/// Included angles of stock chamfer tools for a vertical spindle, in degrees: carbide chamfer
/// mills of 60, 82, 90, 100 and 120 (Shars 2022 Tool Catalog p. 100); also 60 degree centre
/// drills and 90 degree drill-mills (Little Machine Shop catalog 33 p. 20) and 82 degree
/// countersinks (p. 18). The 45 degree double-angle cutters of Machinery's Handbook p. 814 are
/// arbor cutters for a horizontal mill, not shank tools, so 45 is not here.
pub const STOCK_ANGLES: [f64; 5] = [60.0, 82.0, 90.0, 100.0, 120.0];
/// Scallop (cusp) height for the pass estimate of 3D finishing, mm (the issue's example).
pub const SCALLOP: f64 = 0.01;
/// A tilt closer than this to a stock angle counts as that angle, degrees.
const ANGLE_TOL: f64 = 0.5;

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

/// The stock chamfer-tool angle (included, degrees) of a face tilted `tilt` degrees from the tool
/// axis: the tool's half angle is 90 - tilt.
pub fn stock_angle(tilt: f64) -> Option<f64> {
    let included = 2.0 * (90.0 - tilt);
    STOCK_ANGLES
        .iter()
        .copied()
        .find(|a| (a - included).abs() <= ANGLE_TOL)
}

/// The directions that reach a face over at least half its area: those of the setups first.
fn reaching(acc: &Access, face: usize, set: &[usize], s: &Settings) -> Vec<usize> {
    let mut ks: Vec<usize> = set.to_vec();
    ks.extend((0..s.directions.len()).filter(|k| !set.contains(k)));
    ks.retain(|&k| acc.face_reach(face, k) >= 0.5);
    ks
}

/// The rounds and chamfers of a part as findings, and the chamfer faces (so that MACH-ODD-ANGLE
/// does not report a chamfer again).
pub fn check(
    rules: &Rules,
    brep: &Brep,
    acc: &Access,
    set: &[usize],
    s: &Settings,
) -> (Vec<Hit>, Vec<usize>) {
    let mut out = round_hits(rules, brep, acc, set, s, edgegeo::rounds(brep));
    let mut faces = Vec::new();
    for c in edgegeo::chamfers(brep, &s.directions) {
        if let Some(h) = chamfer_hit(rules, brep, acc, set, s, &c) {
            faces.push(c.face);
            out.push(h);
        }
    }
    (out, faces)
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

/// A MACH-ODD-ANGLE hit on `faces` is left out when all of them are chamfers reported here; a
/// hit with no faces is kept.
pub fn only_chamfers(faces: &[usize], chamfers: &[usize]) -> bool {
    !faces.is_empty() && faces.iter().all(|f| chamfers.contains(f))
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
fn side(s: &Settings, set: &[usize], k: usize) -> (String, &'static str) {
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

fn chamfer_hit(
    rules: &Rules,
    brep: &Brep,
    acc: &Access,
    set: &[usize],
    s: &Settings,
    c: &Chamfer,
) -> Option<Hit> {
    let face = brep.faces.get(c.face)?;
    let ks = reaching(acc, c.face, set, s);
    // The tilt of the face from a direction; a cone only round its own axis. A floor (tilt 0) or
    // a wall (90) of that direction is cut flat or by the side of an end mill: not a chamfer.
    let tilt = |k: usize| -> Option<f64> {
        let d = s.directions[k];
        if let Some(a) = c.axis
            && dot(a, d).abs() < 0.9999
        {
            return None;
        }
        let normal = match c.axis {
            Some(_) => face_tilt_cos(brep, c.face, d)?,
            None => dot(face.normal, d),
        };
        let deg = normal.clamp(-1.0, 1.0).acos().to_degrees();
        (deg > 5.0 && deg < 85.0).then_some(deg)
    };
    let tilts: Vec<(usize, f64)> = ks.iter().filter_map(|&k| tilt(k).map(|t| (k, t))).collect();
    // A direction where a stock tool fits, else the first one that reaches the face.
    let (k, deg) = tilts
        .iter()
        .copied()
        .find(|(_, t)| stock_angle(*t).is_some())
        .or_else(|| tilts.first().copied())?;
    let (from, flipped) = side(s, set, k);
    let included = 2.0 * (90.0 - deg);
    let at = brep.centre(face);
    let detail = format!("face {} near {}", c.face, p3(at));
    let angles: Vec<String> = STOCK_ANGLES.iter().map(|a| format!("{a:.0}")).collect();
    let limit = format!(
        "a stock chamfer-tool angle: {} deg included",
        angles.join(", ")
    );
    let measured =
        format!("chamfer face {deg:.1} deg from the tool axis: a {included:.0} deg included tool");
    let what_base = format!(
        "chamfer on an edge at {deg:.1} deg to the tool axis, {:.1} mm wide, {:.1} mm long, from the {from}",
        c.width, c.length
    );
    let spec = match stock_angle(deg) {
        Some(a) => HitSpec {
            rule: RULE,
            severity: Some(Severity::Note),
            what: format!("{what_base}: a {a:.0} deg chamfer tool"),
            detail,
            measure: Some((measured, limit)),
            extra: format!(
                "Use a {a:.0} deg chamfer mill (or a countersink or spot drill of that angle) from the {from}, one pass per edge.{flipped}"
            ),
            faces: vec![c.face],
            at,
        },
        None => HitSpec {
            rule: RULE,
            severity: Some(Severity::Costly),
            what: format!("{what_base}: no stock chamfer tool"),
            detail,
            measure: Some((measured, limit)),
            extra: format!(
                "No stock chamfer tool has a {included:.0} deg included angle, so the chamfer is cut in 3D passes with a ball end mill, or flat with the part tilted to its angle (a sine vise or a tilting table: one more setup).{flipped}"
            ),
            faces: vec![c.face],
            at,
        },
    };
    Some(hit(rules, spec))
}

/// The mean cosine between a face's facet normals and `d`.
fn face_tilt_cos(brep: &Brep, face: usize, d: V) -> Option<f64> {
    let f = brep.faces.get(face)?;
    let (mut sum, mut w) = (0.0, 0.0);
    for t in &f.triangles {
        let (Some(a), Some(b), Some(c)) = (
            f.vertices.get(t[0]),
            f.vertices.get(t[1]),
            f.vertices.get(t[2]),
        ) else {
            continue;
        };
        // twice the area times the unit normal
        let n = cross(sub(*b, *a), sub(*c, *a));
        sum += dot(n, d);
        w += len(n);
    }
    (w > 0.0).then(|| sum / w)
}

#[cfg(test)]
#[path = "edges_tests.rs"]
mod tests;
