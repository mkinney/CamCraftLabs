//! A flat outline of one thickness (CamCraftLabs#1296): two flat skins, and every other face square
//! to them, so a cutting table or a saw makes the whole shape. A plain rectangle with round holes is
//! not one: that is a piece of bar with holes, and the mill or the drill is right for it.
//! Provenance: our own geometry on the mesh; the limits are our own.

use super::{OtherWay, r3};
use crate::brep::Brep;
use crate::checks::waste::{hull, rect_sides};
use crate::cyl;
use crate::geom::{Mesh, V, cross, dot, unit};
use crate::text::{f1, sentences, t, tr};

/// The thickness is at most this share of the narrow side of the outline.
const THIN: f64 = 0.25;
/// The share of the surface that may lean (broken edges, countersinks) and the share that may lie
/// level between the skins (a counterbore, not a pocket).
const LEANING: f64 = 0.05;
const LEVEL: f64 = 0.01;
/// From this share of its rectangle on, an outline is a plain rectangle.
const PLAIN: f64 = 0.98;

pub fn find(brep: &Brep, mesh: &Mesh, metal: bool) -> Option<OtherWay> {
    let planes = brep.faces.iter().filter(|f| f.kind == "plane");
    let top = planes.max_by(|a, b| a.area.total_cmp(&b.area))?;
    let n = unit(top.normal);
    let points = || brep.faces.iter().flat_map(|f| f.vertices.iter());
    let (lo, hi) = points()
        .map(|q| dot(*q, n))
        .fold((f64::MAX, f64::MIN), |(a, b), t| (a.min(t), b.max(t)));
    let thick = hi - lo;
    let near = (1e-3 * thick).max(1e-3);
    let (mut skin, mut leaning, mut level, mut total) = ([0.0, 0.0], 0.0, 0.0, 0.0);
    for tri in &mesh.tris {
        total += tri.area;
        let up = dot(tri.n, n);
        if up.abs() < 0.02 {
            continue;
        }
        let at = dot(tri.a, n);
        if up.abs() < 0.9998 {
            leaning += tri.area;
        } else if (at - hi).abs() < near {
            skin[0] += tri.area;
        } else if (at - lo).abs() < near {
            skin[1] += tri.area;
        } else {
            level += tri.area;
        }
    }
    let skin = skin[0].min(skin[1]);
    if skin <= 0.0 || leaning > LEANING * total || level > LEVEL * total {
        return None;
    }
    let (u, v) = beside(n);
    let plan: Vec<(f64, f64)> = points().map(|q| (dot(*q, u), dot(*q, v))).collect();
    let [w, l] = rect_sides(&hull(&plan))?;
    let holes = cyl::groups(brep)
        .into_iter()
        .filter(|g| g.is_hole() && dot(g.axis, n).abs() > 0.9998);
    let holes: f64 = holes
        .map(|g| std::f64::consts::PI * g.radius * g.radius)
        .sum();
    if thick > THIN * w || skin + holes >= PLAIN * w * l {
        return None;
    }
    let (t1, w1, l1) = (f1(thick), f1(w), f1(l));
    let mut cost = vec![t("way.plate.cost").to_string()];
    let (what, tools): (String, &[&str]) = if metal {
        cost.push(t("way.plate.heat").to_string());
        let what = tr!("way.plate.what", t = t1, w = w1, l = l1);
        (what, &["waterjet", "laser", "saw"])
    } else {
        // Some plastics give off harmful gas under a laser, so none is named for them.
        let what = tr!("way.plate.what_soft", t = t1, w = w1, l = l1);
        (what, &["waterjet", "saw"])
    };
    let mut way = OtherWay::new("plate", what, &[], sentences(&cost), tools);
    way.size = Some([thick, w, l].map(r3));
    Some(way)
}

/// Two directions square to `n` and to each other.
fn beside(n: V) -> (V, V) {
    let x = if n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(n, x));
    (u, cross(n, u))
}
