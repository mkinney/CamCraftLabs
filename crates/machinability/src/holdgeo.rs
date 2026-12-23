//! When each way of data/machinability/hold-ways.json suits a setup of the plan (CamCraftLabs#1084):
//! the vise pair with the smallest opening, round stock, the outline that the setup leaves for the
//! jaws, the face to sit on, and the through holes of the setups before.
//! Provenance: our own geometry; the choices that no book numbers are named in
//! docs/decisions/1084-hold-ways.md.

use crate::brep::Brep;
use crate::geom::{Mesh, V, cross, dot, unit};
use crate::holdways as ways;
use crate::outline::{Outline, outline};
use crate::plan::{self, Pair, Setup};
use crate::roundstock;
use crate::settings::Settings;
use crate::sizes::{covers, extent, narrowest, square_to, thickness};
use crate::text::{f1, tr};

/// A part up to this many grip heights tall is low: the case for step jaws. Our own number.
const LOW: f64 = 4.0;
/// One screw lets the part turn: a plate needs this many of the part's own holes.
const HOLES: usize = 2;
/// Axes within about 1 degree count as the same direction.
const ALIGN: f64 = 0.9998;

/// Round stock that the setup leaves uncut.
pub struct Round {
    stock: roundstock::Round,
    /// The axis is along the tool; else it lies square to the tool.
    pub standing: bool,
}

/// The geometry of one setup that the ways are matched against.
pub struct Facts {
    /// The part's extent along the tool direction.
    height: f64,
    /// The part's smallest size, however the part is turned.
    thickness: f64,
    /// The part's smallest width square to the tool, however the part is turned.
    across: f64,
    /// The vise pair with the smallest opening, and the part's extent along those jaws.
    pair: Option<(Pair, f64)>,
    pub round: Option<Round>,
    outline: Outline,
    /// The flat face under the whole part.
    seat: Option<usize>,
    /// Through holes along the tool that the setups before this one finished, with a face for the
    /// screw heads that this setup leaves.
    holes: usize,
}

/// The facts of the setup `p`, which comes after the setups `before`; `rest` is `p` and the setups
/// after it.
pub fn facts(
    brep: &Brep,
    mesh: &Mesh,
    (before, rest): (&[Setup], &[Setup]),
    p: &Setup,
    s: &Settings,
) -> Facts {
    let d = p.direction;
    let (u, v) = square_to(d);
    let pair = plan::narrowest_pair(brep, d, &p.faces, s.min_grip).map(|pair| {
        let along = extent(brep, unit(cross(pair.normal, d)));
        (pair, along)
    });
    Facts {
        height: extent(brep, d),
        thickness: thickness(brep, d),
        across: narrowest(brep, u, v),
        pair,
        round: round_stock(brep, p, s.min_grip),
        outline: outline(brep, mesh, d, &p.faces, s.min_grip),
        seat: plan::seat(brep, d, &p.faces, s.min_grip).filter(|f| covers(brep, *f, u, v)),
        holes: earlier_holes(brep, before, rest, p),
    }
}

/// The reason why the way that waits for `when` suits this setup, or None when it does not.
pub fn offer(when: &str, s: &Settings, f: &Facts) -> Option<String> {
    let limit = s.vise_width + 1e-6;
    let vise = f1(s.vise_width);
    let thin = f.height < s.min_grip - 1e-6;
    // The pair, when the vise opens far enough: taken as at least the width of its jaws.
    let gripped = f.pair.as_ref().filter(|(p, _)| p.gap <= limit);
    match when {
        ways::VISE_PAIR => gripped.map(|(p, along)| {
            let [a, b] = p.faces;
            let (gap, w) = (f1(p.gap), f1(*along));
            if *along <= limit {
                tr!(
                    "holdways.reason.vise",
                    a = a,
                    b = b,
                    gap = gap,
                    w = w,
                    vise = vise
                )
            } else {
                tr!(
                    "holdways.reason.vise_long",
                    a = a,
                    b = b,
                    gap = gap,
                    w = w,
                    vise = vise
                )
            }
        }),
        ways::STEP_JAWS => gripped
            .filter(|_| f.height <= LOW * s.min_grip + 1e-6)
            .map(|_| tr!("holdways.reason.step_jaws", h = f1(f.height))),
        ways::V_JAW => f
            .round
            .as_ref()
            .filter(|r| 2.0 * r.stock.radius <= limit)
            .map(|r| {
                let (d, l) = (f1(2.0 * r.stock.radius), f1(r.stock.length));
                tr!("holdways.reason.v_jaw", d = d, l = l)
            }),
        ways::CHUCK_COLLET => f.round.as_ref().map(|r| {
            let (d, l) = (f1(2.0 * r.stock.radius), f1(r.stock.length));
            if r.standing {
                tr!("holdways.reason.chuck_collet", d = d, l = l)
            } else {
                tr!("holdways.reason.chuck_side", d = d, l = l)
            }
        }),
        ways::TAPE_GLUE_VACUUM => f.seat.filter(|_| thin).map(|face| {
            let h = f1(f.height);
            tr!("holdways.reason.tape_glue_vacuum", h = h, face = face)
        }),
        ways::TOE_CLAMPS => f
            .seat
            .filter(|_| thin && f.outline.opposite)
            .map(|_| tr!("holdways.reason.toe_clamps", h = f1(f.height))),
        ways::OWN_HOLES => f
            .seat
            .filter(|_| f.holes >= HOLES)
            .map(|face| tr!("holdways.reason.own_holes", n = f.holes, face = face)),
        ways::PLATE_CLAMPS => f.seat.filter(|_| gripped.is_none()).and_then(|face| {
            // The clamps press on the top or on two edges: this setup must leave one of them.
            if f.across > limit && (f.outline.top || f.outline.opposite) {
                let w = f1(f.across);
                return Some(tr!(
                    "holdways.reason.plate_clamps",
                    face = face,
                    w = w,
                    vise = vise
                ));
            }
            // Narrow enough, but the setup cuts the near sides and leaves the far ones.
            let w = f1(f.outline.jaws.filter(|w| *w > limit)?);
            Some(tr!(
                "holdways.reason.plate_sides",
                face = face,
                w = w,
                vise = vise
            ))
        }),
        ways::SOFT_JAWS => f
            .outline
            .jaws
            .filter(|w| gripped.is_none() && !thin && *w <= limit)
            .map(|w| tr!("holdways.reason.soft_jaws", w = f1(w), vise = vise)),
        ways::STOCK_LEFT => {
            // Not beside a way that holds the part by its uncut sides.
            let held = f.pair.is_some() || f.round.is_some() || (thin && f.outline.opposite);
            let none = f.outline.cut && f.outline.jaws.is_none() && !held;
            none.then(|| tr!("holdways.reason.stock_left"))
        }
        ways::TABS_FRAME => {
            let weak = f.thickness < s.min_grip - 1e-6;
            weak.then(|| tr!("holdways.reason.tabs_frame", t = f1(f.thickness)))
        }
        _ => None,
    }
}

/// The round stock that this setup can be held by: its axis is along the tool or square to it, and
/// the setup does not cut its round face.
fn round_stock(brep: &Brep, p: &Setup, grip: f64) -> Option<Round> {
    let stock = roundstock::find(brep, grip)?;
    let along = dot(stock.axis, p.direction).abs();
    let square = !(0.02..ALIGN).contains(&along);
    let free = stock.faces.iter().all(|f| !p.faces.contains(f));
    (square && free).then_some(Round {
        standing: along > 0.5,
        stock,
    })
}

/// The through holes along the tool of `p` whose walls the setups `before` finished: there is a hole
/// to put a screw through only when an earlier setup made it. Several setups can share a wall, so
/// `p` and the setups after it (`rest`) must have nothing left to cut in it: `p` would run the tool
/// into the screw, and a hole that a later setup finishes does not go through yet. The head of the
/// screw lies on a flat face round the hole on the tool side: a hole counts only when `p` does not
/// cut that face, or the tool would meet the head.
fn earlier_holes(brep: &Brep, before: &[Setup], rest: &[Setup], p: &Setup) -> usize {
    let d = p.direction;
    if before.is_empty() {
        return 0;
    }
    let cuts = |of: &[Setup], f: &usize| of.iter().any(|p| p.faces.contains(f));
    let made = |f: &usize| cuts(before, f) && !cuts(rest, f);
    crate::cyl::groups(brep)
        .iter()
        .filter(|g| g.is_hole() && dot(unit(g.axis), d).abs() > 0.99)
        .filter(|g| g.faces.iter().all(made) && crate::holes::is_through(brep, g))
        .filter(|g| {
            let mut heads = around(brep, &g.faces, d).peekable();
            heads.peek().is_some() && heads.all(|f| !p.faces.contains(&f))
        })
        .count()
}

/// The flat faces towards the tool that share an edge with the faces of a hole.
fn around<'a>(brep: &'a Brep, hole: &'a [usize], d: V) -> impl Iterator<Item = usize> + 'a {
    brep.edges
        .iter()
        .filter(|e| e.faces.iter().any(|f| hole.contains(f)))
        .flat_map(|e| e.faces.iter().copied())
        .filter(move |f| {
            let face = brep.faces.iter().find(|x| x.id == *f);
            face.is_some_and(|x| x.kind == "plane" && dot(x.normal, d) > ALIGN)
        })
}
