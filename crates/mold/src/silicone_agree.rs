//! The trapped air and the stretch of a silicone mold, held against each other (CamCraftLabs#961).
//! Both ask where silicone comes, each in its own way: the air on columns, the stretch on the
//! surface. Where the air finds silicone under a roof of the part, with more of the part below that
//! roof, the silicone is held there. When the stretch names no face of that place, the two do not
//! agree, and the stretch there counts as not measured.
//! Provenance: our own geometry.

use crate::air::{Air, Pocket};
use crate::stretch::{LEAST_DEPTH_MM, OFF_SQUARE, Stretch};
use crate::stretch_space::leaves;
use machinability::brep::Brep;
use machinability::geom::{Mesh, cross, dot, len, sample_surface, scale};
use std::collections::BTreeSet;

/// The points on the roof of a pocket lie this far apart at least, mm.
const LEAST_STEP_MM: f64 = 0.3;

/// The stretch `st` with the faces that hold silicone by the trapped air `a` alone.
pub fn agreed(brep: &Brep, a: &Air, mut st: Stretch) -> Stretch {
    // A stretch that is not measured at all keeps the answer open by itself.
    if !st.measured {
        return st;
    }
    let in_necks = st.necks.iter().flat_map(|n| &n.faces);
    let named: BTreeSet<usize> = in_necks.chain(&st.not_measured).copied().collect();
    let silent = |p: &&Pocket| !p.faces.iter().any(|f| named.contains(f));
    let pockets: Vec<&Pocket> = a.silicone.pockets.iter().filter(silent).collect();
    if pockets.is_empty() {
        return st;
    }
    let (mesh, up) = (Mesh::from_brep(brep), a.silicone.up);
    let mut found: BTreeSet<usize> = BTreeSet::new();
    for s in sample_surface(&mesh, a.silicone.step_mm.max(LEAST_STEP_MM)) {
        let h = dot(s.p, up);
        let in_pocket = |p: &&Pocket| {
            let under = dot(p.at, up) - h;
            p.faces.contains(&s.face) && (-LEAST_DEPTH_MM..=p.height_mm).contains(&under)
        };
        if dot(s.n, up) >= 0.0 || !pockets.iter().any(in_pocket) {
            continue;
        }
        // From a level roof straight down, so that a way up that leans a little meets no wall.
        let level = len(cross(s.n, up)) <= OFF_SQUARE;
        let down = if level { s.n } else { scale(up, -1.0) };
        if !leaves(&mesh, s.p, s.n, down) {
            found.insert(s.face);
        }
    }
    st.not_measured.extend(found);
    st
}
