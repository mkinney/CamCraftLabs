//! When each way of data/machinability/hold-ways.json suits a setup of the plan (CamCraftLabs#1084):
//! the vise pair with the smallest opening, round stock, the outline that the setup leaves for the
//! jaws, the face to sit on, and the through holes of the setups before.
//! Provenance: our own geometry; the choices that no book numbers are named in
//! docs/decisions/1084-hold-ways.md.

use crate::brep::{Brep, Face};
use crate::cyl::CylGroup;
use crate::foot::Foot;
use crate::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use crate::holdways as ways;
use crate::outline::{Outline, outline};
use crate::pair::{self, Pair};
use crate::plan::{self, Setup};
use crate::roundstock;
use crate::settings::Settings;
use crate::sizes::{across, extent, opening, square_to, thickness};
use crate::stockhold;
use crate::text::{f1, tr};

/// A part up to this many grip heights tall is low: the case for step jaws. Our own number.
const LOW: f64 = 4.0;
/// Two faces that share this much of the box round their contact share that box, in the reason.
const FULL: f64 = 0.95;
/// Lands that count together and reach over this much of the height hold the part over all of it: what
/// they leave free at the ends, such as an edge break, is no more than `pair::SMALL` of the height. Our
/// own number (docs/decisions/1202-hold-ways-tipping.md).
const REACH: f64 = 1.0 - pair::SMALL;
/// One screw lets the part turn: a plate needs this many of the part's own holes.
const HOLES: usize = 2;
/// Axes within about 1 degree count as the same direction.
const ALIGN: f64 = 0.9998;
/// Distances within this (mm) count as the same.
const TOL: f64 = 1e-3;

/// Round stock that the setup leaves uncut.
pub struct Round {
    pub(crate) stock: roundstock::Round,
    /// The axis is along the tool; else it lies square to the tool.
    pub standing: bool,
    /// The setup cuts nothing where V jaws, and where a chuck, would close on the round face.
    pub(crate) v_jaw: bool,
    chuck: bool,
}

/// The geometry of one setup that the ways are matched against.
pub struct Facts {
    /// The part's extent along the tool direction.
    height: f64,
    /// The part's smallest size, however the part is turned.
    thickness: f64,
    /// The part's smallest width square to the tool, however the part is turned.
    across: f64,
    /// The vise pair with the smallest opening, and the part's extent along those jaws. No setup
    /// after this one cuts it, nor the round stock: neither is there before it is cut.
    pair: Option<(Pair, f64)>,
    pub round: Option<Round>,
    /// The opening of the closest pair, and round stock, that a later setup may still cut.
    stock_pair: Option<f64>,
    stock_round: bool,
    /// The one answer of the stock question, for the plan's line and this advice alike
    /// (CamCraftLabs#1264): `stockhold::holds` over the same geometry.
    stock: stockhold::Stock,
    outline: Outline,
    /// The flat face under the whole part.
    seat: Option<usize>,
    /// The radius of each through hole along the tool that the setups before this one finished,
    /// with a face for the screw heads that this setup leaves.
    holes: Vec<f64>,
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
    let later: Vec<usize> = rest.iter().skip(1).flat_map(|p| p.faces.clone()).collect();
    let taken = [&p.faces[..], &later].concat();
    let cut: (&[usize], &[usize]) = (&p.faces, &later);
    let pair = pair::narrowest_pair(brep, d, cut, s.min_grip, s.vise_width).map(|pair| {
        let along = opening(brep, unit(cross(pair.normal, d)));
        (pair, along)
    });
    let pair_none = pair.is_none();
    let mut outline = outline(brep, mesh, d, cut, s.min_grip);
    // The closest two sides are the small pair that gave way: no soft jaws on a boss either.
    let held = pair.as_ref().map(|(p, _)| p);
    let low = pair::too_low(brep, d, &p.faces, s.min_grip);
    if !low && pair::gave_way(brep, d, &taken, s.min_grip, held) {
        outline.jaws = held.map(|p| p.gap);
    }
    Facts {
        height: extent(brep, d),
        thickness: thickness(brep, d),
        across: across(brep, u, v),
        pair,
        round: round_stock(brep, d, &p.faces, &taken, s.min_grip),
        stock_pair: pair::stock_gap(brep, d, cut, s.min_grip, s.vise_width),
        stock_round: round_stock(brep, d, &p.faces, &p.faces, s.min_grip).is_some(),
        stock: stockhold::holds(brep, mesh, d, cut, s.min_grip, s.vise_width, pair_none),
        outline,
        seat: plan::seat(brep, d, &p.faces, s.min_grip).filter(|id| {
            let face = brep.faces.iter().find(|f| f.id == *id);
            face.is_some_and(|f| Foot::of(brep, f, u, v).covers(brep, u, v))
        }),
        holes: earlier_holes(brep, mesh, before, rest, p),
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
            let (id, w, vise) = if *along <= limit {
                ("holdways.reason.vise", f1(*along), vise)
            } else {
                let [w, vise] = apart(*along, s.vise_width);
                ("holdways.reason.vise_long", w, vise)
            };
            let gap = f1(p.gap);
            let shared = shared(p);
            let reason = tr!(
                id,
                a = a,
                b = b,
                gap = gap,
                shared = shared,
                w = w,
                vise = vise
            );
            // The words are for a grip that reaches over little of the part (CamCraftLabs#1202): the
            // jaws touch these two faces alone, and a land far away that counts with them in the
            // choice of the pair does not steady the part. No words when the lands that count
            // together reach over the height (`REACH`), as the lands between the grooves of one side
            // do, nor when the contact of the two faces is over the fifth of the height by more than
            // a tolerance: the mesh of a round face sits a hair either side of it.
            let own = p.shared().0[1];
            if p.stretch >= REACH * f.height - TOL || own >= pair::SMALL * f.height + TOL {
                return reason;
            }
            let (h, t) = (f1(own), f1(f.height));
            tr!("holdways.reason.vise_small", reason = reason, h = h, t = t)
        }),
        ways::STEP_JAWS => gripped
            .filter(|_| f.height <= LOW * s.min_grip + 1e-6)
            .map(|_| tr!("holdways.reason.step_jaws", h = f1(f.height))),
        ways::V_JAW => f
            .round
            .as_ref()
            .filter(|r| r.v_jaw && 2.0 * r.stock.radius <= limit)
            .map(|r| {
                let (d, l) = (f1(2.0 * r.stock.radius), f1(r.stock.length));
                tr!("holdways.reason.v_jaw", d = d, l = l)
            }),
        ways::CHUCK_COLLET => f.round.as_ref().filter(|r| r.chuck).map(|r| {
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
        ways::OWN_HOLES => f.seat.filter(|_| f.holes.len() >= HOLES).map(|face| {
            let d = 2.0 * f.holes.iter().copied().fold(f64::MAX, f64::min);
            let n = f.holes.len();
            tr!("holdways.reason.own_holes", n = n, d = f1(d), face = face)
        }),
        ways::PLATE_CLAMPS => f.seat.filter(|_| gripped.is_none()).and_then(|face| {
            // The clamps press on the top or on two edges: this setup must leave one of them.
            let reason = if f.across > limit && (f.outline.top || f.outline.opposite) {
                let [w, vise] = apart(f.across, s.vise_width);
                tr!(
                    "holdways.reason.plate_clamps",
                    face = face,
                    w = w,
                    vise = vise
                )
            } else {
                // Narrow enough, but the setup cuts the near sides and leaves the far ones.
                let [w, vise] = apart(f.outline.jaws.filter(|w| *w > limit)?, s.vise_width);
                tr!(
                    "holdways.reason.plate_sides",
                    face = face,
                    w = w,
                    vise = vise
                )
            };
            // A part that stands high on a narrow foot may tip, as the words of the vise say
            // (CamCraftLabs#1202).
            if f.across < pair::SMALL * f.height + TOL {
                let (t, h) = (f1(f.height), f1(f.across));
                return Some(tr!(
                    "holdways.reason.plate_tips",
                    reason = reason,
                    t = t,
                    h = h
                ));
            }
            Some(reason)
        }),
        ways::RAW_STOCK => {
            // The one answer of the stock question, the same the plan's line asks
            // (CamCraftLabs#1264): the stock holds, and the vise opens far enough for it.
            match f.stock {
                stockhold::Stock::Holds => Some(tr!("holdways.reason.raw_stock")),
                stockhold::Stock::Wide(_) | stockhold::Stock::None => None,
            }
        }
        ways::SOFT_JAWS => f
            .outline
            .jaws
            .filter(|w| gripped.is_none() && !thin && *w <= limit)
            .map(|w| tr!("holdways.reason.soft_jaws", w = f1(w), vise = vise)),
        ways::STOCK_LEFT => {
            // Not beside a way that holds the part by the sides that this setup leaves.
            let thin = thin && f.outline.stock_opposite;
            let held = f.stock_pair.is_some() || f.stock_round || thin;
            let none = f.outline.cut && f.outline.stock_jaws.is_none() && !held;
            none.then(|| tr!("holdways.reason.stock_left"))
        }
        ways::TABS_FRAME => {
            let weak = f.thickness < s.min_grip - 1e-6;
            weak.then(|| tr!("holdways.reason.tabs_frame", t = f1(f.thickness)))
        }
        _ => None,
    }
}

/// The size that the two faces of a pair share: the box round it, and the area when that is less.
fn shared(p: &Pair) -> String {
    let ([l, h], area) = p.shared();
    let id = if area >= FULL * l * h {
        "holdways.shared.all"
    } else {
        "holdways.shared.part"
    };
    tr!(id, l = f1(l), h = f1(h), area = f1(area))
}

/// A size and the vise that it does not fit, with as many digits as it takes to tell them apart.
fn apart(size: f64, vise: f64) -> [String; 2] {
    let with = |digits: usize| [size, vise].map(|x| format!("{x:.digits$}"));
    let mut both = (1..=6).map(with);
    both.find(|[a, b]| a != b).unwrap_or_else(|| with(1))
}

/// The round stock that this setup can be held by: its axis is along the tool or square to it, the
/// part is not too low to grip, and its round face is none of the faces `taken`. A flat or a slot
/// that the setup (the faces `cut`) cuts along the round face must stop short of the jaws, or the
/// tool meets them.
pub(crate) fn round_stock(
    brep: &Brep,
    d: V,
    cut: &[usize],
    taken: &[usize],
    grip: f64,
) -> Option<Round> {
    let stock = roundstock::find(brep, grip)?;
    let along = dot(stock.axis, d).abs();
    let square = !(0.02..ALIGN).contains(&along);
    let low = pair::too_low(brep, d, cut, grip);
    if low || !square || stock.faces.iter().any(|f| taken.contains(f)) {
        return None;
    }
    let standing = along > 0.5;
    // The faces that the setup cuts and that open the round face.
    let off = |q: V| {
        let w = sub(q, stock.origin);
        len(sub(w, scale(stock.axis, dot(w, stock.axis))))
    };
    let opens =
        |f: &&Face| cut.contains(&f.id) && f.vertices.iter().any(|q| off(*q) > stock.radius - TOL);
    let open: Vec<&Face> = brep.faces.iter().filter(opens).collect();
    let low = |f: &Face, a: V| {
        f.vertices
            .iter()
            .map(|q| dot(*q, a))
            .fold(f64::MAX, f64::min)
    };
    // None of them within `grip` of the end of the part that `a` points away from.
    let end = |a: V| {
        let foot = brep
            .faces
            .iter()
            .map(|f| low(f, a))
            .fold(f64::MAX, f64::min);
        open.iter().all(|f| low(f, a) >= foot + grip - TOL)
    };
    let (v_jaw, chuck) = if standing {
        let foot = end(d);
        (foot, foot)
    } else {
        // V jaws hold a lying bar up to its middle; the chuck takes one of its ends.
        let middle = dot(stock.origin, d);
        let over = |f: &&Face| dot(f.normal, stock.axis).abs() > ALIGN || low(f, d) > middle + TOL;
        let ends = end(stock.axis) || end(scale(stock.axis, -1.0));
        (open.iter().all(over), ends)
    };
    (v_jaw || chuck).then_some(Round {
        stock,
        standing,
        v_jaw,
        chuck,
    })
}

/// Nothing of the part lies in a hole or over its ends: a screw goes in and through. Two blind holes
/// from both sides on one line are read as one hole, with the wall between them inside it.
pub(crate) fn clear(mesh: &Mesh, g: &CylGroup) -> bool {
    let axis = unit(g.axis);
    let (u, v) = square_to(axis);
    let far = len(sub(mesh.hi, mesh.lo)) + 1.0;
    let below = sub(g.centre, scale(axis, far));
    // The middle, and eight lines just inside the wall.
    let near = (0..8).map(|k| {
        let (s, c) = (f64::from(k) * std::f64::consts::FRAC_PI_4).sin_cos();
        let r = 0.8 * g.radius;
        add(below, add(scale(u, r * c), scale(v, r * s)))
    });
    std::iter::once(below)
        .chain(near)
        .all(|o| !mesh.blocked(o, axis))
}

/// The through holes along the tool of `p` whose walls the setups `before` finished: there is a hole
/// to put a screw through only when an earlier setup made it. Several setups can share a wall, so
/// `p` and the setups after it (`rest`) must have nothing left to cut in it: `p` would run the tool
/// into the screw, and a hole that a later setup finishes does not go through yet. The head of the
/// screw lies on a flat face round the hole on the tool side: a hole counts only when `p` does not
/// cut that face, or the tool would meet the head.
fn earlier_holes(
    brep: &Brep,
    mesh: &Mesh,
    before: &[Setup],
    rest: &[Setup],
    p: &Setup,
) -> Vec<f64> {
    let d = p.direction;
    if before.is_empty() {
        return Vec::new();
    }
    let cuts = |of: &[Setup], f: &usize| of.iter().any(|p| p.faces.contains(f));
    let made = |f: &usize| cuts(before, f) && !cuts(rest, f);
    crate::cyl::groups(brep)
        .iter()
        .filter(|g| g.is_hole() && dot(unit(g.axis), d).abs() > 0.99)
        .filter(|g| g.faces.iter().all(made) && crate::holes::is_through(brep, g))
        .filter(|g| clear(mesh, g))
        .filter(|g| {
            let mut heads = around(brep, &g.faces, d).peekable();
            heads.peek().is_some() && heads.all(|f| !p.faces.contains(&f))
        })
        .map(|g| g.radius)
        .collect()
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
