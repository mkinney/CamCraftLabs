//! A flat outline of one thickness (CamCraftLabs#1296): two flat skins, and every other face square
//! to them, so a cutting table or a saw makes the whole shape. A plain rectangle with round holes is
//! not one: that is a piece of bar with holes, and the mill or the drill is right for it.
//! Provenance: our own geometry on the mesh; the limits are our own.

use super::{Cut, OWN, OtherWay, r3};
use crate::brep::Brep;
use crate::checks::waste::{hull, rect_sides};
use crate::cyl;
use crate::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use crate::material::Material;
use crate::text::{f1, sentences, t, tr};

/// The thickness is at most this share of the narrow side of the outline.
const THIN: f64 = 0.25;
/// The share of the surface that may lean (broken edges, countersinks) and the share that may lie
/// level between the skins (a counterbore, not a pocket).
const LEANING: f64 = 0.05;
const LEVEL: f64 = 0.01;
/// From this share of its rectangle on, an outline with its round holes filled is a plain
/// rectangle.
const PLAIN: f64 = 0.98;

/// The tools that cut an outline, each with its word.
const TOOLS: [(&str, &str); 4] = [
    ("waterjet", "way.tool.waterjet"),
    ("laser", "way.tool.laser"),
    ("plasma", "way.tool.plasma"),
    ("saw", "way.tool.saw"),
];

pub fn find(brep: &Brep, mesh: &Mesh, material: (&str, &Material), cut: &Cut) -> Option<OtherWay> {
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
    // The outline seen from above: what looks up covers it once, also a broken edge.
    let mut outline = 0.0;
    for tri in &mesh.tris {
        total += tri.area;
        let up = dot(tri.n, n);
        if up.abs() < 0.02 {
            continue;
        }
        outline += (tri.area * up).max(0.0);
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
    // A plate exactly at the limit is one, however it is turned.
    if thick > THIN * w + near || outline + round_holes(brep, mesh, n, hi) >= PLAIN * w * l {
        return None;
    }
    // Each tool is named only up to the thickness that a source gives for it.
    let with = TOOLS.iter().filter_map(|&(tool, word)| {
        let source = cut.takes(tool, material, thick)?;
        Some((tool, word, source))
    });
    let with: Vec<(&str, &str, &str)> = with.collect();
    if with.is_empty() {
        return None;
    }
    let words: Vec<&str> = with.iter().map(|w| t(w.1)).collect();
    // A plasma torch is not in the list of machines that an owner can name.
    let tools: Vec<&str> = with
        .iter()
        .map(|w| w.0)
        .filter(|w| OWN.contains(w))
        .collect();
    let what = tr!("way.plate.what", t = f1(thick), w = f1(w), l = f1(l));
    let detail = tr!("way.plate.tools", tools = words.join(", "));
    let mut cost = vec![t("way.plate.cost").to_string()];
    if with.iter().any(|w| ["laser", "plasma"].contains(&w.0)) {
        cost.push(t("way.plate.heat").to_string());
    }
    let mut way = OtherWay::new("plate", what, &[detail], sentences(&cost), &tools);
    way.sources = with.iter().map(|w| w.2.to_string()).collect();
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

/// The area of the round holes that go right through along `n`, each at its narrowest place: a drill
/// makes them, so they make no outline. `hi` is the height of the upper skin.
fn round_holes(brep: &Brep, mesh: &Mesh, n: V, hi: f64) -> f64 {
    let mut holes: Vec<(V, f64)> = Vec::new();
    for g in cyl::groups(brep) {
        if !g.is_hole() || dot(g.axis, n).abs() < 0.9998 {
            continue;
        }
        let above = add(g.centre, scale(n, hi + 1.0 - dot(g.centre, n)));
        if mesh.hit(above, scale(n, -1.0)).is_some() {
            continue;
        }
        match holes.iter_mut().find(|h| len(sub(h.0, above)) < 1e-2) {
            Some(h) => h.1 = h.1.min(g.radius),
            None => holes.push((above, g.radius)),
        }
    }
    holes.iter().map(|h| std::f64::consts::PI * h.1 * h.1).sum()
}
