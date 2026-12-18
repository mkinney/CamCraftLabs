//! Does a counterbored hole fit a standard socket head cap screw (MACH-CBORE,
//! CamCraftLabs#640): the clearance hole names the screw, and the counterbore must be that
//! screw's counterbore diameter and at least as deep as its head.
//! Provenance: the drill and counterbore sizes of Machinery's Handbook 31st ed., p. 1744 and
//! p. 1815 (data/machinability/counterbores.json, numbers only); the counterbore finder and the
//! tolerances are our own.

use crate::brep::{Brep, Face};
use crate::cyl::{self, CylGroup};
use crate::geom::{V, add, dot, len, scale, sub};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::tapped::Tapped;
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
    page: String,
    /// True when every row was compared with the page; a row may say so on its own.
    checked: bool,
    screws: Vec<Row>,
}

#[derive(Debug, Deserialize)]
struct Row {
    screw: String,
    close: f64,
    normal: f64,
    cbore: f64,
    head: f64,
    #[serde(default)]
    checked: Option<bool>,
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
    /// The handbook page of the row.
    pub page: String,
    /// False while the row is not yet compared with the page.
    pub checked: bool,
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
                page: t.page.clone(),
                checked: r.checked.unwrap_or(t.checked),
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
/// step that faces the open end of the larger bore. A countersink or a round may stand between
/// the step and the clearance hole, and a chamfer or a round at the mouth.
#[derive(Debug, Clone)]
pub struct Counterbore {
    /// Clearance hole diameter, mm.
    pub hole: f64,
    /// Counterbore diameter, mm.
    pub dia: f64,
    /// Counterbore depth from the step to the open face (the wall that meets the step, and a
    /// chamfer or round at its mouth), mm.
    pub depth: f64,
    /// The faces of the counterbore wall, its mouth and the step.
    pub faces: Vec<usize>,
    /// The faces of the clearance hole.
    pub hole_faces: Vec<usize>,
    pub at: V,
}

/// How far a vertex may stand on the wrong side of the step or of a radius, mm.
const TOL: f64 = 1e-3;

fn face(brep: &Brep, id: usize) -> Option<&Face> {
    brep.faces.iter().find(|f| f.id == id)
}

/// The faces that share an edge with face `f`.
fn neighbours(brep: &Brep, f: usize) -> Vec<usize> {
    let mut out: Vec<usize> = brep
        .edges
        .iter()
        .filter(|e| e.faces.contains(&f))
        .flat_map(|e| e.faces.iter().copied().filter(|g| *g != f))
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn is_blend(brep: &Brep, f: usize) -> bool {
    face(brep, f).is_some_and(|x| matches!(x.kind.as_str(), "cone" | "torus"))
}

/// The step plane: `o` on the axis, `n` the normal of the step face.
struct Frame {
    o: V,
    n: V,
}

impl Frame {
    /// True when face `f` has vertices, and each one passes `ok(height above the step,
    /// distance from the axis)`.
    fn all(&self, brep: &Brep, f: usize, ok: impl Fn(f64, f64) -> bool) -> bool {
        face(brep, f).is_some_and(|x| {
            !x.vertices.is_empty() && x.vertices.iter().all(|v| ok(self.h(*v), self.r(*v)))
        })
    }
    fn h(&self, v: V) -> f64 {
        dot(sub(v, self.o), self.n)
    }
    fn r(&self, v: V) -> f64 {
        let d = sub(v, self.o);
        len(sub(d, scale(self.n, dot(d, self.n))))
    }
}

/// The counterbore whose step is plane face `p`, with the clearance hole `s` behind the step and
/// the bore `l` in front of it. Only the faces of `l` that meet the step count: the same
/// counterbore at both ends of a hole is one group `l`, and each end is found from its own step.
fn at_step(brep: &Brep, p: &Face, s: &CylGroup, l: &CylGroup) -> Option<Counterbore> {
    let e = brep
        .edges
        .iter()
        .find(|e| e.faces.contains(&p.id) && e.faces.iter().any(|f| l.faces.contains(f)))?;
    let o = add(s.centre, scale(s.axis, dot(sub(e.mid, s.centre), s.axis)));
    let fr = Frame { o, n: p.normal };
    let next = neighbours(brep, p.id);
    // the wall: the faces of `l` that meet the step, and the faces of `l` joined to them on
    // this side of the step (a wall split along its axis is still one wall)
    let on_wall = |f: usize| l.faces.contains(&f) && fr.all(brep, f, |h, _| h > -TOL);
    let mut walls: Vec<usize> = next.iter().copied().filter(|f| on_wall(*f)).collect();
    let mut i = 0;
    while let Some(w) = walls.get(i).copied() {
        for f in neighbours(brep, w) {
            if !walls.contains(&f) && on_wall(f) {
                walls.push(f);
            }
        }
        i += 1;
    }
    // the clearance hole behind the step, at once or through a countersink or round
    let hole = |f: usize| s.faces.contains(&f) && fr.all(brep, f, |h, _| h < TOL);
    let lead = |f: usize| {
        is_blend(brep, f)
            && fr.all(brep, f, |h, r| {
                h < TOL && r > s.radius - TOL && r < l.radius + TOL
            })
            && neighbours(brep, f).into_iter().any(hole)
    };
    if walls.is_empty() || !next.iter().any(|f| hole(*f) || lead(*f)) {
        return None;
    }
    // a chamfer or round at the mouth adds to the depth: the head seats on the step
    let mut mouth: Vec<usize> = walls
        .iter()
        .flat_map(|w| neighbours(brep, *w))
        .filter(|f| *f != p.id && !walls.contains(f) && is_blend(brep, *f))
        .filter(|f| fr.all(brep, *f, |h, r| h > -TOL && r > l.radius - TOL))
        .collect();
    mouth.sort_unstable();
    mouth.dedup();
    let depth = walls
        .iter()
        .chain(&mouth)
        .filter_map(|f| face(brep, *f))
        .flat_map(|x| x.vertices.iter().map(|v| fr.h(*v)))
        .fold(0.0, f64::max);
    (depth > TOL).then(|| Counterbore {
        hole: 2.0 * s.radius,
        dia: 2.0 * l.radius,
        depth,
        faces: walls.iter().chain(&mouth).copied().chain([p.id]).collect(),
        hole_faces: s.faces.clone(),
        at: e.mid,
    })
}

/// Every counterbore of the part, one for each step.
pub fn find(brep: &Brep) -> Vec<Counterbore> {
    let holes: Vec<CylGroup> = cyl::groups(brep)
        .into_iter()
        .filter(|g| g.is_hole())
        .collect();
    let mut out = Vec::new();
    for p in brep.faces.iter().filter(|f| f.kind == "plane") {
        for s in holes
            .iter()
            .filter(|s| dot(p.normal, s.axis).abs() > 0.9999)
        {
            for l in holes.iter().filter(|l| l.radius > s.radius + 1e-6) {
                let d = sub(l.centre, s.centre);
                let off = len(sub(d, scale(s.axis, dot(d, s.axis))));
                if dot(l.axis, s.axis).abs() < 0.9999 || off > 1e-2 {
                    continue;
                }
                out.extend(at_step(brep, p, s, l));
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

/// The note of a row that is not yet compared with its page, or nothing.
fn unread(w: &Screw) -> String {
    if w.checked {
        return String::new();
    }
    format!(
        " The {} row of counterbores.json is not yet compared with p. {} of the handbook.",
        w.name, w.page
    )
}

/// The MACH-CBORE notes. A counterbore over a tapped hole (one its hole feature names, or a
/// confirmed tap drill match in `tapped`) is a spotface for a thread, not a screw counterbore.
pub fn check(rules: &Rules, brep: &Brep, tapped: &[Tapped]) -> Result<Vec<Hit>, String> {
    let t = screws()?;
    let threaded: Vec<usize> = tapped
        .iter()
        .filter(|x| x.confirmed)
        .flat_map(|x| x.holes.iter().flat_map(|h| h.faces.iter().copied()))
        .collect();
    let mut out = Vec::new();
    for c in find(brep)
        .into_iter()
        .filter(|c| !c.hole_faces.iter().any(|f| threaded.contains(f)))
    {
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
                        "If this is for a cap screw ({}): its counterbore is D{:.2}, and a stock counterbore tool will not cut D{dia:.2}.{shallow}{}",
                        w.name,
                        w.cbore,
                        unread(w)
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
                    "If this is for a cap screw ({}): its head is {:.1} mm high and stands above the face.{}",
                    w.name,
                    w.head,
                    unread(w)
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
