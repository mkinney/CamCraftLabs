//! Two bores on one line that are cut from two sides (CamCraftLabs#1294): the part is clamped again
//! between them, so they can end up out of line.
//! Provenance: our own geometry; boring both from one side is general shop practice. The text gives
//! no size of the error, because it depends on the clamping.

use crate::brep::{Brep, Face};
use crate::cyl::{self, CylGroup};
use crate::geom::{V, add, dot, len, scale, sub, unit};
use crate::plan::{Setup, faces_text, range};
use crate::questions::WIDE;
use crate::settings::Settings;
use crate::sizes::square_to;
use crate::small_setup::turned;
use crate::text::{sentences, tr};

/// Axes within about 1 degree count as the same direction (as in holdgeo.rs).
const ALIGN: f64 = 0.9998;
/// Two axes nearer than this (mm) were drawn on one line.
const LINE: f64 = 0.01;

/// The hint for the first setup of `rest`, when it cuts a bore on the line of one that a setup of
/// `before` cut from the opposite side. Only bores that can hold a bearing or a shaft count: the head
/// of a screw needs no such care.
pub(crate) fn text(
    brep: &Brep,
    (before, rest): (&[Setup], &[Setup]),
    s: &Settings,
) -> Option<String> {
    let p = rest.first()?;
    let d = p.direction;
    if !turned(s) {
        return None;
    }
    let all = bores(brep, d);
    let only = |b: &CylGroup, own: &Setup| {
        let cuts = |q: &&Setup| q.faces.iter().any(|f| b.faces.contains(f));
        let mut by = before.iter().chain(rest).filter(cuts);
        by.next().is_some_and(|q| std::ptr::eq(q, own)) && by.next().is_none()
    };
    for q in before.iter().filter(|q| dot(q.direction, d) < -ALIGN) {
        for a in all.iter().filter(|b| only(b, q)) {
            if let Some(b) = all.iter().find(|b| only(b, p) && on_line(a, b)) {
                let mut faces = [&a.faces[..], &b.faces[..]].concat();
                faces.sort_unstable();
                let side = if reached(brep, a, d) {
                    Some(&p.side)
                } else {
                    reached(brep, b, q.direction).then_some(&q.side)
                };
                let way = match side {
                    Some(side) => tr!("again.one_line_same", side = side),
                    None => tr!("again.one_line_design"),
                };
                let what = tr!("again.one_line", faces = faces_text(&faces));
                return Some(sentences(&[what, way]));
            }
        }
    }
    None
}

/// The wide bores along `d`, each stretch of a line on its own: `cyl` joins two of one size. It also
/// joins the round ends of two pockets, one on each side, so each stretch must go round by itself.
fn bores(brep: &Brep, d: V) -> Vec<CylGroup> {
    let mut out: Vec<CylGroup> = Vec::new();
    let wide = |g: &CylGroup| {
        g.is_hole() && 2.0 * g.radius >= WIDE - 1e-6 && dot(unit(g.axis), d).abs() > ALIGN
    };
    for g in cyl::groups(brep).into_iter().filter(wide) {
        let ends = |f: &usize| brep.faces.get(*f).map(|x| (range(x, g.axis), *f));
        let mut faces: Vec<((f64, f64), usize)> = g.faces.iter().filter_map(ends).collect();
        faces.sort_by(|a, b| a.0.0.total_cmp(&b.0.0));
        let mut stretches: Vec<((f64, f64), Vec<usize>)> = Vec::new();
        for ((lo, hi), f) in faces {
            match stretches.last_mut().filter(|(on, _)| lo < on.1 + LINE) {
                Some((on, own)) => {
                    on.1 = on.1.max(hi);
                    own.push(f);
                }
                None => stretches.push(((lo, hi), vec![f])),
            }
        }
        out.extend(stretches.into_iter().map(|((lo, hi), faces)| {
            let middle = (lo + hi) / 2.0 - dot(g.centre, g.axis);
            let own = faces.iter().filter_map(|f| brep.faces.get(*f));
            let area: f64 = own.map(|f| f.area).sum();
            CylGroup {
                angle: area / (g.radius * (hi - lo)),
                faces,
                depth: hi - lo,
                centre: add(g.centre, scale(g.axis, middle)),
                ..g.clone()
            }
        }));
    }
    out.retain(CylGroup::is_hole);
    out
}

/// A tool as wide as the bore `g` gets to it from the side `d`: nothing of the part there is nearer
/// to the axis than the wall of the bore. A shoulder between two bores is cut away by such a tool,
/// also one that is only a little narrower.
fn reached(brep: &Brep, g: &CylGroup, d: V) -> bool {
    let axis = unit(g.axis);
    let axis = scale(axis, dot(axis, d).signum());
    let end = dot(g.centre, axis) + g.depth / 2.0;
    let (u, w) = square_to(axis);
    let flat = |v: V| {
        let v = sub(v, g.centre);
        [dot(v, u), dot(v, w)]
    };
    let of = |f: &Face, above: f64| -> f64 {
        let corners = f.triangles.iter().filter_map(|t| {
            let at = |k: usize| f.vertices.get(t[k]).copied();
            Some([at(0)?, at(1)?, at(2)?])
        });
        let there = corners.filter(|t| t.iter().any(|v| dot(*v, axis) > above));
        there.map(|t| nearest(t.map(flat))).fold(f64::MAX, f64::min)
    };
    // The mesh of a round wall runs a little inside it, so the wall of the bore is measured as well.
    let own = g.faces.iter().filter_map(|f| brep.faces.get(*f));
    let wall = own.map(|f| of(f, f64::MIN)).fold(g.radius, f64::min);
    let tip = |f: &Face| {
        let there = f.vertices.iter().filter(|v| dot(**v, axis) > end + LINE);
        let from_axis = there.map(|v| flat(*v)).map(|[x, y]| x.hypot(y));
        from_axis.fold(f64::MAX, f64::min)
    };
    let mut others = brep.faces.iter().filter(|f| !g.faces.contains(&f.id));
    others.all(|f| tip(f) >= g.radius - LINE && of(f, end + LINE) >= wall - LINE)
}

/// The distance from the origin to a triangle in the plane.
fn nearest(t: [[f64; 2]; 3]) -> f64 {
    let sides = [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])];
    let turn = sides.map(|(a, b)| a[0] * b[1] - a[1] * b[0]);
    if turn.iter().all(|x| *x > 0.0) || turn.iter().all(|x| *x < 0.0) {
        return 0.0;
    }
    let to = |(a, b): ([f64; 2], [f64; 2])| {
        let (x, y) = (b[0] - a[0], b[1] - a[1]);
        let long = x * x + y * y;
        let along = if long > 0.0 {
            (-(a[0] * x + a[1] * y) / long).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (a[0] + along * x).hypot(a[1] + along * y)
    };
    sides.map(to).into_iter().fold(f64::MAX, f64::min)
}

fn on_line(a: &CylGroup, b: &CylGroup) -> bool {
    let axis = unit(a.axis);
    let w = sub(b.centre, a.centre);
    len(sub(w, scale(axis, dot(w, axis)))) < LINE
}
