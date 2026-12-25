//! The walls beside a sharp inside corner: how wide each one is at the corner, and the corner at
//! its other end. The width is measured at the corner, not over the whole face: SolidCraft merges
//! walls that lie in one plane, so the end wall of a T-slot is one T-shaped face, wide at the
//! undercut and narrow at the neck where the corners are (CamCraftLabs#461). Used by the round
//! (the plugin's room.rs) and by the corner relief (relief.rs, CamCraftLabs#1285).
//! Provenance: our own code; plane geometry.

use crate::brep::{Brep, Edge, edge_dir, edge_len};
use crate::geom::{V, add, cross, dot, len, scale, sub, unit};

/// Where along the corner edge the wall is measured; the narrowest place counts.
pub const PLACES: [f64; 5] = [0.02, 0.25, 0.5, 0.75, 0.98];

/// A wall at a corner edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Across {
    /// Its width from the corner edge, mm.
    pub width: f64,
    /// The angle of the inside corner at its other side when that one is sharp too (radians, in
    /// the void), and the index of that corner's edge.
    pub far: Option<(f64, usize)>,
}

/// The corner edge between `faces` whose middle is `at`: its index in `brep.edges`.
pub fn edge_at(brep: &Brep, faces: &[usize], at: V) -> Option<usize> {
    brep.edges.iter().position(|e| {
        e.faces.len() == 2
            && faces.iter().all(|f| e.faces.contains(f))
            && len(sub(e.mid, at)) < 1e-3
    })
}

/// The wall `f` at the corner edge `e`; `None` for a curved wall.
pub fn across(brep: &Brep, e: &Edge, f: usize) -> Option<Across> {
    let face = brep.faces.get(f).filter(|x| x.kind == "plane")?;
    let along = edge_dir(e);
    let side = unit(cross(face.normal, along));
    if !side.iter().all(|c| c.is_finite()) {
        return None;
    }
    let whole = Across {
        width: brep.extent(face, side),
        far: None,
    };
    let other = e.faces.iter().find(|o| **o != f);
    let other = other.and_then(|o| brep.faces.get(*o));
    // From an inside corner the wall runs to the side the other wall faces.
    let into = match other.map(|o| dot(o.normal, side)) {
        Some(d) if d > 1e-6 => side,
        Some(d) if d < -1e-6 => scale(side, -1.0),
        _ => return Some(whole),
    };
    let mut near: Option<(f64, usize)> = None;
    for place in PLACES {
        let p = add(e.a, scale(sub(e.b, e.a), place));
        // Only an edge parallel to the corner ends the wall: a sloped floor or top edge starts at
        // the corner and crosses the first or last place close to it.
        for (i, g) in brep.edges.iter().enumerate().filter(|(_, g)| {
            g.line
                && g.faces.contains(&f)
                && !std::ptr::eq(*g, e)
                && dot(edge_dir(g), along).abs() > 0.999
        }) {
            let (a, b) = (sub(g.a, p), sub(g.b, p));
            let (wa, wb) = (dot(a, along), dot(b, along));
            if (wa < 0.0) == (wb < 0.0) {
                continue;
            }
            let t = wa / (wa - wb);
            let u = dot(a, into) * (1.0 - t) + dot(b, into) * t;
            if u > 1e-6 && near.is_none_or(|(w, _)| u < w) {
                near = Some((u, i));
            }
        }
    }
    let Some((width, i)) = near else {
        return Some(whole);
    };
    let far = brep.edges.get(i).and_then(|g| {
        g.faces
            .iter()
            .find(|o| **o != f)
            .and_then(|o| brep.faces.get(*o))
            .filter(|o| o.kind == "plane")
            // An inside corner: the wall lies on the side the far face looks to.
            .filter(|o| dot(into, o.normal) < -1e-6)
            .map(|o| {
                let turn = dot(face.normal, o.normal).clamp(-1.0, 1.0).acos();
                (std::f64::consts::PI - turn, i)
            })
    });
    Some(Across { width, far })
}

/// The corners of the closed pocket or window that the corner edge `start` belongs to, when every
/// one of them is sharp and like it (the same angle and the same length); `None` for an open
/// slot, or when one corner is round or not like the others.
pub fn closed_alike(brep: &Brep, start: usize) -> Option<Vec<usize>> {
    let angle = |e: &Edge| -> Option<f64> {
        let [a, b] = e.faces.as_slice() else {
            return None;
        };
        let (a, b) = (brep.faces.get(*a)?, brep.faces.get(*b)?);
        Some(dot(a.normal, b.normal).clamp(-1.0, 1.0).acos())
    };
    let mut at = brep.edges.get(start)?;
    let (turn, length) = (angle(at)?, edge_len(at));
    let mut out = vec![start];
    let mut wall = *at.faces.first()?;
    loop {
        let (_, next) = across(brep, at, wall)?.far?;
        if next == start {
            return Some(out);
        }
        at = brep.edges.get(next)?;
        let alike = (angle(at)? - turn).abs() < 1e-3 && (edge_len(at) - length).abs() < 1e-3;
        if !alike || out.contains(&next) {
            return None;
        }
        out.push(next);
        wall = *at.faces.iter().find(|f| **f != wall)?;
    }
}
