//! The two skins of a bent sheet (CamCraftLabs#1629): the faces with the thickness of the sheet
//! behind them, and the face behind a flat one.
//! Provenance: our own geometry on ray casts through the part.

use crate::access::Access;
use crate::brep::{Brep, Face};
use crate::geom::{Mesh, dot, sub, unit};
use crate::sheet::{depth_behind, tol};
use crate::walls::samples_of;

/// The faces with the thickness `t` behind at least half of their points.
pub fn skins(brep: &Brep, mesh: &Mesh, acc: &Access, t: f64) -> Vec<usize> {
    let is_skin = |f: &&Face| {
        let idx = samples_of(acc, f.id);
        let points = idx.iter().filter_map(|&i| acc.samples.get(i));
        let deep = points.filter_map(|s| depth_behind(mesh, s.p, s.n));
        let fits = deep.filter(|d| (d - t).abs() <= tol(t)).count();
        fits > 0 && 2 * fits >= idx.len()
    };
    brep.faces.iter().filter(is_skin).map(|f| f.id).collect()
}

/// Whether the flat face `g` lies `t` behind the flat face `f`, looking the other way.
pub fn is_behind(f: &Face, g: &Face, t: f64) -> bool {
    let (Some(o), Some(p)) = (f.origin, g.origin) else {
        return false;
    };
    let n = unit(f.normal);
    let flat = f.kind == "plane" && g.kind == "plane";
    flat && dot(n, unit(g.normal)) < -0.999 && (dot(sub(o, p), n) - t).abs() <= tol(t)
}
