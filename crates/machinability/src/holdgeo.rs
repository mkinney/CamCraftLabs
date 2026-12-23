//! When each way of data/machinability/hold-ways.json suits a setup of the plan (CamCraftLabs#1084):
//! the vise pair with the smallest opening, round stock, the outline that the setup leaves for the
//! jaws, the face to sit on, and the through holes of the setups before.
//! Provenance: our own geometry; the choices that no book numbers are named in
//! docs/decisions/1084-hold-ways.md.

use crate::brep::Brep;
use crate::geom::{Mesh, V, add, cross, dot, scale, sub, unit};
use crate::holdways as ways;
use crate::plan::{self, Pair, Setup};
use crate::roundstock;
use crate::settings::Settings;
use crate::sizes::{extent, narrowest, square_to, thickness};
use crate::text::{f1, tr};

/// A part up to this many grip heights tall is low: the case for step jaws. Our own number.
const LOW: f64 = 4.0;
/// A face that leans up to 30 degrees from the tool direction is a side of the part.
const SIDE: f64 = 0.5 + 1e-6;
/// Jaws press on what faces them within about 25 degrees.
const FACING: f64 = 0.9;
/// The closing directions of the jaws that are tried, over half a turn.
const TURNS: usize = 12;
/// One screw lets the part turn: a plate needs this many of the part's own holes.
const HOLES: usize = 2;
/// Distances within this (mm) count as the same.
const TOL: f64 = 1e-3;
/// Axes within about 1 degree count as the same direction.
const ALIGN: f64 = 0.9998;

/// Round stock that the setup leaves uncut.
pub struct Round {
    stock: roundstock::Round,
    /// The axis is along the tool; else it lies square to the tool.
    pub standing: bool,
}

/// The sides of the part, as seen from outside along the plane square to the tool.
#[derive(Default)]
struct Outline {
    /// The setup cuts some of them.
    cut: bool,
    /// Two opposite sides stay uncut, of any size.
    opposite: bool,
    /// Two opposite sides stay uncut with enough area for jaws (`grip` by `grip`): how far the
    /// jaws must open for the closest two, square to those sides.
    jaws: Option<f64>,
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
    /// Through holes along the tool that a setup before this one cut.
    holes: usize,
}

/// The facts of the setup `p`, which comes after the setups `before`.
pub fn facts(brep: &Brep, mesh: &Mesh, before: &[Setup], p: &Setup, s: &Settings) -> Facts {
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
        outline: outline(brep, mesh, d, (u, v), &p.faces, s.min_grip),
        seat: plan::seat(brep, d, &p.faces, s.min_grip),
        holes: earlier_holes(brep, before, d),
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
            if f.across > limit {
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
            let none = f.outline.cut && f.outline.jaws.is_none() && f.pair.is_none();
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

/// The sides of the part square to `d`: whether the setup cuts some, and whether two opposite
/// ones stay for jaws. A side counts when nothing of the part lies in front of it, and jaws reach
/// it only when the outermost surface on that side stays (not the floor of a pocket behind it).
fn outline(brep: &Brep, mesh: &Mesh, d: V, (u, v): (V, V), cut: &[usize], grip: f64) -> Outline {
    struct Side {
        normal: V,
        middle: V,
        area: f64,
        cut: bool,
    }
    let mut sides: Vec<Side> = Vec::new();
    for t in &mesh.tris {
        let up = dot(t.n, d);
        if up.abs() > SIDE {
            continue;
        }
        let normal = unit(sub(t.n, scale(d, up)));
        let middle = scale(add(add(t.a, t.b), t.c), 1.0 / 3.0);
        if !mesh.blocked(middle, normal) {
            sides.push(Side {
                normal,
                middle,
                area: t.area,
                cut: cut.contains(&t.face),
            });
        }
    }
    // The uncut area that a jaw closing against `c` can press on, and the sum of its normals.
    let free = |c: V| -> (f64, V) {
        let (mut outer, mut inner, mut area) = (f64::MIN, f64::MIN, 0.0);
        let mut facing = [0.0; 3];
        for x in sides.iter().filter(|x| dot(x.normal, c) >= FACING) {
            let t = dot(x.middle, c);
            if x.cut {
                outer = outer.max(t);
            } else {
                inner = inner.max(t);
                area += x.area;
                facing = add(facing, scale(x.normal, x.area));
            }
        }
        if inner > outer - TOL {
            (area, facing)
        } else {
            (0.0, [0.0; 3])
        }
    };
    let mut out = Outline {
        cut: sides.iter().any(|x| x.cut),
        ..Outline::default()
    };
    for k in 0..TURNS {
        let a = std::f64::consts::PI * k as f64 / TURNS as f64;
        let c = add(scale(u, a.cos()), scale(v, a.sin()));
        let ((one, n), (other, m)) = (free(c), free(scale(c, -1.0)));
        let least = one.min(other);
        out.opposite |= least > 0.0;
        if least > 0.0 && least >= grip * grip - TOL {
            // The jaws stand square to the sides they press on, not to the direction tried.
            let open = extent(brep, unit(sub(n, m)));
            out.jaws = Some(out.jaws.map_or(open, |w| w.min(open)));
        }
    }
    out
}

/// The through holes along `d` whose walls the setups `before` cut: there is a hole to put a
/// screw through only when an earlier setup made it.
fn earlier_holes(brep: &Brep, before: &[Setup], d: V) -> usize {
    if before.is_empty() {
        return 0;
    }
    let made = |f: &usize| before.iter().any(|p| p.faces.contains(f));
    crate::cyl::groups(brep)
        .iter()
        .filter(|g| g.is_hole() && dot(unit(g.axis), d).abs() > 0.99)
        .filter(|g| g.faces.iter().all(made) && crate::holes::is_through(brep, g))
        .count()
}
