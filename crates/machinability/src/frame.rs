//! The part's own horizontal frame and the faces of its stock block (CamCraftLabs#1212): the
//! rating is measured along the part's own sides, so it does not depend on how the part is turned
//! about the vertical axis of its setup.
//! Provenance: our own geometry on the B-rep faces; see docs/decisions/1212-part-frame.md.

use crate::brep::{Brep, Face};
use crate::drafts::MAX_DEG;
use crate::geom::{V, dot};
use crate::overlap::{Overlap, overlap};
use crate::settings::default_grip;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

/// Normals within about 0.8 degrees of vertical count as vertical, as the old axis check.
const STOCK_ALIGN: f64 = 0.9999;
/// A side of the stock block along the part's own frame: the normal within about 0.08 degrees
/// of the part's own horizontal direction. Tighter than [`STOCK_ALIGN`] on purpose: a wall
/// drafted at the smallest stock angle (0.5 degrees) is a wall the tool's side cuts, not a face
/// of the block, so it must not count as one. A face square to the part's own sides is within a
/// rounding error of 1.0, far above this.
const SIDE_ALIGN: f64 = 0.999999;
/// Positions within this (mm) count as the same, as the old box check.
const STOCK_TOL: f64 = 1e-3;
/// Two shares of wall area closer than this (relative) are equal: rounding must not choose.
const SAME_AREA: f64 = 1e-6;

/// A wall of the part: its direction in plan (radians) and its area.
type Side = (f64, f64);

fn side(f: &Face) -> Side {
    (f.normal[1].atan2(f.normal[0]), f.area)
}

/// The angle folded to within 45 degrees of zero: a direction and its square count as the same,
/// as the sides of a block do.
pub(crate) fn fold(a: f64) -> f64 {
    let r = a.rem_euclid(FRAC_PI_2);
    if r > FRAC_PI_4 { r - FRAC_PI_2 } else { r }
}

/// The angle between two directions in plan, at most 180 degrees (in radians).
fn between(a: f64, b: f64) -> f64 {
    let r = (a - b).rem_euclid(TAU);
    r.min(TAU - r)
}

/// How well a direction fits the walls, the best last.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
enum Fit {
    /// A wall lies along it.
    Wall,
    /// The walls lie the same on both sides of it: the axis of a taper.
    Middle,
    /// Two walls that face apart or are square to each other lie along it, as the sides of a block.
    Block,
}

/// The sides within the alignment of a stock side round one direction.
struct Cluster {
    area: f64,
    /// Their mean direction, folded.
    theta: f64,
    fit: Fit,
}

/// The cluster round `phi`. The window lies round the side itself: no fixed edge can split it.
fn cluster(sides: &[Side], phi: f64) -> Cluster {
    let window = SIDE_ALIGN.acos();
    let (mut sum, mut area) = (0.0, 0.0);
    // Which of the four sides of a block along `phi` have a wall.
    let mut there = [false; 4];
    for (p, a) in sides {
        let d = fold(p - phi);
        if d.abs() <= window {
            sum += a * d;
            area += a;
            for (k, side) in there.iter_mut().enumerate() {
                *side |= between(*p, phi + k as f64 * FRAC_PI_2) < FRAC_PI_4;
            }
        }
    }
    let fit = if there.iter().filter(|side| **side).count() > 1 {
        Fit::Block
    } else {
        Fit::Wall
    };
    let mean = if area > 0.0 { sum / area } else { 0.0 };
    Cluster {
        area,
        theta: fold(phi + mean),
        fit,
    }
}

/// True when each side has its mirror image, across `theta` or square to it, among the sides.
fn is_middle(sides: &[Side], theta: f64) -> bool {
    let window = 2.0 * SIDE_ALIGN.acos();
    [0.0, PI].iter().any(|turn| {
        sides.iter().all(|(p, _)| {
            let image = 2.0 * theta + turn - p;
            sides.iter().any(|(q, _)| between(*q, image) <= window)
        })
    })
}

/// The directions midway between two sides that would face apart if they did not lean, each by at
/// most the 45 degrees a direction can lean and still be its own square: a taper with round ends
/// has no wall along its own axis, and the sides of a kite lean further than a draft
/// (CamCraftLabs#1255). Past 90 degrees from facing apart, two sides face the same way rather
/// than apart and have no midway between them. The midway is the bisector of the two sides, as a
/// line turned to within 90 degrees of the X axis of the file: [`fold`] would turn a kite past 45
/// degrees a quarter away from its axis, and [`is_middle`] would then look for the wrong mirror.
fn midways(sides: &[Side]) -> Vec<f64> {
    let most = FRAC_PI_2;
    let mut out = Vec::new();
    for (i, (p, _)) in sides.iter().enumerate() {
        for (q, _) in &sides[i + 1..] {
            if between(*p, q + PI) <= most {
                let m = ((p + q) / 2.0).rem_euclid(PI);
                out.push(if m > FRAC_PI_2 { m - PI } else { m });
            }
        }
    }
    out
}

/// The direction that fits `sides` best ([`Fit`]); of those, the one with the most area. Of equal
/// ones, the one with the most area of `all` walls, then the one nearest to the axes of the file.
fn dominant(sides: &[Side], all: &[Side]) -> Option<f64> {
    let mut found: Vec<Cluster> = sides.iter().map(|(phi, _)| cluster(sides, *phi)).collect();
    if found.iter().all(|c| c.fit < Fit::Block) {
        found.extend(midways(sides).into_iter().map(|theta| Cluster {
            area: 0.0,
            theta,
            fit: Fit::Wall,
        }));
        for c in found.iter_mut().filter(|c| is_middle(sides, c.theta)) {
            c.fit = Fit::Middle;
        }
    }
    let mut best: Option<(Fit, [f64; 3])> = None;
    for c in found {
        let rank = [c.area, cluster(all, c.theta).area, c.theta];
        if best.is_none_or(|(fit, b)| c.fit > fit || (c.fit == fit && before(rank, b))) {
            best = Some((c.fit, rank));
        }
    }
    best.map(|(_, [_, _, theta])| theta)
}

/// What `a` and `b`, two parallel walls, have opposite each other, when a vise can close on it: at
/// least the default least grip long and high.
fn shared(a: &Face, b: &Face) -> Option<Overlap> {
    let both = facing(a, b);
    let grips = |range: [f64; 2]| long(range) >= default_grip() - STOCK_TOL;
    (grips(both.along) && grips(both.up)).then_some(both)
}

/// What `a` and `b`, two parallel walls, have opposite each other, however small.
fn facing(a: &Face, b: &Face) -> Overlap {
    let (s, c) = a.normal[1].atan2(a.normal[0]).sin_cos();
    overlap(a, b, ([-s, c, 0.0], [0.0, 0.0, 1.0]), 0.0)
}

fn long([lo, hi]: [f64; 2]) -> f64 {
    hi - lo
}

/// The area of [`shared`], 0 when there is none.
fn opposite(a: &Face, b: &Face) -> f64 {
    shared(a, b).map_or(0.0, |both| both.area)
}

/// The area of the box round what two walls have opposite each other, 0 when it is shorter than the
/// default least grip, or lower than it and than both walls: the walls of a thin plate are all low,
/// and still compare by their length.
fn boxed(a: &Face, b: &Face) -> f64 {
    let both = facing(a, b);
    let high = |f: &Face| long(facing(f, f).up);
    let least = default_grip().min(high(a)).min(high(b));
    let grips =
        long(both.along) >= default_grip() - STOCK_TOL && long(both.up) >= least - STOCK_TOL;
    if grips {
        long(both.along) * long(both.up)
    } else {
        0.0
    }
}

/// The direction along the two sides that have the most area opposite each other, of the walls
/// `outer` that bound the part: the two that a vise would close on. A side may be in several faces;
/// they lie in one plane, because it bounds the part. Equal areas are decided as in [`dominant`].
/// None when no two walls lie opposite each other far enough to grip.
fn gripped(outer: &[&Face], all: &[Side]) -> Option<f64> {
    let window = SIDE_ALIGN.acos();
    let sides: Vec<Side> = outer.iter().copied().map(side).collect();
    let mut pairs: Vec<(f64, f64)> = Vec::new();
    for (i, a) in outer.iter().enumerate() {
        for (j, b) in outer.iter().enumerate().skip(i + 1) {
            if between(sides[i].0, sides[j].0 + PI) <= window {
                pairs.push((sides[i].0, opposite(a, b)));
            }
        }
    }
    let mut best: Option<[f64; 4]> = None;
    for (phi, _) in pairs.iter().filter(|(_, area)| *area > 0.0) {
        let along = |p: f64| between(p, *phi) <= window || between(p, phi + PI) <= window;
        let shared = pairs.iter().filter(|(p, _)| along(*p)).map(|(_, a)| a);
        let c = cluster(&sides, *phi);
        let rank = [shared.sum(), c.area, cluster(all, c.theta).area, c.theta];
        if best.is_none_or(|b| before(rank, b)) {
            best = Some(rank);
        }
    }
    best.map(|[.., theta]| theta)
}

/// The two walls of a block direction that face each other are as good as those of the frame when
/// they share at least this part of the area. The short sides of a plate with large corner cuts
/// have 0.94 of it, the cuts of a plate with clear sides less than half (CamCraftLabs#1255).
const PAIR_SHARE: f64 = 0.75;
/// With no two walls that face apart, the walls together must have at least this part of the area of
/// those along the frame. The legs of a gusset have it up to a cut of a third of the leg;
/// two cuts beside each other on a plate have at most 0.54 of it (CamCraftLabs#1255).
const LEG_SHARE: f64 = 0.7;

/// The outer walls along the four sides of a block in one direction, as areas of the box round
/// each wall: a hole in a wall takes nothing away.
struct Block {
    /// How many of the four sides have a wall.
    sides: usize,
    /// All the walls together, however small.
    total: f64,
    /// The most that two sides have opposite each other, long enough for a vise.
    pair: f64,
    /// Two sides face apart, each long enough for a vise, but lie past each other, as the corner
    /// cuts of a long plate do.
    past: bool,
}

impl Block {
    fn along(outer: &[&Face], phi: f64) -> Block {
        let window = SIDE_ALIGN.acos();
        let mut walls: [Vec<&Face>; 4] = Default::default();
        for f in outer {
            for (k, there) in walls.iter_mut().enumerate() {
                if between(side(f).0, phi + k as f64 * FRAC_PI_2) <= window {
                    there.push(f);
                }
            }
        }
        // A wall has all of itself opposite itself.
        let whole = |f: &&Face| {
            let all = facing(f, f);
            long(all.along) * long(all.up)
        };
        // A side may be in several faces, as in `gripped`: a slot must not make it look small.
        let pairs = [0, 1].map(|k| {
            let other = &walls[k + 2];
            let shared = |a: &&Face| other.iter().map(|b| boxed(a, b)).sum::<f64>();
            walls[k].iter().map(shared).sum::<f64>()
        });
        let grips = |k: usize| walls[k].iter().any(|f| boxed(f, f) > 0.0);
        Block {
            sides: walls.iter().filter(|w| !w.is_empty()).count(),
            total: walls.iter().flatten().map(whole).sum(),
            pair: pairs[0].max(pairs[1]),
            past: (0..2).any(|k| pairs[k] <= 0.0 && grips(k) && grips(k + 2)),
        }
    }

    /// A hole square to a wall of this block is as square to the part as one along `held`.
    fn as_good_as(&self, held: &Block) -> bool {
        self.sides > 1
            && if self.pair > 0.0 {
                self.pair >= PAIR_SHARE * held.pair
            } else {
                !self.past && self.total >= LEG_SHARE * held.total
            }
    }
}

/// `a` comes before `b`: the first area that differs is larger, or the angle, the last, is smaller.
fn before<const N: usize>(a: [f64; N], b: [f64; N]) -> bool {
    let same = |x: f64, y: f64| (x - y).abs() <= SAME_AREA * x.max(y);
    match (0..N - 1).find(|k| !same(a[*k], b[*k])) {
        Some(k) => a[k] > b[k],
        None => a[N - 1].abs() < b[N - 1].abs(),
    }
}

/// `d` seen in `frame` (from [`Brep::frame`]); `d` itself for a part with no frame.
pub(crate) fn seen(frame: Option<V>, d: V) -> V {
    match frame {
        Some([c, s, _]) => [c * d[0] + s * d[1], c * d[1] - s * d[0], d[2]],
        None => d,
    }
}

impl Brep {
    /// The part's own horizontal direction, within 45 degrees of the X axis of the file (90 for the
    /// axis of a taper or a kite), from the flat walls that bound the part: along the two sides with the most area opposite each other,
    /// where a vise closes; else along two walls that face apart or are square to each other, else
    /// the axis of a taper, else along the largest wall; of equal fits, the one with the most area.
    /// So one slanted side does not turn the frame, however long it is, and neither do the two sides
    /// of a 90 degree point, two sides that lie past each other, or a small chamfer. The walls
    /// inside the part (pockets, windows) do not count: the stock lies along the outside. A part
    /// with no flat outer wall takes all its flat walls, and one with none its sloped faces. None
    /// when no flat face has a direction in plan. This looks at the whole part: a check finds it
    /// once, not once for each face or sample.
    pub fn frame(&self) -> Option<V> {
        let upright = MAX_DEG.to_radians().sin();
        let sloped = |f: &&Face| f.kind == "plane" && f.normal[2].abs() <= STOCK_ALIGN;
        let wall = |f: &&Face| sloped(f) && f.normal[2].abs() <= upright;
        let walls: Vec<Side> = self.faces.iter().filter(wall).map(side).collect();
        let outer = self.faces.iter().filter(wall).filter(|f| self.bounds(f));
        let outer: Vec<&Face> = outer.collect();
        let sides: Vec<Side> = outer.iter().copied().map(side).collect();
        let theta = gripped(&outer, &walls)
            .or_else(|| dominant(&sides, &walls))
            .or_else(|| dominant(&walls, &walls))
            .or_else(|| {
                let all: Vec<Side> = self.faces.iter().filter(sloped).map(side).collect();
                dominant(&all, &all)
            })?;
        Some([theta.cos(), theta.sin(), 0.0])
    }

    /// The outward normals, in the directions of the file, of the upright outer walls that a hole
    /// can be square to and so be square to the part itself (CamCraftLabs#1255): the walls of a
    /// block direction as good as the one of [`Brep::frame`], such as the legs of a gusset that is
    /// held on its long side, or another pair of flats of a hexagon. A corner cut is not one: a
    /// hole square to it needs the part tilted.
    pub fn square_walls(&self) -> Vec<V> {
        let Some([c, s, _]) = self.frame() else {
            return Vec::new();
        };
        let leaning = |f: &Face, most: f64| f.normal[2].abs() <= most;
        let wall = |f: &&Face| f.kind == "plane" && leaning(f, MAX_DEG.to_radians().sin());
        let outer = self.faces.iter().filter(wall).filter(|f| self.bounds(f));
        let outer: Vec<&Face> = outer.collect();
        let held = Block::along(&outer, s.atan2(c));
        let upright = SIDE_ALIGN.acos().sin();
        outer
            .iter()
            .filter(|f| leaning(f, upright))
            .filter(|f| Block::along(&outer, side(f).0).as_good_as(&held))
            .map(|f| f.normal)
            .collect()
    }

    /// True when `f` is a planar face on the boundary of the part's own stock box: a face of the
    /// stock block that the part is cut from. The box follows the part, not the axes of the file.
    pub fn is_stock_face(&self, f: &Face) -> bool {
        self.on_top_or_bottom(f) || self.on_side(f, self.frame())
    }

    /// [`Brep::is_stock_face`] of every face, in the order of `faces`, with the frame found once.
    pub fn stock_faces(&self) -> Vec<bool> {
        let frame = self.frame();
        self.faces
            .iter()
            .map(|f| self.on_top_or_bottom(f) || self.on_side(f, frame))
            .collect()
    }

    fn on_top_or_bottom(&self, f: &Face) -> bool {
        let (Some(o), "plane") = (f.origin, f.kind.as_str()) else {
            return false;
        };
        let (lo, hi) = self.bbox();
        f.normal[2].abs() > STOCK_ALIGN
            && ((o[2] - lo[2]).abs() < STOCK_TOL || (o[2] - hi[2]).abs() < STOCK_TOL)
    }

    fn on_side(&self, f: &Face, frame: Option<V>) -> bool {
        let n = seen(frame, f.normal);
        frame.is_some()
            && f.kind == "plane"
            && (n[0].abs() > SIDE_ALIGN || n[1].abs() > SIDE_ALIGN)
            && self.bounds(f)
    }

    /// True when every point of the part lies on one side of the plane of `f`, within
    /// `STOCK_TOL`: the plane of the face bounds the part, as a face of the stock box does.
    fn bounds(&self, f: &Face) -> bool {
        let Some(o) = f.origin else {
            return false;
        };
        let t = dot(o, f.normal);
        self.faces
            .iter()
            .flat_map(|g| g.vertices.iter())
            .all(|v| dot(*v, f.normal) <= t + STOCK_TOL)
    }
}

#[cfg(test)]
#[path = "frame_tests.rs"]
mod tests;
