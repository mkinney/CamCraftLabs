//! MACH-EDGE-CHAMFER (CamCraftLabs#425): outside chamfers, and the countersinks of holes
//! (CamCraftLabs#1619, cones.rs). A chamfer at the angle of a stock
//! chamfer tool is cut in one pass per edge: no finding, only a line of the tool list. Any other
//! angle is cut with the part tilted or in many 3D passes (costly). Provenance: our own rule; the
//! stock angles are those of the Shars 2022 Tool Catalog p. 100 and Little Machine Shop catalog
//! 33 pp. 18, 20, named in data/machinability/rules.json; the geometry is in edgegeo.rs.

use crate::access::Access;
use crate::brep::Brep;
use crate::cone_parts;
use crate::cones::{self, InHole};
use crate::cyl::CylGroup;
use crate::edgegeo::{self, Chamfer};
use crate::edges::{reaching, side};
use crate::geom::{V, dot};
use crate::rules::{FLAT_CHAMFER, Hit, HitSpec, Rules, hit_with, p3};
use crate::settings::Settings;
use crate::text::{self, f0, f1, sentences, tr};
use findings::Severity;
use serde::Serialize;
use std::collections::HashMap;

pub const RULE: &str = "MACH-EDGE-CHAMFER";

/// Included angles of stock chamfer tools for a vertical spindle, in degrees: carbide chamfer
/// mills of 60, 82, 90, 100 and 120 (Shars 2022 Tool Catalog p. 100); also 60 degree centre
/// drills and 90 degree drill-mills (Little Machine Shop catalog 33 p. 20) and 82 degree
/// countersinks (p. 18). The 45 degree double-angle cutters of Machinery's Handbook p. 814 are
/// arbor cutters for a horizontal mill, not shank tools, so 45 is not here.
pub const STOCK_ANGLES: [f64; 5] = [60.0, 82.0, 90.0, 100.0, 120.0];
/// The stock chamfer-tool angle (included, degrees) for a chamfer face whose normal is `tilt`
/// degrees from the tool axis. That tilt is also the angle between the chamfer face and the face
/// square to the tool (the top face, for a chamfer cut from the top). The flank of a tool of
/// included angle A lies A/2 from its axis, so its normal lies 90 - A/2 from it: A = 180 - 2 tilt.
/// A 45 degree chamfer is a 90 degree tool. A chamfer 30 degrees to the top face is a 120 degree
/// tool from the top and, being 60 degrees to the side wall, a 60 degree tool from the side: both
/// stock. A chamfer 20 degrees to the top face is a 140 degree tool from the top and a 40 degree
/// tool from the side: neither is stock.
pub fn stock_angle(tilt: f64) -> Option<f64> {
    let included = 2.0 * (90.0 - tilt);
    STOCK_ANGLES
        .iter()
        .copied()
        .find(|a| (a - included).abs() <= cones::ANGLE_TOL)
}

/// A tool the part needs that is no finding (CamCraftLabs#425): a stock chamfer tool for a
/// chamfer at its angle, for example `90 deg chamfer mill from the top, 1 pass per edge: ...`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ToolLine {
    pub rule_id: String,
    pub text: String,
    pub faces: Vec<usize>,
}

impl ToolLine {
    /// `<rule>: <text>`, as the text report shows it.
    pub fn line(&self) -> String {
        format!("{}: {}", self.rule_id, self.text)
    }
}

/// One line for each tool, `<prefix><rule>: <text>`, each part through `esc` (the report
/// writers; `labelled` wraps the plain text itself).
pub fn tool_lines(tools: &[ToolLine], prefix: &str, esc: &dyn Fn(&str) -> String) -> String {
    let line = |t: &ToolLine| format!("{prefix}{}: {}\n", esc(&t.rule_id), esc(&t.text));
    tools.iter().map(line).collect()
}

/// What the chamfers of a part give: the findings (odd angles), the tool lines (stock angles),
/// and every chamfer face of either (so that MACH-ODD-ANGLE does not report a chamfer again).
#[derive(Default)]
pub struct Chamfers {
    pub hits: Vec<Hit>,
    pub tools: Vec<ToolLine>,
    pub faces: Vec<usize>,
}

pub fn check(rules: &Rules, brep: &Brep, acc: &Access, set: &[usize], s: &Settings) -> Chamfers {
    let mut out = Chamfers::default();
    let holes = cones::holes(brep);
    for group in halves(brep, edgegeo::chamfers(brep, &s.directions)) {
        let judge = |parts: &[Chamfer]| cut(rules, (brep, &holes), acc, set, s, parts);
        // Faces that cannot be measured together surely are judged each for itself.
        let cuts = match judge(&group) {
            Ok(one) => vec![one],
            Err(Unsure) => group
                .iter()
                .filter_map(|c| judge(std::slice::from_ref(c)).ok())
                .collect(),
        };
        for c in cuts.into_iter().flatten() {
            match c {
                Cut::Tool(t) => {
                    out.faces.extend(&t.faces);
                    out.tools.push(t);
                }
                Cut::Odd(h) => {
                    out.faces.extend(&h.faces);
                    out.hits.push(*h);
                }
            }
        }
    }
    out
}

/// The chamfers in groups, one for each finding: the faces of one cone split along a seam are one
/// chamfer, as many CAD programs write a cone in two halves (CamCraftLabs#1651). Two cones on one
/// axis, one at each end of a hole, share no seam and keep their own findings.
fn halves(brep: &Brep, cs: Vec<Chamfer>) -> Vec<Vec<Chamfer>> {
    let group_of: HashMap<usize, usize> = cone_parts::groups(brep)
        .iter()
        .flat_map(|g| g.iter().filter_map(|&f| Some((f, *g.first()?))))
        .collect();
    let mut out: Vec<Vec<Chamfer>> = Vec::new();
    let mut place: HashMap<usize, usize> = HashMap::new();
    for c in cs {
        // A plane stands alone under its own number, which no cone has.
        let key = group_of.get(&c.face).copied().unwrap_or(c.face);
        let k = *place.entry(key).or_insert(out.len());
        match out.get_mut(k) {
            Some(group) => group.push(c),
            None => out.push(vec![c]),
        }
    }
    out
}

/// A MACH-ODD-ANGLE hit on `faces` is left out when all of them are chamfers of this rule; a hit
/// with no faces is kept.
pub fn only_chamfers(faces: &[usize], chamfers: &[usize]) -> bool {
    !faces.is_empty() && faces.iter().all(|f| chamfers.contains(f))
}

/// The faces of a group have no size together that is sure ([`cone_parts::size`]).
struct Unsure;

/// The width and the length of the faces `open` of one chamfer: a single face has its own.
fn size_of(brep: &Brep, open: &[&Chamfer]) -> Result<(f64, f64), Unsure> {
    if let [one] = open {
        return Ok((one.width, one.length));
    }
    let faces: Vec<usize> = open.iter().map(|c| c.face).collect();
    let axis = open.first().and_then(|c| c.axis).ok_or(Unsure)?;
    cone_parts::size(brep, &faces, axis).ok_or(Unsure)
}

enum Cut {
    Tool(ToolLine),
    Odd(Box<Hit>),
}

/// The tilt of the chamfer `c` from the direction `d`, in degrees; a cone only round its own axis.
/// A floor (tilt 0) or a wall (90) of that direction is cut flat or by the side of an end mill: not
/// a chamfer.
fn tilt_of(brep: &Brep, c: &Chamfer, d: V) -> Option<f64> {
    let cos = match c.axis {
        Some(a) if dot(a, d).abs() < 0.9999 => return None,
        Some(_) => cones::tilt_cos(brep, c.face, d)?,
        None => dot(brep.faces.get(c.face)?.normal, d),
    };
    let deg = cos.clamp(-1.0, 1.0).acos().to_degrees();
    (deg > 5.0 && deg < 85.0).then_some(deg)
}

/// The cut of one chamfer: a face, or the parts of one cone. Access is judged for each part: the
/// result describes and marks those that the tool reaches, and there is none when it reaches none.
fn cut(
    rules: &Rules,
    (brep, holes): (&Brep, &[CylGroup]),
    acc: &Access,
    set: &[usize],
    s: &Settings,
    group: &[Chamfer],
) -> Result<Option<Cut>, Unsure> {
    let parts: Vec<usize> = group.iter().map(|c| c.face).collect();
    let axis = group.first().and_then(|c| c.axis);
    let within = axis.and_then(|a| cones::in_hole(brep, holes, &parts, a));
    let sink = within.is_some();
    let reach: Vec<(&Chamfer, Vec<usize>)> = group
        .iter()
        .map(|c| (c, reaching(acc, c.face, set, s)))
        .collect();
    // For each direction, the setups first: the parts that it reaches and their mean tilt.
    let others = (0..s.directions.len()).filter(|k| !set.contains(k));
    let ways: Vec<(usize, f64, Vec<&Chamfer>)> = set
        .iter()
        .copied()
        .chain(others)
        .filter_map(|k| {
            let (open, tilts): (Vec<&Chamfer>, Vec<f64>) = reach
                .iter()
                .filter(|(_, ks)| ks.contains(&k))
                .filter_map(|(c, _)| Some((*c, tilt_of(brep, c, s.directions[k])?)))
                .unzip();
            let mean = tilts.iter().sum::<f64>() / tilts.len() as f64;
            (!open.is_empty()).then_some((k, mean, open))
        })
        .collect();
    // A direction where a stock tool fits, else the first one that reaches it.
    let fits = ways.iter().find(|(_, t, _)| stock_angle(*t).is_some());
    let Some((k, deg, open)) = fits.or_else(|| ways.first()) else {
        return Ok(None);
    };
    let (k, deg) = (*k, *deg);
    let faces: Vec<usize> = open.iter().map(|c| c.face).collect();
    let (width, length) = size_of(brep, open)?;
    let (from, flipped) = side(s, set, k);
    let size = tr!("chamfer.size", width = f1(width), length = f1(length));
    // `3` for one face, `3, 7` for the parts of one cone.
    let ids: Vec<String> = faces.iter().map(usize::to_string).collect();
    if let Some(a) = stock_angle(deg) {
        let face = ids.join(", ");
        return Ok(Some(Cut::Tool(ToolLine {
            rule_id: RULE.to_string(),
            text: sentences(&[
                if sink {
                    tr!(
                        "sink.tool",
                        angle = f0(a),
                        side = from,
                        face = face,
                        size = size
                    )
                } else {
                    tr!(
                        "chamfer.tool",
                        angle = f0(a),
                        side = from,
                        face = face,
                        size = size
                    )
                },
                flipped,
            ]),
            faces,
        })));
    }
    let included = 2.0 * (90.0 - deg);
    // The larger of two drills leaves the cone of its point where the smaller hole goes on.
    if within == Some(InHole::Step) && cones::is_drill_point(included) {
        return Ok(None);
    }
    let at = edgegeo::middle(brep, &faces);
    let angles: Vec<String> = STOCK_ANGLES.iter().map(|a| format!("{a:.0}")).collect();
    let (tilt, wide) = (f1(deg), f0(included));
    let (what, measured, why) = if sink {
        (
            tr!("sink.odd.what", size = size, deg = tilt, side = from),
            tr!("sink.odd.measure", deg = tilt, included = wide),
            tr!("sink.odd.why", included = wide),
        )
    } else {
        (
            tr!("chamfer.odd.what", size = size, deg = tilt, side = from),
            tr!("chamfer.odd.measure", deg = tilt, included = wide),
            tr!("chamfer.odd.why", included = wide),
        )
    };
    let spec = HitSpec {
        rule: RULE,
        severity: Some(Severity::Costly),
        what,
        detail: tr!("place.near", thing = text::faces(&ids), at = p3(at)),
        measure: Some((measured, tr!("chamfer.odd.limit", list = angles.join(", ")))),
        extra: sentences(&[why, flipped]),
        faces,
        at,
    };
    // Tilted, a flat chamfer lies square to the tool; the cone of a countersink never does.
    let met: &[&str] = if sink { &[] } else { &[FLAT_CHAMFER] };
    Ok(Some(Cut::Odd(Box::new(hit_with(rules, spec, met)))))
}

#[cfg(test)]
#[path = "chamfers_halves_tests.rs"]
mod tests;
