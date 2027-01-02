//! Thin webs beside holes (MACH-HOLE-EDGE, CamCraftLabs#612, #1618, #1620): the material between a
//! hole, or the round end of a slot, and a side of the part, and between two holes.
//! Provenance: our own geometry (axis-to-plane and axis-to-axis distances; the flat side faces are
//! in `hole_side.rs`, the least wall to any side in `hole_wall.rs`); the limits are `min_wall` and
//! the 1.5 x D edge distance of rules.json.

use crate::brep::Brep;
use crate::cyl::{self, CylGroup};
use crate::geom::{Mesh, add, dot, len, scale, sub};
use crate::hole_notch::breaks_out;
use crate::hole_pair::{SAME, Told};
use crate::hole_side::{EDGE_RATIO, Side, nearest_side};
use crate::hole_stack::Stack;
use crate::hole_surface::apart;
use crate::hole_wall::{Found, Part, SLACK, Wall};
use crate::hole_wall_cell::WIDEST;
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use crate::text::{f1, f2, t, tr};
use crate::{hole_kinds, hole_tube};
use findings::Severity;
use std::collections::BTreeSet;

pub const RULE: &str = "MACH-HOLE-EDGE";

/// What the check found, and what it could not measure (whole sentences).
#[derive(Debug, Default)]
pub struct Edges {
    pub hits: Vec<Hit>,
    pub not_measured: Vec<String>,
    /// The places in the findings of MACH-THIN-WALL that a wall beside a hole tells with the least
    /// value (CamCraftLabs#1660): the analysis leaves those findings to the wall of the hole.
    pub told: BTreeSet<usize>,
}

/// The findings: one for each hole with its least wall under `min_wall`, or else a note for each of
/// its bores with a side too near; one for each end of a slot and each pair of holes with a web
/// under `min_wall`. `tubes` has the faces of each finding of MACH-THIN-CYL-WALL: a bore of one gets
/// a finding only for a wall thinner than that finding tells. Cuts with a face in `folds`
/// (MACH-CLOSED-FOLD) are left out. `floors` has the faces of each finding of MACH-THIN-WALL.
pub fn check(
    rules: &Rules,
    (brep, mesh): (&Brep, &Mesh),
    s: &Settings,
    (tubes, floors): (&[Vec<usize>], &[Vec<usize>]),
    folds: &[usize],
) -> Edges {
    let (round, arcs): (Vec<CylGroup>, Vec<CylGroup>) = cyl::groups(brep)
        .into_iter()
        .filter(|g| g.radius > 0.0 && g.depth > 0.0)
        .partition(CylGroup::is_hole);
    let (open, mut bores): (Vec<CylGroup>, Vec<CylGroup>) =
        round.into_iter().partition(|g| breaks_out(brep, g));
    let mut part = Part::new(brep, mesh, s.min_wall, floors);
    let free = |g: &CylGroup| !g.faces.iter().any(|f| folds.contains(f));
    let arcs: Vec<CylGroup> = arcs.into_iter().filter(free).collect();
    let mut cuts = hole_kinds::cuts(brep, &part.next, (&arcs, &open), &mut bores);
    let mut holes = hole_kinds::holes(brep, &part.next, &bores);
    // A cone that belongs to a bore, open at a side or not, is no hole of its own.
    let taken: BTreeSet<usize> = &faces_of(&holes) | &faces_of(&cuts);
    let (whole, halves) = hole_kinds::tapers(brep, &part.next, &taken);
    holes.extend(whole);
    cuts.extend(halves);
    part.learn(&holes);
    part.learn(&cuts);

    let mut out = Edges::default();
    // The wall between two holes, or two cuts, is told once: the pairs of holes come first, and what
    // they tell is known when the sides of each hole are looked at.
    let all: Vec<&Stack> = holes.iter().chain(&cuts).collect();
    let mut told = Told::new(all.iter().copied());
    let mut pairs = Edges::default();
    let boxes: Vec<_> = holes.iter().map(|h| part.box_of(h)).collect();
    for (i, a) in holes.iter().enumerate() {
        for (j, b) in holes.iter().enumerate().skip(i + 1) {
            if apart(&boxes[i], &boxes[j]) > WIDEST * s.min_wall {
                continue;
            }
            let found = part.between(a, b).unwrap_or_default();
            told.unsure(i, said(a, &found.rough));
            if let Some(web) = pairs.between(rules, s, (a, b), found.least) {
                told.pair(i, j, web);
            }
        }
    }
    for (i, h) in all.iter().enumerate() {
        // Two holes are measured above. A cut sees the walls of a hole, or of a cut before it, that
        // it does not meet, when none between the two is told.
        let counts = |f: usize| {
            told.owners(f).iter().all(|k| {
                let seen = || !told.knows(i, *k) && !all[*k].runs_out(f, h);
                *k >= holes.len().max(i) || i >= holes.len() && seen()
            })
        };
        let found = part.beside(h, counts);
        told.unsure(i, said(h, &found.rough));
        let known = hole_tube::told(brep, h, tubes);
        // The note on the edge distance is no wall, and no pair of holes gives it.
        let is_told = |f: usize, web: f64| web < s.min_wall - 1e-6 && told.has_side(i, f, web);
        let sides = |g: &CylGroup| nearest_side(brep, mesh, g, s, is_told);
        let wall = out.beside(
            rules,
            (|a, b| part.one_side(a, b), sides),
            s,
            (h, known),
            &found,
        );
        if let Some(w) = wall {
            told.side(i, w.face, w.web);
        }
        if let Some((w, g)) = found.ledge.zip(h.groups.first()) {
            out.hits.push(ledge_hit(rules, g, w, s));
        }
        let in_line = hole_kinds::between_ends(mesh, h, floors);
        if let Some((a, b, web)) = in_line.filter(|x| x.2 < s.min_wall - SLACK) {
            out.hits.push(pair_hit(rules, &a, &b, web, s));
        }
    }
    out.hits.extend(pairs.hits);
    out.not_measured = told.sentences();
    out
}

fn faces_of(holes: &[Stack]) -> BTreeSet<usize> {
    let all = |h: &Stack| [&h.faces[..], &h.floors, &h.steps].concat();
    holes.iter().flat_map(all).collect()
}

impl Edges {
    /// The finding for the least wall beside a hole or a cut: `least`, or a flat side along it, which
    /// `side_of` finds for each bore. Returns the wall that it tells.
    fn beside(
        &mut self,
        rules: &Rules,
        (one_side, side_of): (
            impl Fn(usize, usize) -> bool,
            impl Fn(&CylGroup) -> Option<Side>,
        ),
        s: &Settings,
        (h, known): (&Stack, Option<f64>),
        found: &Found,
    ) -> Option<Wall> {
        let level = |g: &&CylGroup| !h.taper && (!h.cut || h.whole && g.is_hole());
        let bores = h.groups.iter().filter(level);
        let news = |web: f64| known.is_none_or(|k| web < k.min(s.min_wall));
        let sides: Vec<(&CylGroup, Side)> = bores
            .filter_map(|g| Some((g, side_of(g)?)))
            .filter(|x| news(x.1.web))
            .collect();
        let least = found.least.filter(|w| news(w.web));
        let thin = sides
            .iter()
            .filter(|(_, side)| side.web < s.min_wall - 1e-6)
            .min_by(|a, b| a.1.web.total_cmp(&b.1.web));
        let least = least.filter(|w| thin.is_none_or(|t| w.web < t.1.web - SAME));
        let told = if let Some((w, g)) = least.zip(h.groups.first()) {
            let side = Side {
                web: w.web,
                centre: w.web + g.radius,
                face: w.face,
            };
            self.hits
                .push(side_hit(rules, g, side, s, h.cut && !h.whole));
            // The wall is the least place of the material over the step, and the finding of
            // MACH-THIN-WALL tells the middle thickness of it (CamCraftLabs#1660).
            self.told.extend(found.told.iter().copied());
            Some(w)
        } else if let Some((g, side)) = thin {
            self.hits.push(side_hit(rules, g, *side, s, false));
            let (web, face) = (side.web, side.face);
            Some(Wall { web, face })
        } else {
            None
        };
        // The edge distance to another side is another matter: not to the face of that wall, or to
        // one next to it (a chamfer and its side).
        let near = |x: &Side| told.is_some_and(|w| one_side(w.face, x.face));
        let other = |x: &Side| x.web >= s.min_wall - 1e-6 && !near(x);
        let notes = sides.iter().filter(|(_, x)| other(x));
        self.hits
            .extend(notes.map(|(g, x)| side_hit(rules, g, *x, s, false)));
        told
    }

    /// The finding for the least wall between two holes: `least`, or the one between two bores.
    /// Returns the wall that it tells.
    fn between(
        &mut self,
        rules: &Rules,
        s: &Settings,
        (a, b): (&Stack, &Stack),
        least: Option<Wall>,
    ) -> Option<f64> {
        // A cone has its wide radius at one depth only.
        let plain = |h: &'_ Stack| if h.taper { 0 } else { h.groups.len() };
        let bores = a.groups[..plain(a)]
            .iter()
            .flat_map(|x| b.groups[..plain(b)].iter().map(move |y| (x, y)));
        let level = bores
            .filter_map(|(x, y)| Some((x, y, web_between(x, y)?)))
            .min_by(|x, y| x.2.total_cmp(&y.2))
            .filter(|x| x.2 < s.min_wall - 1e-6);
        let least = least.filter(|w| level.is_none_or(|x| w.web < x.2 - SAME));
        let named = a.groups.first().zip(b.groups.first());
        let least = least.zip(named).map(|(w, (x, y))| (x, y, w.web));
        let (x, y, web) = least.or(level)?;
        self.hits.push(pair_hit(rules, x, y, web, s));
        Some(web)
    }
}

/// The findings of MACH-THIN-WALL that remain when the walls beside the holes are told
/// (CamCraftLabs#1660): a finding over a floor or a step of a hole, with a face that is not square
/// to it, is left to the wall of the hole, which tells the least place of the material. One that
/// says how tall a wall is stays, as a tall tube wall does (CamCraftLabs#1618).
pub fn left_to_holes(hits: Vec<Hit>, told: &BTreeSet<usize>, thin: &str) -> Vec<Hit> {
    hits.into_iter()
        .enumerate()
        .filter(|(i, h)| !told.contains(i) || h.finding.why.limit.as_deref() != Some(thin))
        .map(|(_, h)| h)
        .collect()
}

/// The thinnest wall to a face that the check cannot measure to, and the sentence about it.
fn said(h: &Stack, rough: &[Wall]) -> Option<(Wall, String)> {
    let least = rough.iter().min_by(|a, b| a.web.total_cmp(&b.web));
    let (w, g) = least.zip(h.groups.first())?;
    let text = tr!(
        "web.not_measured",
        d = f1(2.0 * g.radius),
        at = p3(g.centre),
        web = f2(w.web),
        face = w.face
    );
    Some((*w, text))
}

/// The web between two holes with parallel axes that share some depth; `None` for holes that
/// are not parallel, do not overlap along the axis, or meet (a counterbore, crossing holes).
fn web_between(a: &CylGroup, b: &CylGroup) -> Option<f64> {
    if dot(a.axis, b.axis).abs() < 1.0 - 1e-6 {
        return None;
    }
    let ta = dot(a.centre, a.axis);
    let tb = dot(b.centre, a.axis);
    let lo = (ta - a.depth / 2.0).max(tb - b.depth / 2.0);
    let hi = (ta + a.depth / 2.0).min(tb + b.depth / 2.0);
    if hi - lo <= 1e-6 {
        return None;
    }
    let v = sub(b.centre, a.centre);
    let apart = len(sub(v, scale(a.axis, dot(v, a.axis))));
    let web = apart - a.radius - b.radius;
    (web > 1e-6).then_some(web)
}

fn side_hit(rules: &Rules, g: &CylGroup, side: Side, s: &Settings, cut: bool) -> Hit {
    let d = 2.0 * g.radius;
    let thin = side.web < s.min_wall - 1e-6;
    let (severity, measure, limit) = if thin {
        (
            Severity::Costly,
            tr!("web.measure", web = f2(side.web)),
            tr!("limit.mm", limit = s.min_wall),
        )
    } else {
        (
            Severity::Note,
            tr!(
                "web.edge.measure",
                centre = f2(side.centre),
                ratio = f2(side.centre / d)
            ),
            tr!(
                "web.edge.limit",
                ratio = EDGE_RATIO,
                limit = f1(EDGE_RATIO * d)
            ),
        )
    };
    let extra = if thin {
        String::new()
    } else {
        tr!("web.edge.why")
    };
    let mut faces: Vec<usize> = g.faces.iter().copied().chain([side.face]).collect();
    if cut {
        // The panel names a place by its first face: the end of a slot is no hole.
        faces.rotate_right(1);
    }
    let what = if cut {
        "web.slot.what"
    } else {
        "web.side.what"
    };
    hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: Some(severity),
            what: tr!(
                what,
                d = f1(d),
                at = p3(g.centre),
                web = f2(side.web),
                face = side.face
            ),
            detail: crate::text::faces_near(&format!("{faces:?}"), &p3(g.centre)),
            measure: Some((measure, limit)),
            extra,
            faces,
            at: g.centre,
        },
    )
}

/// A short ledge at a groove: it is meant to be there, so it takes no points and has no fix.
fn ledge_hit(rules: &Rules, g: &CylGroup, w: Wall, s: &Settings) -> Hit {
    let (web, face) = (w.web, w.face);
    let centre = web + g.radius;
    let mut h = side_hit(rules, g, Side { web, centre, face }, s, false);
    let (d, at) = (f1(2.0 * g.radius), p3(g.centre));
    let what = tr!("web.ledge.what", d = d, at = at, web = f2(web), face = face);
    let title = crate::groups::title(&h.finding).to_string();
    h.finding.what = format!("{title}: {what}");
    h.finding.severity = Severity::Note;
    h.finding.why.text = t("web.ledge.why").into();
    h.finding.suggestions = Vec::new();
    h.finding.no_safe_suggestion = Some(t("web.ledge.no_fix").into());
    h.points = Some(0.0);
    h
}

fn pair_hit(rules: &Rules, a: &CylGroup, b: &CylGroup, web: f64, s: &Settings) -> Hit {
    let faces: Vec<usize> = a.faces.iter().chain(b.faces.iter()).copied().collect();
    let at = scale(add(a.centre, b.centre), 0.5);
    hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: Some(Severity::Costly),
            what: tr!(
                "web.pair.what",
                a = f1(2.0 * a.radius),
                at = p3(a.centre),
                b = f1(2.0 * b.radius),
                other = p3(b.centre),
                web = f2(web)
            ),
            detail: crate::text::faces_near(&format!("{faces:?}"), &p3(at)),
            measure: Some((
                tr!("web.measure", web = f2(web)),
                tr!("limit.mm", limit = s.min_wall),
            )),
            extra: String::new(),
            faces,
            at,
        },
    )
}

#[cfg(test)]
#[path = "hole_edge_tests.rs"]
mod tests;
