//! Room under the holes that go through (CamCraftLabs#1291): the holes that a setup drills and that
//! come out below the part where the parallels stand, or over the plate that the part lies on.
//! Almost every part has through holes, so only the ones that matter are named.
//! Provenance: our own geometry; general shop practice. The text gives no number for how far the
//! drill comes out, because no page of a book was read for it.

use crate::brep::Brep;
use crate::cyl::{self, CylGroup};
use crate::drill_first::clear;
use crate::geom::{Mesh, dot, scale, unit};
use crate::hole_cross::MAX_DRILL;
use crate::pair::Pair;
use crate::plan::{Setup, all_vertices};

/// A hole whose edge is no farther than this from a jaw (mm) may come out over a parallel, which
/// stands against the jaw. Our own number.
const NEAR: f64 = 10.0;
/// Axes within about 1 degree count as the same direction (as in holdgeo.rs).
const ALIGN: f64 = 0.9998;

/// The walls of the holes that the setup `p` drills through the underside of the part: with `held`,
/// only the ones near its jaws. A hole that a setup of `before` drilled is there already.
pub fn holes(
    brep: &Brep,
    mesh: &Mesh,
    before: &[Setup],
    p: &Setup,
    held: Option<&Pair>,
) -> Vec<usize> {
    let d = p.direction;
    let level = all_vertices(brep).map(|v| dot(*v, d));
    let foot = level.fold(f64::MAX, f64::min);
    let cuts = |p: &Setup, g: &CylGroup| g.faces.iter().any(|f| p.faces.contains(f));
    let through = |g: &CylGroup| {
        // A drill that comes out into a high pocket of the underside has room there.
        let end = dot(g.centre, d) - g.depth / 2.0;
        end - foot < 2.0 * g.radius && clear(mesh, g, scale(d, -1.0))
    };
    let near = |g: &CylGroup| {
        held.is_none_or(|held| {
            let [_, _, [low, high]] = held.place();
            let at = dot(g.centre, held.normal);
            (high - at).min(at - low) - g.radius <= NEAR
        })
    };
    let mut out: Vec<usize> = cyl::groups(brep)
        .iter()
        .filter(|g| g.is_hole() && 2.0 * g.radius <= MAX_DRILL)
        .filter(|g| dot(unit(g.axis), d).abs() > ALIGN)
        .filter(|g| cuts(p, g) && !before.iter().any(|b| cuts(b, g)))
        .filter(|g| near(g) && through(g))
        .flat_map(|g| g.faces.clone())
        .collect();
    out.sort_unstable();
    out
}
