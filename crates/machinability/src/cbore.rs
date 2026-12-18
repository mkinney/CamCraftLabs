//! Does a counterbored hole fit a standard socket head cap screw (MACH-CBORE,
//! CamCraftLabs#640): the clearance hole names the screw, and the counterbore must be that
//! screw's counterbore diameter and at least as deep as its head.
//! Provenance: the drill and counterbore sizes of Machinery's Handbook 31st ed., p. 1744 and
//! p. 1815 (data/machinability/counterbores.json, numbers only); the counterbore finder and the
//! tolerances are our own.

use crate::brep::Brep;
use crate::cyl::{self, CylGroup};
use crate::geom::{V, dot, len, scale, sub};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use serde::Deserialize;

const COUNTERBORES_JSON: &str = include_str!("../../../data/machinability/counterbores.json");
const MM_PER_INCH: f64 = 25.4;

#[derive(Debug, Deserialize)]
struct Data {
    tolerance_mm: f64,
    clearance_slack_mm: f64,
    tables: Vec<Table>,
}

#[derive(Debug, Deserialize)]
struct Table {
    series: String,
    unit: String,
    screws: Vec<Row>,
}

#[derive(Debug, Deserialize)]
struct Row {
    screw: String,
    close: f64,
    normal: f64,
    cbore: f64,
    head: f64,
}

/// One cap screw of the table, its sizes in mm.
#[derive(Debug, Clone, PartialEq)]
pub struct Screw {
    /// As a finding names it: `M6`, `#10` or `1/4-inch`.
    pub name: String,
    pub close: f64,
    pub normal: f64,
    pub cbore: f64,
    pub head: f64,
}

/// The screw table and its tolerances.
#[derive(Debug, Clone)]
pub struct Screws {
    /// How far the counterbore may be from the table size, mm (our own tolerance).
    pub tolerance: f64,
    /// How far the clearance hole may be outside the close-fit to normal-fit range, mm.
    pub slack: f64,
    pub screws: Vec<Screw>,
}

/// The screws of counterbores.json, both tables, in mm.
pub fn screws() -> Result<Screws, String> {
    let d: Data = serde_json::from_str(COUNTERBORES_JSON)
        .map_err(|e| format!("machinability counterbores.json: {e}"))?;
    let mut screws = Vec::new();
    for t in &d.tables {
        let k = match t.unit.as_str() {
            "mm" => 1.0,
            "in" => MM_PER_INCH,
            u => {
                return Err(format!(
                    "machinability counterbores.json: {}: unknown unit {u}",
                    t.series
                ));
            }
        };
        for r in &t.screws {
            let name = match (k == 1.0, r.screw.starts_with('#')) {
                (true, _) | (false, true) => r.screw.clone(),
                (false, false) => format!("{}-inch", r.screw),
            };
            screws.push(Screw {
                name,
                close: r.close * k,
                normal: r.normal * k,
                cbore: r.cbore * k,
                head: r.head * k,
            });
        }
    }
    Ok(Screws {
        tolerance: d.tolerance_mm,
        slack: d.clearance_slack_mm,
        screws,
    })
}

/// A counterbore: a larger bore over a smaller coaxial one, the two meeting at a flat annular
/// step that faces the open end of the larger bore.
#[derive(Debug, Clone)]
pub struct Counterbore {
    /// Clearance hole diameter, mm.
    pub hole: f64,
    /// Counterbore diameter, mm.
    pub dia: f64,
    /// Counterbore depth (the length of its wall), mm.
    pub depth: f64,
    /// The faces of the counterbore wall and the step.
    pub faces: Vec<usize>,
    pub at: V,
}

/// A plane face square to `axis` that meets a face of `small` and a face of `large`, with the
/// point where it meets `large`.
fn step(brep: &Brep, small: &CylGroup, large: &CylGroup) -> Option<(usize, V)> {
    let meets = |g: &CylGroup, p: usize| {
        brep.edges.iter().find(|e| {
            e.faces.contains(&p) && e.faces.iter().any(|f| *f != p && g.faces.contains(f))
        })
    };
    brep.faces
        .iter()
        .filter(|f| f.kind == "plane" && dot(f.normal, small.axis).abs() > 0.9999)
        .find_map(|f| {
            meets(small, f.id)?;
            let e = meets(large, f.id)?;
            // the step faces the counterbore: the large bore on its side, the small one behind
            let up = dot(sub(large.centre, e.mid), f.normal) > 0.0;
            let down = dot(sub(small.centre, e.mid), f.normal) < 0.0;
            (up && down).then_some((f.id, e.mid))
        })
}

/// Every counterbore of the part.
pub fn find(brep: &Brep) -> Vec<Counterbore> {
    let holes: Vec<CylGroup> = cyl::groups(brep)
        .into_iter()
        .filter(|g| g.is_hole())
        .collect();
    let mut out = Vec::new();
    for s in &holes {
        for l in holes.iter().filter(|l| l.radius > s.radius + 1e-6) {
            let d = sub(l.centre, s.centre);
            let off = len(sub(d, scale(s.axis, dot(d, s.axis))));
            if dot(l.axis, s.axis).abs() < 0.9999 || off > 1e-2 {
                continue;
            }
            if let Some((face, at)) = step(brep, s, l) {
                out.push(Counterbore {
                    hole: 2.0 * s.radius,
                    dia: 2.0 * l.radius,
                    depth: l.depth,
                    faces: l.faces.iter().copied().chain([face]).collect(),
                    at,
                });
            }
        }
    }
    out
}

/// What is wrong with a counterbore for the screws its clearance hole fits, if anything.
pub enum Verdict<'a> {
    /// No screw's clearance hole, or a screw that it fits.
    Fits,
    /// The counterbore is not the diameter of any screw the hole fits: the nearest one.
    Diameter(&'a Screw),
    /// The diameter fits this screw, but the counterbore is shallower than its head.
    Shallow(&'a Screw),
}

pub fn judge<'a>(t: &'a Screws, c: &Counterbore) -> Verdict<'a> {
    let eps = 1e-6;
    let cands: Vec<&Screw> = t
        .screws
        .iter()
        .filter(|w| c.hole >= w.close - t.slack - eps && c.hole <= w.normal + t.slack + eps)
        .collect();
    let fits = |w: &Screw| (c.dia - w.cbore).abs() <= t.tolerance + eps;
    let deep = |w: &Screw| c.depth >= w.head - eps;
    if cands.is_empty() || cands.iter().any(|w| fits(w) && deep(w)) {
        return Verdict::Fits;
    }
    if let Some(w) = cands.iter().find(|w| fits(w)) {
        return Verdict::Shallow(w);
    }
    let off = |w: &&Screw| (c.dia - w.cbore).abs();
    match cands.iter().min_by(|a, b| off(a).total_cmp(&off(b))) {
        Some(w) => Verdict::Diameter(w),
        None => Verdict::Fits,
    }
}

pub fn check(rules: &Rules, brep: &Brep) -> Result<Vec<Hit>, String> {
    let t = screws()?;
    let mut out = Vec::new();
    for c in find(brep) {
        let (hole, dia, depth) = (c.hole, c.dia, c.depth);
        let what = format!("D{dia:.2} counterbore over a D{hole:.2} clearance hole");
        let (what, measure, extra) = match judge(&t, &c) {
            Verdict::Fits => continue,
            Verdict::Diameter(w) => {
                let shallow = if depth < w.head - 1e-6 {
                    format!(
                        " It is also {depth:.1} mm deep, less than the {:.1} mm head.",
                        w.head
                    )
                } else {
                    String::new()
                };
                (
                    what,
                    (
                        format!("D{dia:.2} mm"),
                        format!("D{:.2} mm +/- {} for {}", w.cbore, t.tolerance, w.name),
                    ),
                    format!(
                        "If this is for a cap screw ({}): its counterbore is D{:.2}, and a stock counterbore tool will not cut D{dia:.2}.{shallow}",
                        w.name, w.cbore
                    ),
                )
            }
            Verdict::Shallow(w) => (
                format!("{what}, {depth:.1} mm deep"),
                (
                    format!("{depth:.1} mm deep"),
                    format!("at least {:.1} mm ({} head)", w.head, w.name),
                ),
                format!(
                    "If this is for a cap screw ({}): its head is {:.1} mm high and stands above the face.",
                    w.name, w.head
                ),
            ),
        };
        out.push(hit(
            rules,
            HitSpec {
                rule: "MACH-CBORE",
                severity: None,
                what,
                detail: format!("counterbore at {}", p3(c.at)),
                measure: Some(measure),
                extra,
                faces: c.faces,
                at: c.at,
            },
        ));
    }
    Ok(out)
}
