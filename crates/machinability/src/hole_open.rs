//! The open side of a hole: the faces next to its wall, and which of them open it
//! (MACH-HOLE-CROSS, CamCraftLabs#636). MACH-HOLE-SLANTED asks here too, so one face is never both.
//! (The web to a closed side face, for MACH-HOLE-EDGE, is in `hole_side.rs`.)
//! Provenance: our own geometry (shared mesh points of neighbour faces).

use crate::brep::{Brep, Face};
use crate::cyl::CylGroup;
use crate::geom::{V, cross, dot, len, scale, sub, unit};
use std::collections::BTreeSet;
use std::f64::consts::TAU;

/// A wall that leans less than this from the axis of the hole (sine of the angle) is straight.
const STRAIGHT: f64 = 0.05;
/// A wall that leans less than this (sine, just under 45 degrees) can be the side of a pocket with
/// draft. A flatter one is an end of the hole.
const STEEP: f64 = 0.70;
/// A rim with no gap wider than this goes all the way round the hole (35 degrees: more than one
/// step of a coarse mesh).
const GAP: f64 = 35.0 * TAU / 360.0;

/// The faces that share an edge with `faces`, each once, in order.
pub fn neighbours(brep: &Brep, faces: &[usize]) -> BTreeSet<usize> {
    brep.edges
        .iter()
        .filter(|e| e.faces.iter().any(|f| faces.contains(f)))
        .flat_map(|e| e.faces.iter().copied())
        .filter(|f| !faces.contains(f))
        .collect()
}

/// The points where two sets of faces meet: the mesh points that both have, and the points that
/// the reader gives for their edges.
pub fn rim(brep: &Brep, a: &[usize], b: &[usize]) -> Vec<V> {
    let key = |p: &V| p.map(|c| (c * 1e4).round() as i64);
    let points = |ids: &[usize]| -> Vec<V> {
        ids.iter()
            .filter_map(|f| brep.faces.get(*f))
            .flat_map(|f| f.vertices.iter().copied())
            .collect()
    };
    let of_a: BTreeSet<[i64; 3]> = points(a).iter().map(key).collect();
    let mut out: Vec<V> = points(b)
        .into_iter()
        .filter(|p| of_a.contains(&key(p)))
        .collect();
    for e in &brep.edges {
        let (in_a, in_b) = (
            e.faces.iter().any(|f| a.contains(f)),
            e.faces.iter().any(|f| b.contains(f)),
        );
        if in_a && in_b {
            out.extend([e.a, e.mid, e.b]);
        }
    }
    out
}

/// Distance of a point from the axis of `g`.
pub fn off_axis(g: &CylGroup, p: V) -> f64 {
    let d = sub(p, g.centre);
    len(sub(d, scale(g.axis, dot(d, g.axis))))
}

/// The least and the greatest depth of a rim along the axis, from the middle of the hole.
pub fn depths(g: &CylGroup, rim: &[V]) -> (f64, f64) {
    rim.iter()
        .map(|p| dot(sub(*p, g.centre), g.axis))
        .fold((f64::MAX, f64::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)))
}

pub fn parallel(g: &CylGroup, f: &Face) -> bool {
    f.axis.is_some_and(|a| dot(unit(a), g.axis).abs() > 0.9999)
}

/// Two directions square to the axis of the hole and to each other.
pub fn frame(g: &CylGroup) -> (V, V) {
    let side = if g.axis[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = unit(cross(g.axis, side));
    (u, cross(g.axis, u))
}

/// The faces that open the side of the hole, and their edges with it: a pocket wall, with or
/// without draft, the round corner or the round side beside it. A flat inside a D-shaped bore does
/// not reach past the bore and opens nothing. A slot that the hole is wider than (two walls that
/// face each other) is a keyway or a slit: it is cut after the hole, so the drill never meets it.
/// Two pockets with the hole in the web between them have walls that face away from each other,
/// and do open it.
pub fn side(brep: &Brep, g: &CylGroup, next: &[&Face]) -> Option<(Vec<usize>, Vec<V>)> {
    let (leaning, mut along): (Vec<&Face>, Vec<&Face>) = next
        .iter()
        .copied()
        .filter(|f| match f.kind.as_str() {
            "plane" => lean(g, f) < STEEP,
            "cylinder" | "cone" => {
                parallel(g, f)
                    && !f.origin.is_some_and(|o| off_axis(g, o) < 1e-2)
                    && lean(g, f) < STEEP
            }
            _ => false,
        })
        .filter(|f| {
            f.vertices
                .iter()
                .any(|v| off_axis(g, *v) > 1.01 * g.radius + 1e-3)
        })
        .partition(|f| f.kind != "cylinder" && lean(g, f) >= STRAIGHT);
    // Leaning walls that go all the way round are the end of the hole: MACH-HOLE-SLANTED names a
    // flat one, the curved end names a cone. But MACH-HOLE-SLANTED sees a whole hole only; a flat
    // wall that leaves less than that stays here, so that it is not lost.
    let ids: Vec<usize> = leaning.iter().map(|f| f.id).collect();
    let an_end = goes_round(g, &rim(brep, &g.faces, &ids));
    along.extend(
        leaning
            .into_iter()
            .filter(|f| !an_end || (f.kind == "plane" && !g.is_hole())),
    );
    let walls = || along.iter().filter(|f| f.kind == "plane");
    if walls().any(|a| walls().any(|b| face_each_other(brep, g, a, b))) {
        return None;
    }
    let faces: Vec<usize> = along.iter().map(|f| f.id).collect();
    let edge = rim(brep, &g.faces, &faces);
    let (lo, hi) = depths(g, &edge);
    (lo < hi).then_some((faces, edge))
}

/// How far a wall leans from the axis of the hole: the sine of the angle, 0 for a wall parallel to
/// it. The lean of a cone comes from its mesh.
fn lean(g: &CylGroup, f: &Face) -> f64 {
    match f.kind.as_str() {
        "plane" => dot(f.normal, g.axis).abs(),
        "cone" => {
            let (mut along, mut area) = (0.0, 0.0);
            for t in &f.triangles {
                let [Some(a), Some(b), Some(c)] = t.map(|i| f.vertices.get(i)) else {
                    continue;
                };
                let n = cross(sub(*b, *a), sub(*c, *a));
                along += dot(n, g.axis).abs();
                area += len(n);
            }
            if area > 0.0 { along / area } else { 1.0 }
        }
        _ => 0.0,
    }
}

/// True when the rim leaves no gap wider than [`GAP`] round the axis.
fn goes_round(g: &CylGroup, rim: &[V]) -> bool {
    let (u, v) = frame(g);
    let mut at: Vec<f64> = rim
        .iter()
        .map(|p| sub(*p, g.centre))
        .map(|d| dot(d, v).atan2(dot(d, u)))
        .collect();
    at.sort_by(f64::total_cmp);
    let (Some(first), Some(last)) = (at.first(), at.last()) else {
        return false;
    };
    first + TAU - last <= GAP && at.windows(2).all(|w| w[1] - w[0] <= GAP)
}

/// True for two flat walls with the open space between them, seen along the axis of the hole, so
/// that draft on the two does not matter.
fn face_each_other(brep: &Brep, g: &CylGroup, a: &Face, b: &Face) -> bool {
    let across = |n: V| unit(sub(n, scale(g.axis, dot(n, g.axis))));
    let (m, n) = (across(a.normal), across(b.normal));
    dot(m, n) < -0.99 && dot(m, sub(brep.centre(b), brep.centre(a))) > 0.0
}
