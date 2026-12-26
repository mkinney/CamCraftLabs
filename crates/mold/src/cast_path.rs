//! The way of the feed (CamCraftLabs#1406): from a thick place with no feeder on it to the places
//! where a feeder can stand, the way through the metal whose narrowest place is the widest. When
//! that place is narrower than the thick one, it freezes first and cuts the feed off.
//! Provenance: our own geometry (a widest-path search on the voxels of `voxels`); that a casting
//! has to freeze towards its feeder is in Wikipedia, Riser (casting), Theory
//! (https://en.wikipedia.org/wiki/Riser_(casting)).

use crate::cast::Feeder;
use crate::voxels::{Grid, Item, offsets};
use machinability::geom::{V, scale, sub};
use std::collections::BinaryHeap;

/// The best way from a thick place to a feeder.
#[derive(Debug, Clone, PartialEq)]
pub struct Way {
    /// Where the feeder stands.
    pub feeder: V,
    /// The narrowest place on the way and its thickness in mm; None when the way never gets
    /// thinner than the thick place.
    pub neck: Option<(V, f64)>,
}

/// The voxel at `p`, or the nearest one within two voxels.
fn voxel(g: &Grid, p: V) -> Option<usize> {
    g.at(p).or_else(|| {
        g.nearest(p)
            .filter(|(_, d)| *d <= 2.0 * g.h)
            .map(|(id, _)| id)
    })
}

/// The best way from `heart`, a point in the middle of a thick place, to one of `feeders`. None
/// when no way is found, or when the voxels are too coarse to measure its narrowest place.
pub fn way(g: &Grid, heart: V, feeders: &[Feeder], pull: V) -> Option<Way> {
    let start = voxel(g, heart)?;
    let offs = offsets();
    // For each voxel: the thickness of the narrowest place on the best way to it, and that place.
    let mut best: Vec<(f64, usize)> = vec![(0.0, start); g.len()];
    best[start] = (g.thickness(start), start);
    let mut heap = BinaryHeap::from([Item(-best[start].0, start)]);
    while let Some(Item(wide, id)) = heap.pop() {
        let (here, neck) = best[id];
        if -wide < here {
            continue;
        }
        for (j, _) in g.neighbours(id, &offs) {
            let t = g.thickness(j);
            let next = if t < here { (t, j) } else { (here, neck) };
            if next.0 > best[j].0 {
                best[j] = next;
                heap.push(Item(-next.0, j));
            }
        }
    }
    let (feeder, (thick, at)) = feeders
        .iter()
        .filter_map(|f| {
            // The middle of the section that the feeder stands on.
            let inside = sub(f.at, scale(pull, f.section / 2.0));
            Some((f.at, best[voxel(g, inside)?]))
        })
        .max_by(|a, b| a.1.0.total_cmp(&b.1.0))?;
    // Two voxels across a wall are the least that measure it, to about one voxel.
    if thick < 2.0 * g.h {
        return None;
    }
    let narrow = thick + g.h < g.thickness(start);
    Some(Way {
        feeder,
        neck: narrow.then(|| (g.centre(at), thick)),
    })
}
