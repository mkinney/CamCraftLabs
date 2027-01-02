//! The two skins of a bent sheet (CamCraftLabs#1629): the faces with the thickness of the sheet
//! behind them, and the face behind a flat one.
//! Provenance: our own geometry on ray casts through the part.

use crate::access::Access;
use crate::brep::{Brep, Face};
use crate::geom::{Mesh, V, add, dot, scale, sub, unit};
use crate::sheet::tol;
use crate::walls::samples_of;

/// What the rays from a face into the part found.
pub struct Behind {
    pub face: usize,
    /// The area of the face.
    pub area: f64,
    /// The number of points that a ray started from.
    pub points: usize,
    /// The distance to the next face, for each ray that met one.
    pub depths: Vec<f64>,
}

/// Thickness behind a face point: the distance into the part to the next face.
fn depth_behind(mesh: &Mesh, p: V, n: V) -> Option<f64> {
    let o = add(p, scale(n, -1e-3));
    mesh.hit(o, scale(n, -1.0)).map(|(t, _)| t + 1e-3)
}

/// The depths behind each face; a face with no depth at all is left out. The rays are most of the
/// work on a sheet with many holes, so they are cast once, for the thickness and for the skins.
pub fn behind(brep: &Brep, mesh: &Mesh, acc: &Access) -> Vec<Behind> {
    let of = |f: &Face| {
        let idx = samples_of(acc, f.id);
        let points = idx.iter().filter_map(|&i| acc.samples.get(i));
        Behind {
            face: f.id,
            area: f.area,
            points: idx.len(),
            depths: points
                .filter_map(|s| depth_behind(mesh, s.p, s.n))
                .collect(),
        }
    };
    let all = brep.faces.iter().map(of);
    all.filter(|b| !b.depths.is_empty()).collect()
}

/// The faces with the thickness `t` behind at least half of their points.
pub fn skins(all: &[Behind], t: f64) -> Vec<usize> {
    let is_skin = |b: &&Behind| {
        let fits = b.depths.iter().filter(|d| (*d - t).abs() <= tol(t));
        let fits = fits.count();
        fits > 0 && 2 * fits >= b.points
    };
    all.iter().filter(is_skin).map(|b| b.face).collect()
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
