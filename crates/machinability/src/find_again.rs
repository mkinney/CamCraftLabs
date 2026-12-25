//! How to find the part again after it is turned over (CamCraftLabs#1292): the two through holes of
//! an earlier setup that are farthest apart, for a round and a relieved pin; without them, the same
//! two edges as before.
//! Provenance: our own geometry; the one number of the text is measured on the part. A relieved
//! (diamond) pin locates in one direction only, so that the part does not bind on the pins: Carr
//! Lane, "Types of Locating Pins" (web page, read 2026-12-25). It gives no fit, so the text gives
//! none.

use crate::brep::{Brep, Face};
use crate::cyl;
use crate::geom::{Mesh, V, cross, dot, len, scale, sub, unit};
use crate::holdgeo::clear;
use crate::hole_cross::MAX_DRILL;
use crate::holes::is_through;
use crate::plan::{Setup, all_vertices, planes};
use crate::settings::Settings;
use crate::sizes::square_to;
use crate::small_setup::{only_chamfers, turned};
use crate::tapped;
use crate::text::{f1, tr};

/// Axes within about 1 degree count as the same direction (as in holdgeo.rs).
const ALIGN: f64 = 0.9998;
/// Two holes nearer than this share of the part's length do not steady it. Our own number.
const APART: f64 = 0.5;

/// The hint for the first setup of `rest`, when a setup of `before` cut the part from the other
/// side.
pub(crate) fn text(
    brep: &Brep,
    mesh: &Mesh,
    (before, rest): (&[Setup], &[Setup]),
    s: &Settings,
) -> Option<String> {
    let p = rest.first()?;
    let d = p.direction;
    let over = before.iter().any(|q| dot(q.direction, d) < -ALIGN);
    // For a setup with only chamfers, `small_setup` says how to save it.
    if !over || !turned(s) || p.faces.is_empty() || only_chamfers(brep, p, s) {
        return None;
    }
    if let Some(([a, b], apart)) = holes(brep, mesh, (before, rest), s) {
        return Some(tr!("hints.find_pins", a = a, b = b, apart = f1(apart)));
    }
    let [a, b] = edges(brep, d, rest)?;
    Some(tr!("hints.find_edges", a = a, b = b))
}

/// The walls of the two holes that are farthest apart, and their distance.
fn holes(
    brep: &Brep,
    mesh: &Mesh,
    (before, rest): (&[Setup], &[Setup]),
    s: &Settings,
) -> Option<([usize; 2], f64)> {
    let d = rest.first()?.direction;
    // No pin goes into a thread, and a tap drill hole probably gets one.
    let taps = tapped::find(brep, s).unwrap_or_default();
    let taps = taps.iter().flat_map(|t| t.holes.iter());
    let taps: Vec<usize> = taps.flat_map(|h| h.faces.clone()).collect();
    let cuts = |of: &[Setup], f: &usize| of.iter().any(|p| p.faces.contains(f));
    let made = |f: &usize| cuts(before, f) && !cuts(rest, f) && !taps.contains(f);
    let mut all = cyl::groups(brep);
    all.retain(|g| {
        g.is_hole()
            && 2.0 * g.radius <= MAX_DRILL
            && dot(unit(g.axis), d).abs() > ALIGN
            && g.faces.iter().all(made)
            && is_through(brep, g)
            && clear(mesh, g)
    });
    let flat = |v: V| sub(v, scale(d, dot(v, d)));
    let mut best: Option<([usize; 2], f64)> = None;
    for (i, g) in all.iter().enumerate() {
        for h in all.iter().skip(i + 1) {
            let apart = len(flat(sub(g.centre, h.centre)));
            // Of equal distances the first pair: the rounding of a turned part does not count.
            if best.is_none_or(|(_, b)| apart > b + 1e-6)
                && let (Some(a), Some(b)) = (g.faces.first(), h.faces.first())
            {
                best = Some(([*a, *b], apart));
            }
        }
    }
    best.filter(|(_, apart)| *apart >= APART * long(brep, d) - 1e-6)
}

/// The part's longest size square to `d`, along its own sides.
fn long(brep: &Brep, d: V) -> f64 {
    let own = brep.frame().filter(|f| dot(*f, d).abs() < 0.1);
    let u = own.map_or(square_to(d).0, |f| unit(sub(f, scale(d, dot(f, d)))));
    let size = |a: V| {
        let all = all_vertices(brep).map(|v| dot(*v, a));
        let (lo, hi) = all.fold((f64::MAX, f64::MIN), |(l, h), t| (l.min(t), h.max(t)));
        hi - lo
    };
    size(u).max(size(cross(d, u)))
}

/// The two largest sides of the block that lie square to each other and that no setup of `rest`
/// cuts.
fn edges(brep: &Brep, d: V, rest: &[Setup]) -> Option<[usize; 2]> {
    let stock = brep.stock_faces();
    let cut = |f: &Face| rest.iter().any(|p| p.faces.contains(&f.id));
    let mut sides: Vec<&Face> = planes(brep)
        .filter(|f| dot(f.normal, d).abs() < 0.02 && !cut(f))
        .filter(|f| stock.get(f.id) == Some(&true))
        .collect();
    // Equal areas keep the order of the faces, also when a turned part has rounding errors.
    let size = |f: &Face| (f.area * 1e3).round();
    sides.sort_by(|a, b| size(b).total_cmp(&size(a)));
    let a = sides.first()?;
    let square = |b: &&&Face| dot(a.normal, b.normal).abs() < 0.02;
    let b = sides.iter().find(square)?;
    Some([a.id.min(b.id), a.id.max(b.id)])
}
