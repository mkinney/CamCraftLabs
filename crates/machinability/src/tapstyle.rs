//! Which tap by the kind of the hole (MACH-THREAD, CamCraftLabs#1288): a spiral-point tap pushes the
//! chips ahead, out of a through hole; in a blind hole they would pack at the bottom, so a
//! spiral-flute tap pulls them up, and by hand a plain hand tap does it. And whether a blind hole
//! could go right through.
//! Provenance: United States Cutting Tool Institute, Tap Style Selections By Chip Management,
//! pp. 1-2 (hand, spiral-point and spiral-flute taps); LittleMachineShop, Choosing the correct Tap
//! (no spiral flutes for the fine chips of free-machining brass and cast iron). Both are sources of
//! the rule. The rays below the hole are our own geometry.

use crate::brep::Brep;
use crate::cyl::CylGroup;
use crate::geom::{Mesh, V, add, cross, dot, scale, unit};
use crate::material::Material;
use crate::rules::{Hit, HitSpec, Rules, THROUGH_HOLE, hit_with};
use crate::settings::{Settings, ThreadSpec};
use crate::text::{sentences, t, tr};
use crate::threads::Thread;
use findings::{Finding, Severity};

const RULE: &str = "MACH-THREAD";
const THROUGH: &str = "thread.style.through";
const BLIND: &str = "thread.style.blind";
const BLIND_SHORT: &str = "thread.style.blind_short";

/// The advice for a hole; none for a pipe thread, whose taper tap is a kind of its own.
pub fn advice(thread: &Thread, blind: bool, m: &Material) -> &'static str {
    match (thread.pipe, blind, m.short_chips) {
        (true, ..) => "",
        (_, false, _) => t(THROUGH),
        (_, true, false) => t(BLIND),
        (_, true, true) => t(BLIND_SHORT),
    }
}

/// Where a thread is, and what named it (the settings, a hole feature, a tap drill match).
pub struct Place<'a> {
    pub at: V,
    pub faces: &'a [usize],
    pub from: &'a str,
    /// A blind hole with little material below it ([`could_go_through`]).
    pub could_go_through: bool,
}

impl Place<'_> {
    /// `thread M6x1 (named in the settings)`.
    pub(crate) fn text(&self, spec: &ThreadSpec) -> String {
        tr!("thread.at", thread = spec.spec, from = self.from)
    }
}

/// The MACH-THREAD findings of one thread: each names its tool and the tap for its kind of hole.
pub(crate) struct Out<'a> {
    pub rules: &'a Rules,
    pub spec: &'a ThreadSpec,
    pub tool: String,
    pub style: &'static str,
    pub place: Place<'a>,
    pub hits: Vec<Hit>,
}

impl Out<'_> {
    pub fn add(
        &mut self,
        severity: Severity,
        what: String,
        measure: Option<(String, String)>,
        why: String,
    ) {
        let tool = tr!("thread.extra", why = why, tool = self.tool);
        let met: &[&str] = if self.place.could_go_through {
            &[THROUGH_HOLE]
        } else {
            &[]
        };
        self.hits.push(hit_with(
            self.rules,
            HitSpec {
                rule: RULE,
                severity: Some(severity),
                what: format!("{}: {what}", self.spec.spec),
                detail: self.place.text(self.spec),
                measure,
                extra: sentences(&[tool, self.style.to_string()]),
                faces: self.place.faces.to_vec(),
                at: self.place.at,
            },
            met,
        ));
    }
}

/// The tap of each thread with a finding, for the shop report, in the words of the finding: one line
/// for each thread and kind of hole, with its faces (`faces[n]` names those of finding `n`), and
/// the question whether a blind hole can go through where the finding asks it.
pub fn lines(rules: &Rules, found: &[Finding], faces: &[Vec<String>]) -> Vec<String> {
    let fixes = rules.rules.get(RULE).map(|r| r.suggestions.as_slice());
    let asks = |f: &Finding| {
        let when = fixes.unwrap_or_default().iter();
        let mut when = when.filter(|g| g.when.as_deref() == Some(THROUGH_HOLE));
        when.find(|g| f.suggestions.iter().any(|x| x.fix == g.fix))
            .map(|g| g.fix.clone())
    };
    let mut out: Vec<(String, String, Vec<String>)> = Vec::new();
    for (n, f) in found.iter().enumerate().filter(|(_, f)| f.rule_id == RULE) {
        let styles = [THROUGH, BLIND, BLIND_SHORT].map(t);
        let Some(style) = styles.into_iter().find(|w| f.why.text.contains(w)) else {
            continue;
        };
        let thread = f.location.detail.clone().unwrap_or_default();
        let advice = sentences(&[style.to_string(), asks(f).unwrap_or_default()]);
        let at = match out.iter().position(|o| o.0 == thread && o.1 == advice) {
            Some(i) => i,
            None => {
                out.push((thread, advice, Vec::new()));
                out.len() - 1
            }
        };
        for name in faces.get(n).into_iter().flatten() {
            if !out[at].2.contains(name) {
                out[at].2.push(name.clone());
            }
        }
    }
    let line = |(thread, advice, faces): (String, String, Vec<String>)| {
        let place: Vec<String> = [thread].into_iter().chain(faces).collect();
        format!("{}: {advice}", place.join(", "))
    };
    out.into_iter().map(line).collect()
}

/// Rays round the axis, besides the one on it, at this share of the radius.
const RAYS: usize = 12;
const RIM: f64 = 0.95;
const STEP: f64 = 1e-4;

/// True when little material is below the blind hole `g`, with a flat floor or a drill point, and
/// a drill would come out of it cleanly: through one outside face, square to the hole. The limit
/// is that of MACH-HOLE-FLAT-BOTTOM.
pub fn could_go_through(brep: &Brep, mesh: &Mesh, g: &CylGroup, s: &Settings) -> bool {
    let limit = s.max_through_floor_ratio * 2.0 * g.radius;
    let floors: Vec<usize> = brep
        .edges
        .iter()
        .filter(|e| e.faces.iter().any(|f| g.faces.contains(f)))
        .flat_map(|e| e.faces.iter().copied())
        .filter(|f| !g.faces.contains(f))
        .collect();
    [1.0, -1.0].iter().any(|k| {
        let d = scale(g.axis, *k);
        below(brep, mesh, g, d, &floors).is_some_and(|t| t < limit)
    })
}

/// The material below the end of `g` towards `d`, on its axis, when every ray goes in through a
/// face of `floors` and out through the same outside face, square to the hole.
fn below(brep: &Brep, mesh: &Mesh, g: &CylGroup, d: V, floors: &[usize]) -> Option<f64> {
    let least = (0..3).min_by(|a, b| d[*a].abs().total_cmp(&d[*b].abs()))?;
    let mut other = [0.0; 3];
    other[least] = 1.0;
    let u = unit(cross(d, other));
    let v = cross(d, u);
    let end = add(g.centre, scale(d, g.depth / 2.0 - STEP));
    let mut out: Option<(f64, usize)> = None;
    for k in 0..=RAYS {
        let (sin, cos) = (std::f64::consts::TAU * k as f64 / RAYS as f64).sin_cos();
        let r = if k == 0 { 0.0 } else { RIM * g.radius };
        let o = add(end, add(scale(u, r * cos), scale(v, r * sin)));
        let (t, tri) = mesh.hit(o, d)?;
        if !floors.contains(&mesh.tris.get(tri)?.face) {
            return None;
        }
        let (thick, tri) = mesh.hit(add(o, scale(d, t + STEP)), d)?;
        let face = mesh.tris.get(tri)?.face;
        match out {
            None => out = Some((thick + STEP, face)),
            Some((_, f)) if f != face => return None,
            Some(_) => {}
        }
    }
    let (thick, face) = out?;
    let f = brep.faces.get(face)?;
    let square = f.kind == "plane" && dot(f.normal, d) > 0.9999;
    (square && brep.is_stock_face(f)).then_some(thick)
}

#[cfg(test)]
#[path = "tapstyle_tests.rs"]
mod tests;
