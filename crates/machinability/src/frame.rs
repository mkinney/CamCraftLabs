//! The part's own horizontal frame and the faces of its stock block (CamCraftLabs#1212): the
//! rating is measured along the part's own sides, so it does not depend on how the part is turned
//! about the vertical axis of its setup.
//! Provenance: our own geometry on the B-rep faces; see docs/decisions/1212-part-frame.md.

use crate::brep::{Brep, Face};
use crate::drafts::MAX_DEG;
use crate::geom::{V, dot};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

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

/// The angle folded to within 45 degrees of zero: a direction and its square count as the same,
/// as the sides of a block do.
fn fold(a: f64) -> f64 {
    let r = a.rem_euclid(FRAC_PI_2);
    if r > FRAC_PI_4 { r - FRAC_PI_2 } else { r }
}

/// The area of the sides within the alignment of a stock side round `phi`, and their mean
/// direction. The window lies round the side itself: no fixed edge can split a cluster.
fn cluster(sides: &[Side], phi: f64) -> (f64, f64) {
    let window = SIDE_ALIGN.acos();
    let (mut sum, mut area) = (0.0, 0.0);
    for (p, a) in sides {
        let d = fold(p - phi);
        if d.abs() <= window {
            sum += a * d;
            area += a;
        }
    }
    (
        area,
        if area > 0.0 {
            fold(phi + sum / area)
        } else {
            phi
        },
    )
}

/// The direction with the most area of `sides`. Of equal ones, the one with the most area of
/// `all` walls, then the one nearest to the axes of the file.
fn dominant(sides: &[Side], all: &[Side]) -> Option<f64> {
    let mut best: Option<(f64, f64, f64)> = None;
    for (phi, _) in sides {
        let (area, theta) = cluster(sides, *phi);
        if area <= 0.0 {
            continue;
        }
        let rank = (area, cluster(all, theta).0, theta);
        if best.is_none_or(|b| before(rank, b)) {
            best = Some(rank);
        }
    }
    best.map(|b| b.2)
}

fn before(a: (f64, f64, f64), b: (f64, f64, f64)) -> bool {
    let same = |x: f64, y: f64| (x - y).abs() <= SAME_AREA * x.max(y);
    if !same(a.0, b.0) {
        a.0 > b.0
    } else if !same(a.1, b.1) {
        a.1 > b.1
    } else {
        a.2.abs() < b.2.abs()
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
    /// The part's own horizontal direction, within 45 degrees of the X axis of the file: the
    /// direction in plan with the most area of flat walls that bound the part. The walls inside
    /// it (pockets, windows) do not count, however large they are: the stock lies along the
    /// outside. A part with no flat outer wall takes all its flat walls, and one with none its
    /// sloped faces. None when no flat face has a direction in plan. This looks at the whole
    /// part: a check finds it once, not once for each face or sample.
    pub fn frame(&self) -> Option<V> {
        let upright = MAX_DEG.to_radians().sin();
        let sloped = |f: &&Face| f.kind == "plane" && f.normal[2].abs() <= STOCK_ALIGN;
        let wall = |f: &&Face| sloped(f) && f.normal[2].abs() <= upright;
        let side = |f: &Face| (f.normal[1].atan2(f.normal[0]), f.area);
        let walls: Vec<Side> = self.faces.iter().filter(wall).map(side).collect();
        let outer = self.faces.iter().filter(wall).filter(|f| self.bounds(f));
        let theta = dominant(&outer.map(side).collect::<Vec<_>>(), &walls)
            .or_else(|| dominant(&walls, &walls))
            .or_else(|| {
                let all: Vec<Side> = self.faces.iter().filter(sloped).map(side).collect();
                dominant(&all, &all)
            })?;
        Some([theta.cos(), theta.sin(), 0.0])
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
