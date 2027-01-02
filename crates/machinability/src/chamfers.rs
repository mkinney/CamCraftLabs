//! MACH-EDGE-CHAMFER (CamCraftLabs#425): outside chamfers, and the countersinks of holes
//! (CamCraftLabs#1619, cones.rs). A chamfer at the angle of a stock
//! chamfer tool is cut in one pass per edge: no finding, only a line of the tool list. Any other
//! angle is cut with the part tilted or in many 3D passes (costly). Provenance: our own rule; the
//! stock angles are those of the Shars 2022 Tool Catalog p. 100 and Little Machine Shop catalog
//! 33 pp. 18, 20, named in data/machinability/rules.json; the geometry is in edgegeo.rs.

use crate::access::Access;
use crate::brep::Brep;
use crate::cones::{self, Holes, InHole};
use crate::edgegeo::{self, Chamfer};
use crate::edges::{reaching, side};
use crate::geom::{dot, scale};
use crate::rules::{FLAT_CHAMFER, Hit, HitSpec, Rules, hit_with, p3};
use crate::settings::Settings;
use crate::text::{f0, f1, face_near, sentences, tr};
use findings::Severity;
use serde::Serialize;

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
    let holes = Holes::new(brep);
    for c in edgegeo::chamfers(brep, &s.directions) {
        match cut(rules, (brep, &holes), acc, set, s, &c) {
            Some(Cut::Tool(t)) => out.tools.push(t),
            Some(Cut::Odd(h)) => out.hits.push(*h),
            None => continue,
        }
        out.faces.push(c.face);
    }
    out
}

/// A MACH-ODD-ANGLE hit on `faces` is left out when all of them are chamfers of this rule; a hit
/// with no faces is kept.
pub fn only_chamfers(faces: &[usize], chamfers: &[usize]) -> bool {
    !faces.is_empty() && faces.iter().all(|f| chamfers.contains(f))
}

enum Cut {
    Tool(ToolLine),
    Odd(Box<Hit>),
}

fn cut(
    rules: &Rules,
    (brep, holes): (&Brep, &Holes),
    acc: &Access,
    set: &[usize],
    s: &Settings,
    c: &Chamfer,
) -> Option<Cut> {
    let face = brep.faces.get(c.face)?;
    let within = c.axis.and_then(|a| cones::in_hole(brep, holes, c.face, a));
    let sink = within.is_some();
    let ks = reaching(acc, c.face, set, s);
    // The tilt of the face from a direction; that of a cone from its own axis, along which the
    // direction must run. A floor (tilt 0) or a wall (90) of that direction is cut flat or by the
    // side of an end mill: not a chamfer.
    let tilt = |k: usize| -> Option<f64> {
        let d = s.directions[k];
        let normal = match c.axis {
            Some(a) if dot(a, d).abs() < 0.9999 => return None,
            Some(a) => cones::tilt_cos(brep, c.face, scale(a, dot(a, d).signum()))?,
            None => dot(face.normal, d),
        };
        let deg = normal.clamp(-1.0, 1.0).acos().to_degrees();
        (deg > 5.0 && deg < 85.0).then_some(deg)
    };
    let tilts: Vec<(usize, f64)> = ks.iter().filter_map(|&k| tilt(k).map(|t| (k, t))).collect();
    // A direction where a stock tool fits (the setups first), else the first one that reaches it.
    let (k, deg) = tilts
        .iter()
        .copied()
        .find(|(_, t)| stock_angle(*t).is_some())
        .or_else(|| tilts.first().copied())?;
    let (from, flipped) = side(s, set, k);
    let size = tr!("chamfer.size", width = f1(c.width), length = f1(c.length));
    if let Some(a) = stock_angle(deg) {
        return Some(Cut::Tool(ToolLine {
            rule_id: RULE.to_string(),
            text: sentences(&[
                if sink {
                    tr!(
                        "sink.tool",
                        angle = f0(a),
                        side = from,
                        face = c.face,
                        size = size
                    )
                } else {
                    tr!(
                        "chamfer.tool",
                        angle = f0(a),
                        side = from,
                        face = c.face,
                        size = size
                    )
                },
                flipped,
            ]),
            faces: vec![c.face],
        }));
    }
    let included = 2.0 * (90.0 - deg);
    // The larger of two drills leaves the cone of its point where the smaller hole goes on.
    if within == Some(InHole::Step) && cones::is_drill_point(included) {
        return None;
    }
    let at = brep.centre(face);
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
        detail: face_near(c.face, &p3(at)),
        measure: Some((measured, tr!("chamfer.odd.limit", list = angles.join(", ")))),
        extra: sentences(&[why, flipped]),
        faces: vec![c.face],
        at,
    };
    // Tilted, a flat chamfer lies square to the tool; the cone of a countersink never does.
    let met: &[&str] = if sink { &[] } else { &[FLAT_CHAMFER] };
    Some(Cut::Odd(Box::new(hit_with(rules, spec, met))))
}
