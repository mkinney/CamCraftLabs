//! A slanted end that is cut with the part tilted in the vise (CamCraftLabs#1294): two sides of the
//! part stand square to the slanted face, so the jaws still close on them when it lies level.
//! `advice` asks here; the fix is in the file of MACH-ODD-ANGLE.
//! Provenance: our own geometry; the angle block is general shop practice. The angle is the one that
//! the finding measured.

use crate::brep::{Brep, Face};
use crate::geom::{dot, unit};
use crate::pair::narrowest_pair;
use crate::plan::{all_vertices, range};
use crate::rules::Hit;
use crate::settings::Settings;
use crate::sizes::extent;

/// The rule of a face at an odd angle.
pub const RULE: &str = "MACH-ODD-ANGLE";
const ALIGN: f64 = 0.9998;
/// Distances within this (mm) count as the same.
const TOL: f64 = 1e-3;

/// The finding is about one flat end of the part, the vise takes the part with that end level, and
/// the part then stands no higher than the vise is wide (our own limit: a long bar tilted on its
/// end is not steady).
pub fn helps(brep: &Brep, s: &Settings, h: &Hit) -> bool {
    let faces: Vec<&Face> = h.faces.iter().filter_map(|f| brep.faces.get(*f)).collect();
    let Some(d) = faces.first().map(|f| unit(f.normal)) else {
        return false;
    };
    let end = all_vertices(brep)
        .map(|v| dot(*v, d))
        .fold(f64::MIN, f64::max);
    let outside = |f: &&Face| {
        f.kind == "plane" && dot(unit(f.normal), d) > ALIGN && range(f, d).0 >= end - TOL
    };
    if !faces.iter().all(outside) || extent(brep, d) > s.vise_width + TOL {
        return false;
    }
    let pair = narrowest_pair(brep, d, (&h.faces, &[]), s.min_grip, s.vise_width);
    pair.is_some_and(|p| p.gap <= s.vise_width + 1e-6)
}
