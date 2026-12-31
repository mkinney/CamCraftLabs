//! Thin webs beside holes (MACH-HOLE-EDGE, CamCraftLabs#612, #1618, #1620): the material between a
//! hole, or the round end of a slot, and a side of the part, and between two holes.
//! Provenance: our own geometry (axis-to-plane and axis-to-axis distances; the flat side faces are
//! in `hole_side.rs`, the least wall to any side in `hole_wall.rs`); the limits are `min_wall` and
//! the 1.5 x D edge distance of rules.json.

use crate::brep::Brep;
use crate::cyl::{self, CylGroup};
use crate::geom::{Mesh, add, dot, len, scale, sub};
use crate::hole_notch::breaks_out;
use crate::hole_side::{EDGE_RATIO, Side, nearest_side};
use crate::hole_stack::{self, Stack};
use crate::hole_wall::{Part, Wall};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use crate::text::{f1, f2, tr};
use findings::Severity;
use std::collections::BTreeSet;

/// An arc of this angle or more (170 degrees) is the end of a slot, or a cut like it.
const HALF: f64 = 170.0 * std::f64::consts::TAU / 360.0;
/// A wall is thinner than another by more than this (mm): two ways to measure one wall differ by
/// rounding.
const SAME: f64 = 1e-3;

/// What the check found, and what it could not measure (whole sentences).
#[derive(Debug, Default)]
pub struct Edges {
    pub hits: Vec<Hit>,
    pub not_measured: Vec<String>,
}

/// The findings: one for each hole with its least wall under `min_wall`, or else a note for each of
/// its bores with a side too near; one for each end of a slot and each pair of holes with a web
/// under `min_wall`. Holes with a face in `skip` (the tubes of MACH-THIN-CYL-WALL) are left out, and
/// cuts with a face in `folds` (MACH-CLOSED-FOLD).
pub fn check(
    rules: &Rules,
    (brep, mesh): (&Brep, &Mesh),
    s: &Settings,
    skip: &[usize],
    folds: &[usize],
) -> Edges {
    let free = |g: &CylGroup, of: &[usize]| !g.faces.iter().any(|f| of.contains(f));
    let (round, arcs): (Vec<CylGroup>, Vec<CylGroup>) = cyl::groups(brep)
        .into_iter()
        .filter(|g| g.radius > 0.0 && g.depth > 0.0 && free(g, skip))
        .partition(CylGroup::is_hole);
    let bores: Vec<CylGroup> = round.into_iter().filter(|g| !breaks_out(brep, g)).collect();
    let mut part = Part::new(brep, mesh, s.min_wall);
    let mut holes = hole_stack::holes(brep, &part.next, &bores);
    let taken = faces_of(&holes);
    holes.extend(hole_stack::tapers(brep, &part.next, &taken));
    part.learn(&holes);
    let ends: Vec<CylGroup> = arcs
        .into_iter()
        .filter(|g| g.angle >= HALF && free(g, folds))
        .collect();
    let cuts = hole_stack::cuts(brep, &part.next, &ends);

    let mut out = Edges::default();
    // The wall between two holes, or two cuts, is told once.
    let mut told = faces_of(&holes);
    for h in holes.iter().chain(&cuts) {
        let found = part.beside(h, |f| !told.contains(&f));
        if h.cut {
            told.extend(&h.faces);
        }
        out.say(h, &found.rough);
        out.beside(rules, (brep, mesh), s, h, found.least);
    }
    for (i, a) in holes.iter().enumerate() {
        for b in holes.iter().skip(i + 1) {
            let found = part.between(a, b).unwrap_or_default();
            out.say(a, &found.rough);
            out.between(rules, s, (a, b), found.least);
        }
    }
    out
}

fn faces_of(holes: &[Stack]) -> BTreeSet<usize> {
    holes.iter().flat_map(|h| h.faces.iter().copied()).collect()
}

impl Edges {
    /// The finding for the least wall beside a hole or a cut: `least`, or a flat side along it.
    fn beside(
        &mut self,
        rules: &Rules,
        (brep, mesh): (&Brep, &Mesh),
        s: &Settings,
        h: &Stack,
        least: Option<Wall>,
    ) {
        let bores = h.groups.iter().filter(|_| !h.cut);
        let sides: Vec<(&CylGroup, Side)> = bores
            .filter_map(|g| Some((g, nearest_side(brep, mesh, g, s)?)))
            .collect();
        let thin = sides
            .iter()
            .filter(|(_, side)| side.web < s.min_wall - 1e-6)
            .min_by(|a, b| a.1.web.total_cmp(&b.1.web));
        let least = least.filter(|w| thin.is_none_or(|t| w.web < t.1.web - SAME));
        if let Some((w, g)) = least.zip(h.groups.first()) {
            let side = Side {
                web: w.web,
                centre: w.web + g.radius,
                face: w.face,
            };
            self.hits.push(side_hit(rules, g, side, s, h.cut));
        } else if let Some((g, side)) = thin {
            self.hits.push(side_hit(rules, g, *side, s, false));
        } else {
            let notes = sides.iter().map(|(g, x)| side_hit(rules, g, *x, s, false));
            self.hits.extend(notes);
        }
    }

    /// The finding for the least wall between two holes: `least`, or the one between two bores.
    fn between(
        &mut self,
        rules: &Rules,
        s: &Settings,
        (a, b): (&Stack, &Stack),
        least: Option<Wall>,
    ) {
        let bores = a
            .groups
            .iter()
            .flat_map(|x| b.groups.iter().map(move |y| (x, y)));
        let level = bores
            .filter_map(|(x, y)| Some((x, y, web_between(x, y)?)))
            .min_by(|x, y| x.2.total_cmp(&y.2))
            .filter(|x| x.2 < s.min_wall - 1e-6);
        let least = least.filter(|w| level.is_none_or(|x| w.web < x.2 - SAME));
        let named = a.groups.first().zip(b.groups.first());
        let least = least.zip(named).map(|(w, (x, y))| (x, y, w.web));
        if let Some((x, y, web)) = least.or(level) {
            self.hits.push(pair_hit(rules, x, y, web, s));
        }
    }

    /// Says the thinnest wall to a face that the check cannot measure to.
    fn say(&mut self, h: &Stack, rough: &[Wall]) {
        let least = rough.iter().min_by(|a, b| a.web.total_cmp(&b.web));
        if let Some((w, g)) = least.zip(h.groups.first()) {
            self.not_measured.push(tr!(
                "web.not_measured",
                d = f1(2.0 * g.radius),
                at = p3(g.centre),
                web = f2(w.web),
                face = w.face
            ));
        }
    }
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
            rule: "MACH-HOLE-EDGE",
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

fn pair_hit(rules: &Rules, a: &CylGroup, b: &CylGroup, web: f64, s: &Settings) -> Hit {
    let faces: Vec<usize> = a.faces.iter().chain(b.faces.iter()).copied().collect();
    let at = scale(add(a.centre, b.centre), 0.5);
    hit(
        rules,
        HitSpec {
            rule: "MACH-HOLE-EDGE",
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
