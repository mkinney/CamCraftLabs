//! The narrowest space between two faces of the part itself (CamCraftLabs#961): a slot, a hole or
//! a pocket, which the silicone must run into while it is poured round the master. It stands
//! beside the gap that the silicone fills by its own weight in its pot life, as the thinnest wall
//! stands beside the gap of what is cast.
//! Provenance: our own geometry, the mirror of the wall measure of `sample` and `walls`: the ray
//! runs outward where that one runs inward. The gap that fills is `bubbles`.

use crate::catalog::{f2, tr};
use crate::hit::face_list;
use crate::sample::{WALL_OPPOSITE, samples, spacing_for};
use crate::silicone_check::Facts;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, dot, scale};
use serde::Serialize;
use std::collections::BTreeMap;

/// A face measures a space when at least this share of its samples look at a face that looks
/// back (our own cut): one corner of a large face that sees a boss far away is no gap.
const SEEN_SHARE: f64 = 0.5;
/// Faces whose space is within this share of the narrowest are named with it.
const NEAR_NARROWEST: f64 = 1.05;
/// The most faces that a line names.
const MOST_FACES: usize = 6;
/// The ray starts this far off the surface, mm.
const OFF_MM: f64 = 1e-3;

/// The narrowest space between two faces of the part.
#[derive(Debug, Clone, Serialize)]
pub struct NarrowGap {
    pub mm: f64,
    pub faces: Vec<usize>,
    pub at: V,
}

/// The space in front of each face: the median of the outward rays that meet a face which looks
/// back at them. None for a face that mostly looks at nothing.
fn face_spaces(mesh: &Mesh, spacing: f64) -> BTreeMap<usize, (f64, V)> {
    let mut seen: BTreeMap<usize, (usize, Vec<(f64, V)>)> = BTreeMap::new();
    for sm in samples(mesh, spacing_for(mesh, spacing)) {
        let (all, gaps) = seen.entry(sm.face).or_default();
        *all += 1;
        let from = add(sm.p, scale(sm.n, OFF_MM));
        let met = mesh.hit(from, sm.n).and_then(|(t, k)| {
            let back = mesh.tris.get(k)?.n;
            (dot(sm.n, back) <= WALL_OPPOSITE).then_some(t + OFF_MM)
        });
        if let Some(t) = met {
            gaps.push((t, sm.p));
        }
    }
    let median = |(all, mut gaps): (usize, Vec<(f64, V)>)| {
        if gaps.is_empty() || (gaps.len() as f64) < SEEN_SHARE * all as f64 {
            return None;
        }
        gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
        gaps.get(gaps.len() / 2).copied()
    };
    seen.into_iter()
        .filter_map(|(face, of)| Some((face, median(of)?)))
        .collect()
}

/// The narrowest space between two faces of the part. None for a part whose faces look at no
/// other face of it, such as a block or a ball.
pub fn narrowest_gap(brep: &Brep, spacing: f64) -> Option<NarrowGap> {
    let mesh = Mesh::from_brep(brep);
    if mesh.tris.is_empty() || !(spacing.is_finite() && spacing > 0.0) {
        return None;
    }
    let spaces = face_spaces(&mesh, spacing);
    let (_, (mm, at)) = spaces
        .iter()
        .min_by(|a, b| a.1.0.total_cmp(&b.1.0))
        .map(|(f, m)| (*f, *m))?;
    let near = spaces.iter().filter(|(_, m)| m.0 <= mm * NEAR_NARROWEST);
    let mut faces: Vec<usize> = near.map(|(f, _)| *f).collect();
    faces.truncate(MOST_FACES);
    Some(NarrowGap { mm, faces, at })
}

/// The sentence of the narrowest space beside the gap that the silicone fills by its own weight
/// in its pot life, under the layer over the part when that is known.
fn gap_line(gap: &NarrowGap, facts: &Facts) -> String {
    let (mm, faces) = (f2(gap.mm), face_list(&gap.faces));
    let free = facts.silicone.estimate.as_ref().map(|e| e.gap_mm);
    match facts.silicone.gap_under_mm.or(free) {
        Some(fills) if gap.mm < fills => tr!(
            "silicone.check.gap.narrow",
            gap = mm,
            faces = faces,
            fills = f2(fills)
        ),
        Some(fills) => tr!(
            "silicone.check.gap.wide",
            gap = mm,
            faces = faces,
            fills = f2(fills)
        ),
        None => tr!("silicone.check.gap", gap = mm, faces = faces),
    }
}

/// The lines of the two narrow places: the thinnest wall, for what is cast, and the narrowest
/// space of the part, for the silicone.
pub fn lines(facts: &Facts) -> Vec<String> {
    let wall = facts.thin_wall.as_ref();
    let wall = wall.map(|w| crate::silicone_extra::wall_line(w, facts.cast.as_ref()));
    let gap = facts.narrow_gap.as_ref().map(|g| gap_line(g, facts));
    wall.into_iter().chain(gap).collect()
}
