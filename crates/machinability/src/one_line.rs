//! Two bores on one line that are cut from two sides (CamCraftLabs#1294): the part is clamped again
//! between them, so they can end up out of line.
//! Provenance: our own geometry; boring both from one side is general shop practice. The text gives
//! no size of the error, because it depends on the clamping.

use crate::brep::Brep;
use crate::cyl::{self, CylGroup};
use crate::drill_first::clear;
use crate::geom::{Mesh, V, add, dot, len, scale, sub, unit};
use crate::plan::{Setup, faces_text, range};
use crate::questions::WIDE;
use crate::settings::Settings;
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
    mesh: &Mesh,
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
                // `clear` looks a little inside the wall, so the widths are compared as well.
                let through = |far: &CylGroup, near: &CylGroup, d: V| {
                    far.radius <= near.radius + LINE && clear(mesh, far, d)
                };
                let side = if through(a, b, d) {
                    Some(&p.side)
                } else {
                    through(b, a, q.direction).then_some(&q.side)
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

fn on_line(a: &CylGroup, b: &CylGroup) -> bool {
    let axis = unit(a.axis);
    let w = sub(b.centre, a.centre);
    len(sub(w, scale(axis, dot(w, axis)))) < LINE
}
