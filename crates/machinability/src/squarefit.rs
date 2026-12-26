//! When a corner relief goes before the round in the advice of MACH-SHARP-CORNER
//! (CamCraftLabs#1285): something square has to fit into the pocket, because a body of the design
//! does or the intent says so, or the pocket is closed, all its corners are sharp and alike, and it
//! is too deep for the smallest tool. In every other case the round stays first: also when the intent
//! says that nothing square goes in, and where no relief has room (CamCraftLabs#1332).
//! Provenance: our own geometry. A body fits when a flat end of it is a rectangle with sharp
//! corners that goes into the pocket and that would stand on the round of the first fix.

use crate::brep::{Brep, Edge, edge_dir, edge_len};
use crate::corners::is_concave;
use crate::cornerwall::closed_alike;
use crate::fix::default_radius;
use crate::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use crate::settings::Settings;
use crate::text::{f1, f2, tr};

/// Distances closer than this are the same, mm.
const SAME: f64 = 1e-3;

/// Why the relief goes first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Why {
    /// A body of the design, or the same body moved, fits here with a square corner.
    Body,
    /// The settings or the design's intent say that something square goes in.
    Intent,
    /// A closed pocket with sharp corners, this deep (mm): the smallest tool does not reach.
    Deep(f64),
}

impl Why {
    /// The sentence that the finding's reason gets.
    pub fn text(self, s: &Settings) -> String {
        match self {
            Why::Body => tr!("corner.sharp.fit_body"),
            Why::Intent => tr!("corner.sharp.fit_intent"),
            Why::Deep(depth) => tr!(
                "corner.sharp.deep",
                depth = f1(depth),
                ratio = s.max_depth_ratio,
                d = f2(2.0 * s.tool_min_radius)
            ),
        }
    }
}

/// The sizes of the flat ends of the design's bodies that are rectangles with four sharp outside
/// corners: the ends of a square key, a bar or a tongue.
pub fn square_ends(brep: &Brep) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for f in brep.faces.iter().filter(|f| f.kind == "plane") {
        let rim: Vec<&Edge> = brep
            .edges
            .iter()
            .filter(|e| e.faces.contains(&f.id))
            .collect();
        if rim.len() != 4 || rim.iter().any(|e| !e.line || edge_len(e) < SAME) {
            continue;
        }
        let first = rim[0];
        let along = edge_dir(first);
        let Some(second) = rim
            .iter()
            .find(|e| dot(edge_dir(e), along).abs() < SAME)
            .copied()
        else {
            continue;
        };
        let square = rim.iter().all(|e| {
            let d = dot(edge_dir(e), along).abs();
            !(SAME..=1.0 - 1e-6).contains(&d)
        });
        if square && corners_stand_out(brep, f.id, &rim) {
            out.push([edge_len(first), edge_len(second)]);
        }
    }
    out
}

/// True when from each end of the rim an edge between two flat sides runs back square to the
/// face, with the material inside it.
fn corners_stand_out(brep: &Brep, face: usize, rim: &[&Edge]) -> bool {
    let Some(f) = brep.faces.get(face) else {
        return false;
    };
    let ends: Vec<V> = rim.iter().flat_map(|e| [e.a, e.b]).collect();
    ends.iter().all(|p| {
        brep.edges.iter().any(|e| {
            let [a, b] = e.faces.as_slice() else {
                return false;
            };
            if *a == face || *b == face || !e.line || dot(edge_dir(e), f.normal).abs() < 0.9999 {
                return false;
            }
            let (Some(a), Some(b)) = (brep.faces.get(*a), brep.faces.get(*b)) else {
                return false;
            };
            // It goes away from the face, to the side of the material.
            let back = [e.a, e.b]
                .iter()
                .any(|q| dot(sub(*q, *p), f.normal) < -SAME);
            len(sub(e.a, *p)).min(len(sub(e.b, *p))) < SAME
                && back
                && a.kind == "plane"
                && b.kind == "plane"
                && dot(a.normal, b.normal).abs() < 1e-2
                && !is_concave(a, b, e.mid)
        })
    })
}

/// Whether a square end of `size` goes into the pocket and would stand on a round of radius `r`.
/// `pocket` is its width along each wall; an open end has none, and the end is then as far from
/// that corner's wall as from the other one.
fn stands_on_round(size: [f64; 2], pocket: [Option<f64>; 2], r: f64) -> bool {
    [[size[0], size[1]], [size[1], size[0]]].iter().any(|end| {
        let gap = |k: usize| pocket[k].map(|w| (w - end[k]) / 2.0);
        let (x, y) = match (gap(0), gap(1)) {
            (Some(x), Some(y)) => (x, y),
            (Some(g), None) | (None, Some(g)) => (g, g),
            (None, None) => return false,
        };
        let fits = x > -SAME && y > -SAME && x < r && y < r;
        fits && (r - x).powi(2) + (r - y).powi(2) > r * r + 1e-9
    })
}

/// The width of the pocket from the corner edge `e` along each of its walls `a` and `b` (outward
/// normals), at the middle of the edge; `None` where the pocket is open.
fn pocket(mesh: &Mesh, e: &Edge, a: V, b: V) -> [Option<f64>; 2] {
    let start = add(e.mid, scale(unit(add(a, b)), 0.05));
    let along = edge_dir(e);
    [(a, b), (b, a)].map(|(wall, other)| {
        // Along the wall, away from the corner: the side the other wall faces.
        let d = unit(cross(along, wall));
        let d = if dot(d, other) < 0.0 {
            scale(d, -1.0)
        } else {
            d
        };
        mesh.hit(start, d)
            .map(|(t, _)| t + dot(sub(start, e.mid), d))
    })
}

/// Why the relief goes first at the corner edge `index` of `brep`, a body with the mesh `mesh`;
/// `ends` are the [`square_ends`] of the whole design. `None`: the round goes first.
pub fn why(brep: &Brep, mesh: &Mesh, index: usize, ends: &[[f64; 2]], s: &Settings) -> Option<Why> {
    if s.square_fit == Some(false) {
        return None;
    }
    let why = wanted(brep, mesh, index, ends, s)?;
    // An advice that cannot be done does not go first.
    crate::relief::has_room(brep, mesh, index, s).then_some(why)
}

/// Why a relief would be the better fix at the corner edge `index`, whether it has room or not.
fn wanted(brep: &Brep, mesh: &Mesh, index: usize, ends: &[[f64; 2]], s: &Settings) -> Option<Why> {
    let e = brep.edges.get(index)?;
    let [a, b] = e.faces.as_slice() else {
        return None;
    };
    let (a, b) = (brep.faces.get(*a)?.normal, brep.faces.get(*b)?.normal);
    // A relief is for a corner of about 90 degrees only (relief.rs).
    let angle = std::f64::consts::PI - dot(a, b).clamp(-1.0, 1.0).acos();
    if (angle - std::f64::consts::FRAC_PI_2).abs() > crate::chamferfix::SQUARE_TOL {
        return None;
    }
    let size = pocket(mesh, e, a, b);
    let r = default_radius(s);
    if ends.iter().any(|end| stands_on_round(*end, size, r)) {
        return Some(Why::Body);
    }
    if s.square_fit == Some(true) {
        return Some(Why::Intent);
    }
    let depth = edge_len(e);
    let deep = depth > s.max_depth_ratio * 2.0 * s.tool_min_radius + 1e-6;
    (deep && closed_alike(brep, index).is_some()).then_some(Why::Deep(depth))
}

/// The text of the relief in the rule table: the advice of a MACH-SHARP-CORNER finding that
/// starts with it has the relief first ([`goes_first`]). It reads the whole table, so a caller
/// with many findings asks once.
pub fn relief_advice() -> Option<String> {
    let rules = crate::rules::rules().ok()?;
    let fixes = &rules.rules.get(crate::fix::SHARP_CORNER)?.suggestions;
    let relief = fixes.iter().find(|g| g.first_when.is_some())?;
    Some(relief.fix.clone())
}

/// True when the advice of a finding starts with `relief`, the [`relief_advice`].
pub fn goes_first(f: &findings::Finding, relief: Option<&str>) -> bool {
    relief.is_some() && f.suggestions.first().map(|g| g.fix.as_str()) == relief
}

#[cfg(test)]
#[path = "squarefit_tests.rs"]
mod tests;
