//! MACH-EDGE-CHAMFER (CamCraftLabs#425): outside chamfers. A chamfer at the angle of a stock
//! chamfer tool is cut in one pass per edge: no finding, only a line of the tool list. Any other
//! angle is cut with the part tilted or in many 3D passes (costly). Provenance: our own rule; the
//! stock angles are those of the Shars 2022 Tool Catalog p. 100 and Little Machine Shop catalog
//! 33 pp. 18, 20, named in data/machinability/rules.json; the geometry is in edgegeo.rs.

use crate::access::Access;
use crate::brep::Brep;
use crate::edgegeo::{self, Chamfer};
use crate::edges::{reaching, side};
use crate::geom::{V, cross, dot, len, sub};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use findings::Severity;
use serde::Serialize;

pub const RULE: &str = "MACH-EDGE-CHAMFER";

/// Included angles of stock chamfer tools for a vertical spindle, in degrees: carbide chamfer
/// mills of 60, 82, 90, 100 and 120 (Shars 2022 Tool Catalog p. 100); also 60 degree centre
/// drills and 90 degree drill-mills (Little Machine Shop catalog 33 p. 20) and 82 degree
/// countersinks (p. 18). The 45 degree double-angle cutters of Machinery's Handbook p. 814 are
/// arbor cutters for a horizontal mill, not shank tools, so 45 is not here.
pub const STOCK_ANGLES: [f64; 5] = [60.0, 82.0, 90.0, 100.0, 120.0];
/// A tilt closer than this to a stock angle counts as that angle, degrees.
const ANGLE_TOL: f64 = 0.5;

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
        .find(|a| (a - included).abs() <= ANGLE_TOL)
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
    for c in edgegeo::chamfers(brep, &s.directions) {
        match cut(rules, brep, acc, set, s, &c) {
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
    brep: &Brep,
    acc: &Access,
    set: &[usize],
    s: &Settings,
    c: &Chamfer,
) -> Option<Cut> {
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
    // A direction where a stock tool fits (the setups first), else the first one that reaches it.
    let (k, deg) = tilts
        .iter()
        .copied()
        .find(|(_, t)| stock_angle(*t).is_some())
        .or_else(|| tilts.first().copied())?;
    let (from, flipped) = side(s, set, k);
    let size = format!("{:.1} mm wide, {:.1} mm long", c.width, c.length);
    if let Some(a) = stock_angle(deg) {
        return Some(Cut::Tool(ToolLine {
            rule_id: RULE.to_string(),
            text: format!(
                "{a:.0} deg chamfer mill from the {from}, 1 pass per edge: the chamfer on face {}, {size}.{flipped}",
                c.face
            ),
            faces: vec![c.face],
        }));
    }
    let included = 2.0 * (90.0 - deg);
    let at = brep.centre(face);
    let angles: Vec<String> = STOCK_ANGLES.iter().map(|a| format!("{a:.0}")).collect();
    let spec = HitSpec {
        rule: RULE,
        severity: Some(Severity::Costly),
        what: format!(
            "chamfer on an edge, {size}, {deg:.1} deg to the face square to the tool, from the {from}: no stock chamfer tool"
        ),
        detail: format!("face {} near {}", c.face, p3(at)),
        measure: Some((
            format!(
                "chamfer face {deg:.1} deg to the face square to the tool: a {included:.0} deg included tool"
            ),
            format!(
                "a stock chamfer-tool angle: {} deg included",
                angles.join(", ")
            ),
        )),
        extra: format!(
            "No stock chamfer tool has a {included:.0} deg included angle, so the chamfer is cut flat with the part tilted to its angle (a sine vise or a tilting table: one more setup), or in many 3D passes with a ball end mill.{flipped}"
        ),
        faces: vec![c.face],
        at,
    };
    Some(Cut::Odd(Box::new(hit(rules, spec))))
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
