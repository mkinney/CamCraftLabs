//! Living hinges (MOLD-HINGE, CamCraftLabs#626): a thin web that joins two thicker bodies and
//! bends many times. The user marks the hinge by face ids (`Settings::hinges`); this module
//! measures the web (the thickness between its two flat faces), the land (the length of the web
//! across the hinge line), the shoulder radius (the rounds along the hinge line at the web), the
//! distance of each set gate from the web, and whether a weld-line hint touches the hinge, and
//! judges them against the limits of the rule. The marked faces are exempt from MOLD-WALL and
//! MOLD-THICK (a thin web is the point of a hinge). Provenance: our own geometry (a minimum-area
//! rectangle of the web face for the land (`rect`), point-to-triangle distance for the gate); the
//! limits and their source (EMME361 lecture slides, PDF pages 55 to 60) are in
//! data/mold/rules.json.

pub use crate::hinge_judge::{Fact, Facts, Reading, facts, judge};
use crate::hit::{Hit, face_list};
use crate::rect::{basis, rectangle, span};
use crate::rules::Rules;
use crate::settings::Settings;
use crate::topo::adjacency;
use machinability::brep::{Brep, Face};
use machinability::geom::{V, add, dot, len, scale, sub, unit};
use std::collections::BTreeSet;

/// Two flat faces face each other when their normals are this close to opposite.
const OPPOSED: f64 = -0.999;
/// A round runs along the hinge line when its axis is this close to parallel to it.
const ALONG: f64 = 0.99;
/// Geometry tolerance in mm.
const EPS: f64 = 1e-6;
/// A suggested gate is printed to 0.1 mm, so a user who types it in can land this much nearer
/// (half a step on each of three axes, rounded up), in mm.
const PRINTED: f64 = 0.1;

/// One marked hinge, measured.
#[derive(Debug, Clone)]
pub struct Hinge {
    /// The faces that belong to the hinge: the marked ones, the web face and the rounds at it.
    /// They are exempt from MOLD-WALL and MOLD-THICK.
    pub faces: Vec<usize>,
    /// The flat face of the web that is the smaller of the two, and the face opposite it.
    pub web_face: usize,
    pub opposite: usize,
    /// Thickness of the web in mm.
    pub web: f64,
    /// Length of the web across the hinge line in mm.
    pub land: f64,
    /// Length of the hinge along its line in mm.
    pub length: f64,
    /// The smallest round along the hinge line at the web; None when no round was found.
    pub radius: Option<f64>,
    pub rounds: Vec<usize>,
    pub line: V,
    pub at: V,
    web_tris: Vec<[V; 3]>,
}

fn face(brep: &Brep, id: usize) -> Option<&Face> {
    brep.faces.iter().find(|f| f.id == id)
}

fn finite(f: &Face) -> bool {
    !f.vertices.is_empty()
        && f.vertices.iter().flatten().all(|x| x.is_finite())
        && f.normal.iter().all(|x| x.is_finite())
        && len(f.normal) > EPS
}

/// True when the two flat faces overlap in the plane of `a`.
fn overlaps(a: &Face, b: &Face) -> bool {
    let (u, v) = basis(unit(a.normal));
    [u, v].iter().all(|d| {
        let (a0, a1) = span(a, *d);
        let (b0, b1) = span(b, *d);
        a1.min(b1) - a0.max(b0) > -EPS
    })
}

/// The nearest flat face behind `c` (into the material) that faces it, with the distance.
fn opposite<'a>(brep: &'a Brep, c: &Face) -> Option<(&'a Face, f64)> {
    let n = unit(c.normal);
    let o = c.vertices.first().copied()?;
    brep.faces
        .iter()
        .filter(|p| p.id != c.id && p.kind == "plane" && finite(p))
        .filter(|p| dot(n, unit(p.normal)) < OPPOSED)
        .filter_map(|p| {
            let sep = -dot(sub(p.vertices[0], o), n);
            (sep > EPS && overlaps(c, p)).then_some((p, sep))
        })
        .min_by(|x, y| x.1.total_cmp(&y.1))
}

/// Measures one marked hinge. An error names what is wrong with the mark.
pub fn measure(brep: &Brep, adj: &[Vec<usize>], marked: &[usize]) -> Result<Hinge, String> {
    if marked.is_empty() {
        return Err("hinge: give the faces of the hinge (its web, best with its rounds)".into());
    }
    let mut ids: Vec<usize> = marked.to_vec();
    ids.sort_unstable();
    ids.dedup();
    let mut pair: Option<(&Face, &Face, f64)> = None;
    for id in &ids {
        let f = face(brep, *id).ok_or(format!("hinge face F{id} is not a face of the part"))?;
        if f.kind != "plane" || !finite(f) {
            continue;
        }
        if let Some((p, sep)) = opposite(brep, f)
            && pair.is_none_or(|b| sep < b.2)
        {
            pair = Some((f, p, sep));
        }
    }
    let Some((a, b, web)) = pair else {
        return Err(format!(
            "hinge {}: no flat face of the web with a flat face opposite it; mark the web's flat face",
            face_list(&ids)
        ));
    };
    let (small, other) = if a.area <= b.area { (a, b) } else { (b, a) };
    let (length, land, line) = rectangle(small);
    if !(web.is_finite() && land.is_finite() && land > EPS && web > EPS) {
        return Err(format!("hinge {}: the web has no size", face_list(&ids)));
    }
    let mut near: BTreeSet<usize> = ids.iter().copied().collect();
    for id in ids.iter().copied().chain([small.id]) {
        near.extend(adj.get(id).into_iter().flatten().copied());
    }
    let rounds: Vec<usize> = near
        .into_iter()
        .filter_map(|id| face(brep, id))
        .filter(|f| {
            f.kind == "cylinder"
                && f.radius.is_some_and(|r| r.is_finite() && r > 0.0)
                && f.axis
                    .is_some_and(|x| len(x) > EPS && dot(unit(x), line).abs() > ALONG)
        })
        .map(|f| f.id)
        .collect();
    let radius = rounds
        .iter()
        .filter_map(|id| face(brep, *id).and_then(|f| f.radius))
        .min_by(f64::total_cmp);
    let mut faces = ids;
    faces.push(small.id);
    faces.extend(&rounds);
    faces.sort_unstable();
    faces.dedup();
    let web_tris = small
        .triangles
        .iter()
        .filter_map(|t| {
            Some([
                *small.vertices.get(t[0])?,
                *small.vertices.get(t[1])?,
                *small.vertices.get(t[2])?,
            ])
        })
        .collect();
    Ok(Hinge {
        faces,
        web_face: small.id,
        opposite: other.id,
        web,
        land,
        length,
        radius,
        rounds,
        line,
        at: brep.centre(small),
        web_tris,
    })
}

/// Measures every marked hinge of the settings. Two marks of one web (its two sides) are one
/// hinge, measured from the faces of both.
pub fn measure_all(brep: &Brep, marks: &[Vec<usize>]) -> Result<Vec<Hinge>, String> {
    if marks.is_empty() {
        return Ok(Vec::new());
    }
    let adj = adjacency(brep);
    let web = |h: &Hinge| (h.web_face, h.opposite);
    let mut out: Vec<Hinge> = Vec::new();
    for m in marks {
        let h = measure(brep, &adj, m)?;
        match out.iter_mut().find(|x| web(x) == web(&h)) {
            Some(same) => {
                let both: Vec<usize> = same.faces.iter().chain(&h.faces).copied().collect();
                *same = measure(brep, &adj, &both)?;
            }
            None => out.push(h),
        }
    }
    Ok(out)
}

fn div(n: f64, d: f64) -> f64 {
    if d.abs() < 1e-18 { 0.0 } else { n / d }
}

/// The point of the triangle nearest to `p`.
fn closest(p: V, a: V, b: V, c: V) -> V {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return add(a, scale(ab, div(d1, d1 - d3)));
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return add(a, scale(ac, div(d2, d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let w = div(d4 - d3, (d4 - d3) + (d5 - d6));
        return add(b, scale(sub(c, b), w));
    }
    let sum = va + vb + vc;
    add(a, add(scale(ab, div(vb, sum)), scale(ac, div(vc, sum))))
}

impl Hinge {
    /// The distance from the nearest of `gates` to the web (mm); None without a gate.
    pub fn gate_distance(&self, gates: &[V]) -> Option<f64> {
        gates
            .iter()
            .flat_map(|g| {
                self.web_tris
                    .iter()
                    .map(|t| len(sub(*g, closest(*g, t[0], t[1], t[2]))))
            })
            .filter(|d| d.is_finite())
            .min_by(f64::total_cmp)
    }

    /// True when a gate suggested at `p` would be judged too near this hinge: nearer to the web
    /// than `ratio` x the land (the rule's `gate_land_ratio`), with room for the printed place.
    pub fn too_near(&self, p: V, ratio: f64) -> bool {
        self.gate_distance(&[p])
            .is_some_and(|d| d < ratio * self.land + PRINTED)
    }

    /// The numbers for the judgement. `welds` are the weld-line hints; one that touches a face
    /// of the hinge counts only when a gate is set (the issue's rule).
    pub fn reading(&self, s: &Settings, material: &str, welds: &[Hit]) -> Reading {
        let weld = if s.gates.is_empty() {
            None
        } else {
            welds
                .iter()
                .filter(|h| h.finding.rule_id == "MOLD-WELD")
                .find(|h| h.faces.iter().any(|f| self.faces.contains(f)))
                .map(|h| h.finding.what.clone())
        };
        Reading {
            web: self.web,
            land: self.land,
            radius: self.radius,
            gate: self.gate_distance(&s.gates),
            weld,
            material: material.to_string(),
            faces: self.faces.clone(),
            at: self.at,
        }
    }
}

/// Every MOLD-HINGE finding of the marked hinges, and the facts of each hinge (one that passes
/// too), in the order of the marks.
pub fn check(
    rules: &Rules,
    hinges: &[Hinge],
    s: &Settings,
    material: &str,
    welds: &[Hit],
) -> Result<(Vec<Hit>, Vec<Facts>), String> {
    let (mut hits, mut all) = (Vec::new(), Vec::new());
    for h in hinges {
        let r = h.reading(s, material, welds);
        hits.extend(judge(rules, &r)?);
        all.push(facts(rules, &r)?);
    }
    Ok((hits, all))
}
