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
use crate::text::{f0, f1, face_near, faces_near, sentences, tr};
use findings::Severity;
use serde::Serialize;
use std::collections::HashMap;
use std::collections::hash_map::Entry;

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
    for one in halves(brep, &edgegeo::chamfers(brep, &s.directions)) {
        match cut(rules, brep, acc, set, s, &one) {
            Some(Cut::Tool(t)) => out.tools.push(t),
            Some(Cut::Odd(h)) => out.hits.push(*h),
            None => continue,
        }
        out.faces.extend(one.faces.iter().copied());
    }
    out
}

/// One chamfer as a finding sees it: a single face, or the two faces of one cone that a seam
/// splits, with the whole length of the cone (CamCraftLabs#1651).
#[derive(Debug)]
struct One {
    faces: Vec<usize>,
    width: f64,
    length: f64,
    axis: Option<V>,
}

/// The chamfers as findings: the faces of one cone split along a seam are one chamfer with the
/// whole length of the cone, as many CAD programs write a cone in two halves (CamCraftLabs#1651).
/// Two cones on one axis, one at each end of a hole, share no seam and keep their own findings.
fn halves(brep: &Brep, cs: &[Chamfer]) -> Vec<One> {
    let at: HashMap<usize, usize> = cs.iter().enumerate().map(|(i, c)| (c.face, i)).collect();
    // Union the chamfers whose faces share a smooth seam of the one cone.
    let mut parent: Vec<usize> = (0..cs.len()).collect();
    for e in &brep.edges {
        if e.faces.len() != 2 || e.faces[0] == e.faces[1] {
            continue;
        }
        let (Some(&i), Some(&j)) = (at.get(&e.faces[0]), at.get(&e.faces[1])) else {
            continue;
        };
        if edgegeo::same_cone(brep, e.faces[0], e.faces[1]) {
            let (ri, rj) = (root(&parent, i), root(&parent, j));
            parent[ri] = rj;
        }
    }
    let mut out: Vec<One> = Vec::new();
    let mut root_of: HashMap<usize, usize> = Default::default();
    for (i, c) in cs.iter().enumerate() {
        let root = root(&parent, i);
        match root_of.entry(root) {
            Entry::Occupied(o) => {
                let k = *o.get();
                out[k].faces.push(c.face);
                out[k].length += c.length;
            }
            Entry::Vacant(v) => {
                v.insert(out.len());
                out.push(One {
                    faces: vec![c.face],
                    width: c.width,
                    length: c.length,
                    axis: c.axis,
                });
            }
        }
    }
    out
}

/// The root of `x` in the union-find table `parent`.
fn root(parent: &[usize], mut x: usize) -> usize {
    while parent[x] != x {
        x = parent[x];
    }
    x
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
    o: &One,
) -> Option<Cut> {
    let face = brep.faces.get(o.faces[0])?;
    let ks = reaching(acc, o.faces[0], set, s);
    // The tilt of the face from a direction; a cone only round its own axis. A floor (tilt 0) or
    // a wall (90) of that direction is cut flat or by the side of an end mill: not a chamfer.
    let tilt = |k: usize| -> Option<f64> {
        let d = s.directions[k];
        if let Some(a) = o.axis
            && dot(a, d).abs() < 0.9999
        {
            return None;
        }
        let normal = match o.axis {
            Some(_) => face_tilt_cos(brep, o.faces[0], d)?,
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
    let size = tr!("chamfer.size", width = f1(o.width), length = f1(o.length));
    // The faces of the text: `3` for one face, `3, 7` for the two halves of one cone.
    let listed: Vec<String> = o.faces.iter().map(ToString::to_string).collect();
    let face_list = listed.join(", ");
    if let Some(a) = stock_angle(deg) {
        return Some(Cut::Tool(ToolLine {
            rule_id: RULE.to_string(),
            text: sentences(&[
                tr!(
                    "chamfer.tool",
                    angle = f0(a),
                    side = from,
                    face = face_list,
                    size = size
                ),
                flipped,
            ]),
            faces: o.faces.clone(),
        }));
    }
    let included = 2.0 * (90.0 - deg);
    let at = if o.faces.len() == 1 {
        brep.centre(face)
    } else {
        edgegeo::middle(brep, &o.faces)
    };
    let detail = if o.faces.len() == 1 {
        face_near(o.faces[0], &p3(at))
    } else {
        faces_near(&face_list, &p3(at))
    };
    let angles: Vec<String> = STOCK_ANGLES.iter().map(|a| format!("{a:.0}")).collect();
    let spec = HitSpec {
        rule: RULE,
        severity: Some(Severity::Costly),
        what: tr!("chamfer.odd.what", size = size, deg = f1(deg), side = from),
        detail,
        measure: Some((
            tr!(
                "chamfer.odd.measure",
                deg = f1(deg),
                included = f0(included)
            ),
            tr!("chamfer.odd.limit", list = angles.join(", ")),
        )),
        extra: sentences(&[tr!("chamfer.odd.why", included = f0(included)), flipped]),
        faces: o.faces.clone(),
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
    (w > 0.0).then_some(sum / w)
}

#[cfg(test)]
#[path = "chamfers_halves_tests.rs"]
mod tests;
