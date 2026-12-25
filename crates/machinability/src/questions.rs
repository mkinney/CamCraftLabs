//! What a STEP file cannot say (CamCraftLabs#1293): threads, fits, broken edges and a treatment after
//! the cut. The program sees only shapes that may stand for them, so it asks and never states; the
//! shop report ends with the questions. They are no findings and cost no points.
//! Provenance: our own rules and limits; the tap drills are tapdrills.rs. No fit and no thickness of
//! a coating is given, because no source for them was read.

use crate::brep::{Brep, Face};
use crate::cbore;
use crate::corners::is_concave;
use crate::cyl::{self, CylGroup};
use crate::geom::{dot, len, scale, sub, unit};
use crate::material::Material;
use crate::settings::Settings;
use crate::tapdrills;
use crate::tapped::{self, FROM_GEOMETRY, Tapped};
use crate::text::{one_or, sentences, tr};
use serde::Serialize;

/// A hole from this diameter on (mm) can hold a bearing, a bush or a shaft. Our own number.
pub(crate) const WIDE: f64 = 16.0;
/// A size within this (mm) of a step is that step. The tap drills use a wider one, for a drill cuts
/// no better than that; here 22.01 is not 22.
const EXACT: f64 = 0.002;
/// The steps of sizes that nobody gave with care: 0.1 mm, a quarter of a mm (3.25 is an ordinary
/// size), 0.01 inch and 1/64 inch. Our own choice.
const STEPS: [f64; 4] = [0.1, 0.25, 0.254, 25.4 / 64.0];
/// An outside edge is sharp when its two faces turn by more than this cosine says: 60 degrees, so
/// that the two edges of a 45 degree chamfer are not. Our own number.
const SHARP: f64 = 0.5;
/// An edge shorter than this (mm) is not looked at (as in harden.rs).
const MIN_EDGE: f64 = 0.5;
/// The groups of the materials that are no metal.
const NO_METAL: [&str; 3] = ["plastic", "wood", "composite"];

/// One question for the person who drew the part.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Question {
    pub id: String,
    pub text: String,
}

fn question(id: &str, text: String) -> Question {
    let id = id.to_string();
    Question { id, text }
}

/// The questions about the part, in the order that the report gives them: at most one of a kind.
pub fn ask(
    brep: &Brep,
    s: &Settings,
    tapped: &[Tapped],
    (material, m): (&str, &Material),
) -> Result<Vec<Question>, String> {
    let holes = cyl::groups(brep);
    let holes: Vec<&CylGroup> = holes.iter().filter(|g| g.is_hole()).collect();
    let screws = cbore::screw_bores(brep)?;
    let mut out = Vec::new();
    let threads = threads(brep, s, tapped, &screws);
    let fits = fits(&holes, tapped, &screws);
    let named = !s.threads.is_empty() || tapped.iter().any(|t| t.confirmed);
    let matters = threads.is_some() || fits.is_some() || named;
    out.extend(threads.map(|t| question("threads", t)));
    out.extend(fits.map(|t| question("fits", t)));
    if brep.edges.iter().any(|e| {
        let long = len(sub(e.b, e.a)) >= MIN_EDGE || !e.line;
        let two = e.faces.first().zip(e.faces.get(1));
        let two = two.and_then(|(a, b)| brep.faces.get(*a).zip(brep.faces.get(*b)));
        long && two.is_some_and(|(a, b)| sharp(a, b, e.mid))
    }) {
        out.push(question("edges", tr!("shop.ask.edges")));
    }
    if matters && !NO_METAL.contains(&m.group.as_str()) {
        let text = if material.starts_with("aluminum") {
            tr!("shop.ask.treated.aluminium")
        } else {
            tr!("shop.ask.treated.metal")
        };
        out.push(question("treatment", text));
    }
    Ok(out)
}

/// The holes of tap drill size that nobody has named as threads yet.
fn threads(brep: &Brep, s: &Settings, tapped: &[Tapped], screws: &[usize]) -> Option<String> {
    let named: Vec<String> = s.threads.iter().map(|t| tapped::key(&t.spec)).collect();
    let open = tapped.iter().filter(|t| {
        t.from == FROM_GEOMETRY && !t.confirmed && !named.contains(&tapped::key(&t.thread))
    });
    let (mut list, mut chamfered) = (Vec::new(), true);
    for t in open {
        // A hole under a screw head lets the screw through.
        let free = |h: &&tapped::TapHole| !h.faces.iter().any(|f| screws.contains(f));
        let holes: Vec<&tapped::TapHole> = t.holes.iter().filter(free).collect();
        if holes.is_empty() {
            continue;
        }
        let mut sizes: Vec<String> = holes.iter().map(|h| size(h.diameter)).collect();
        sizes.dedup();
        chamfered &= holes.iter().all(|h| has_chamfer(brep, h));
        list.push(tr!(
            "shop.ask.thread",
            thread = t.thread,
            d = sizes.join("/"),
            holes = count(holes.len())
        ));
    }
    if list.is_empty() {
        return None;
    }
    let ask = tr!("shop.ask.threads", list = list.join("; "));
    let chamfer = if chamfered {
        String::new()
    } else {
        tr!("shop.ask.chamfer")
    };
    Some(sentences(&[ask, chamfer]))
}

/// The holes that something may sit in: a size that no drill has, or a wide hole. A tap drill size is
/// only a guess (22 mm is one for M24 x 2, but a bearing may sit there), so it is asked
/// about here as well until its thread is confirmed.
fn fits(holes: &[&CylGroup], tapped: &[Tapped], screws: &[usize]) -> Option<String> {
    let threaded = |f: &usize| {
        let mut all = tapped.iter().filter(|t| t.confirmed).flat_map(|t| &t.holes);
        all.any(|h| h.faces.contains(f))
    };
    let mut sizes: Vec<(String, usize)> = Vec::new();
    for g in holes {
        let d = 2.0 * g.radius;
        let known = g.faces.iter().any(|f| threaded(f) || screws.contains(f));
        if known || !(d >= WIDE - EXACT || is_exact(d)) {
            continue;
        }
        let name = size(d);
        match sizes.iter_mut().find(|(s, _)| *s == name) {
            Some((_, n)) => *n += 1,
            None => sizes.push((name, 1)),
        }
    }
    let list: Vec<String> = sizes
        .iter()
        .map(|(d, n)| tr!("shop.ask.hole", d = d, holes = count(*n)))
        .collect();
    (!list.is_empty()).then(|| tr!("shop.ask.fits", list = list.join("; ")))
}

/// Somebody gave this size with care: it lies on no step and is no drill.
fn is_exact(d: f64) -> bool {
    let on = |step: f64| (d - (d / step).round() * step).abs() < EXACT;
    let drill = tapdrills::sizes().iter().any(|x| (d - x).abs() < EXACT);
    !drill && !STEPS.into_iter().any(on)
}

/// A diameter with up to three decimals: `22`, `4.2`, `22.007`.
fn size(d: f64) -> String {
    let s = format!("{d:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn count(n: usize) -> String {
    tr!(one_or(n, "tapped.holes.one", "tapped.holes.other"), n = n)
}

/// A cone beside the wall opens the mouth of the hole. The point of the drill is a cone too, but it
/// is no wider than the hole.
fn has_chamfer(brep: &Brep, h: &tapped::TapHole) -> bool {
    let next = brep
        .edges
        .iter()
        .filter(|e| e.faces.iter().any(|f| h.faces.contains(f)));
    let mut next = next
        .flat_map(|e| &e.faces)
        .filter_map(|f| brep.faces.get(*f));
    next.any(|f| {
        let Some(axis) = f.axis.filter(|_| f.kind == "cone").map(unit) else {
            return false;
        };
        f.vertices.iter().any(|v| {
            let w = sub(*v, h.at);
            2.0 * len(sub(w, scale(axis, dot(w, axis)))) > h.diameter + EXACT
        })
    })
}

/// A sharp outside edge between two flat faces, or round the flat end of a round one. The mouth of a
/// hole is not looked at.
fn sharp(a: &Face, b: &Face, mid: [f64; 3]) -> bool {
    let (flat, other) = if a.kind == "plane" { (a, b) } else { (b, a) };
    if flat.kind != "plane" {
        return false;
    }
    if other.kind == "plane" {
        return dot(unit(a.normal), unit(b.normal)) < SHARP && !is_concave(a, b, mid);
    }
    let end = |x| dot(unit(x), unit(flat.normal)).abs() > 1.0 - SHARP;
    other.kind == "cylinder"
        && other.concave == Some(false)
        && other.axis.is_some_and(end)
        && !is_concave(flat, other, mid)
}
