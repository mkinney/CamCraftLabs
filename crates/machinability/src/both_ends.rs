//! A part that is longer than the machine, but whose work lies near its two ends
//! (CamCraftLabs#1294): cut one end, turn the part round, cut the other end. `advice` asks here; the
//! fix is in the file of MACH-TRAVEL.
//! Provenance: our own geometry; turning a long part round is general shop practice. The text gives
//! no number.

use crate::brep::Brep;
use crate::geom::{V, cross, dot, sub};
use crate::plan::{Setup, range};
use crate::settings::Settings;
use crate::sizes::extent;

/// The rule of a part that is larger than the travel.
pub const RULE: &str = "MACH-TRAVEL";
/// Distances within this (mm) count as the same.
const TOL: f64 = 1e-3;

/// Only the length of the part is too much for the machine, each face that needs a tool lies within
/// the travel from one of the two ends, and the tool reaches a stretch in the middle both times, for
/// the hole that finds the part again. At least one setup has work
/// that no single clamping reaches.
pub fn helps(brep: &Brep, s: &Settings, plan: &[Setup]) -> bool {
    let Some([x, y, z]) = s.travel else {
        return false;
    };
    let (lo, hi) = brep.bbox();
    let size = sub(hi, lo);
    let long = (0..3).fold(0, |k, i| if size[i] > size[k] { i } else { k });
    let mut along: V = [0.0; 3];
    along[long] = 1.0;
    let (table, side) = (x.max(y), x.min(y));
    // The middle of the tool runs past the end of the part, and past the end of a face.
    let tool = 2.0 * s.tool_min_radius;
    let reach = table - tool;
    if size[long] <= table + TOL || 2.0 * reach - size[long] < tool {
        return false;
    }
    let near_an_end = |f: &usize| {
        brep.faces.get(*f).is_some_and(|f| {
            let (from, to) = range(f, along);
            to <= lo[long] + reach + TOL || from >= hi[long] - reach - TOL
        })
    };
    // The part lies on the table in each setup, and fits the two other ways.
    let fits = |p: &&Setup| {
        let d = p.direction;
        dot(d, along).abs() < TOL
            && extent(brep, d) <= z + TOL
            && extent(brep, cross(d, along)) <= side + TOL
            && p.faces.iter().all(near_an_end)
    };
    let wide = |p: &Setup| {
        let faces = p.faces.iter().filter_map(|f| brep.faces.get(*f));
        let spans = faces.map(|f| range(f, along));
        let (from, to) = spans.fold((f64::MAX, f64::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)));
        to - from > reach + TOL
    };
    let mut work = plan.iter().filter(|p| !p.faces.is_empty());
    plan.iter().any(wide) && work.all(|p| fits(&p))
}
