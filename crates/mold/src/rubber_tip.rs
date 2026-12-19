//! The rounded tip of a rubber lip (CamCraftLabs#619, RUBBER-KNIFE-EDGE): a lip whose sides form a
//! wedge narrower than the limit and end in a small round, which meets them with no sharp edge. The
//! tip may be one round, a round in parts (split at its top, or the facets of a mesh file), or a
//! small flat with rounded edges. Its width is taken straight across, between the two lines where
//! it meets the sides: a flat cut there has the same width and leaves the same lip.
//! Provenance: our own geometry on the B-rep of machinability's reader.

use crate::rubber_flat::strip_under;
use crate::rubber_knife::{FLAT_SLACK, Knife, normal, wedge_of};
use crate::sample::dist;
use crate::topo::{adjacency, closest_on_triangle, connected, middle};
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};
use std::collections::BTreeSet;
use std::f64::consts::FRAC_PI_2;

/// How far the true rim may lie from the chords of the mesh, in mm: the page cuts a rim of radius
/// 10 mm in steps of 16 degrees, 0.1 mm off.
const CHORD_OFF: f64 = 0.15;
/// The mesh points of a face that must lie on the circle of its rim: its three and two more.
const ON_CIRCLE: usize = 5;

/// The point nearest to `p` of the circle through the ends and the middle of the rim `e` of `f`,
/// when the mesh points of `f` show that the rim is that circle. A straight rim has no circle, and
/// a closed one has both ends at one point, so it gives the nearer of its two points.
fn on_circle(e: &Edge, f: &Face, p: V) -> Option<V> {
    if e.line {
        return None;
    }
    let (ab, ac) = (sub(e.mid, e.a), sub(e.b, e.a));
    if len(ac) < 1e-6 {
        let nearer = dist(e.a, p) < dist(e.mid, p);
        return Some(if nearer { e.a } else { e.mid });
    }
    let n = cross(ab, ac);
    let twice = 2.0 * dot(n, n);
    if twice < 1e-12 {
        return None;
    }
    let to = add(
        scale(cross(n, ab), dot(ac, ac) / twice),
        scale(cross(ac, n), dot(ab, ab) / twice),
    );
    let (centre, r, axis) = (add(e.a, to), len(to), unit(n));
    let project = |v: V| {
        let d = sub(v, centre);
        let flat = sub(d, scale(axis, dot(d, axis)));
        add(centre, scale(unit(flat), r))
    };
    let on = f.vertices.iter().filter(|v| dist(project(**v), **v) < 1e-3);
    (on.count() >= ON_CIRCLE).then(|| project(p))
}

/// The point of the mesh of `f` nearest to `p`.
fn nearest(f: &Face, p: V) -> Option<V> {
    f.triangles
        .iter()
        .filter_map(|t| {
            let (a, b, c) = (
                f.vertices.get(t[0])?,
                f.vertices.get(t[1])?,
                f.vertices.get(t[2])?,
            );
            Some(closest_on_triangle(p, *a, *b, *c))
        })
        .min_by(|q, r| dist(*q, p).total_cmp(&dist(*r, p)))
}

/// The rounded tips narrower than `flat_min` mm between sides that form a wedge under `wedge_max`
/// degrees. `used` are the faces of the knife edges found before.
pub fn tips(brep: &Brep, flat_min: f64, wedge_max: f64, used: &[usize]) -> Vec<Knife> {
    // Round its arc a tip is at most half a turn, so pi / 2 times its width across.
    let strips: Vec<usize> = brep
        .faces
        .iter()
        .filter(|f| !used.contains(&f.id) && strip_under(f, flat_min * FRAC_PI_2).is_some())
        .map(|f| f.id)
        .collect();
    connected(&strips, &adjacency(brep))
        .iter()
        .filter_map(|tip| rounded(brep, tip, flat_min, wedge_max))
        .collect()
}

/// The joined strips `tip` as one knife edge, when they end a narrow wedge.
fn rounded(brep: &Brep, tip: &[usize], flat_min: f64, wedge_max: f64) -> Option<Knife> {
    // The edges where the tip meets another face: the edge, the face of the tip, the other face.
    let rims: Vec<(usize, usize, usize)> = brep
        .edges
        .iter()
        .enumerate()
        .filter_map(|(i, e)| match e.faces.as_slice() {
            [a, b] if tip.contains(a) && !tip.contains(b) => Some((i, *a, *b)),
            [a, b] if tip.contains(b) && !tip.contains(a) => Some((i, *b, *a)),
            _ => None,
        })
        .collect();
    let sides: BTreeSet<usize> = rims.iter().map(|r| r.2).collect();
    let mut faces = BTreeSet::new();
    let mut edges = BTreeSet::new();
    let mut widths = Vec::new();
    let mut wedge = f64::MAX;
    let mut at = None;
    for &(i, own, side) in &rims {
        let p = brep.edges[i].mid;
        let a = brep.faces.get(side)?;
        let Some(na) = normal(a, p) else { continue };
        for b in sides.iter().filter_map(|&b| brep.faces.get(b)) {
            let Some(near) = nearest(b, p).filter(|q| dist(*q, p) < flat_min + CHORD_OFF) else {
                continue;
            };
            // The true rim of this side, where the mesh has only its chords.
            let q = rims
                .iter()
                .filter(|r| r.2 == b.id)
                .filter_map(|r| on_circle(brep.edges.get(r.0)?, b, p))
                .filter(|q| dist(*q, near) < CHORD_OFF)
                .min_by(|q, r| dist(*q, near).total_cmp(&dist(*r, near)))
                .unwrap_or(near);
            let Some(nb) = normal(b, q) else { continue };
            // The two sides look away from each other: rubber is between them, not a groove.
            let across = sub(p, q);
            let w = wedge_of(na, nb);
            if w >= wedge_max - 1e-6 || dot(na, across) <= 0.0 || dot(nb, across) >= 0.0 {
                continue;
            }
            wedge = wedge.min(w);
            widths.push(dist(p, q));
            at.get_or_insert(middle(&[p, q]));
            faces.extend([own, side, b.id]);
            edges.insert(i);
        }
    }
    // Taken from both sides, so where only the mesh is known the chords of the two cancel out.
    let width = widths.iter().sum::<f64>() / widths.len().max(1) as f64;
    if width >= flat_min * (1.0 - FLAT_SLACK) {
        return None;
    }
    Some(Knife {
        faces: faces.into_iter().collect(),
        at: at?,
        flat: width,
        wedge,
        edges: edges.into_iter().collect(),
        round: true,
    })
}
