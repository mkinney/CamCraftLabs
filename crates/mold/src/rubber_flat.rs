//! The width of a long thin face of any outline: the flat at the tip of a rubber lip, straight or
//! round (CamCraftLabs#619, RUBBER-KNIFE-EDGE). The width is the area of the face against the length
//! of its outline. The outline comes from the mesh of the face and not from its B-rep edges: an
//! edge has only its ends and its middle, so the length of an arc, a whole circle (both ends at one
//! point) or a free curve cannot be read from it.
//! Provenance: our own geometry on the B-rep of machinability's reader.

use crate::topo::cluster;
use machinability::brep::Face;
use machinability::geom::{V, len, sub};
use std::collections::BTreeMap;

/// Mesh points closer than this are one point (mm): a reader may give a seam its points twice.
const WELD: f64 = 1e-5;

/// The outline of the mesh of `f`: its sides, each with its two (welded) points and its length.
fn outline(f: &Face) -> Option<Vec<((usize, usize), f64)>> {
    let key = |v: &V| v.map(|x| (x / WELD).round() as i64);
    let mut ids: BTreeMap<[i64; 3], usize> = BTreeMap::new();
    let welded: Vec<usize> = f
        .vertices
        .iter()
        .map(|v| {
            let next = ids.len();
            *ids.entry(key(v)).or_insert(next)
        })
        .collect();
    // Each side of a triangle: how many triangles have it, and its length.
    let mut sides: BTreeMap<(usize, usize), (usize, f64)> = BTreeMap::new();
    for t in &f.triangles {
        let mut w = [0; 3];
        for (k, i) in t.iter().enumerate() {
            w[k] = *welded.get(*i)?;
        }
        if w[0] == w[1] || w[1] == w[2] || w[2] == w[0] {
            continue;
        }
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            let length = len(sub(f.vertices[t[i]], f.vertices[t[j]]));
            let side = (w[i].min(w[j]), w[i].max(w[j]));
            sides.entry(side).or_insert((0, length)).0 += 1;
        }
    }
    // The outline is the sides that one triangle only has.
    Some(
        sides
            .into_iter()
            .filter(|(_, (n, _))| *n == 1)
            .map(|(side, (_, length))| (side, length))
            .collect(),
    )
}

/// The mean width in mm of the thin strip `f`, when it is under `limit`. With one closed outline (a
/// straight strip, a part of a ring) the outline is the two long sides and the two ends:
/// P = 2 L + 2 w and A = L w. With two (a whole ring, the land round a shaft) there are no ends:
/// P = 2 L.
pub fn strip_under(f: &Face, limit: f64) -> Option<f64> {
    if !(f.area.is_finite() && f.area > 0.0) {
        return None;
    }
    let rim = outline(f)?;
    let length: f64 = rim.iter().map(|(_, l)| l).sum();
    // The width without ends is the least it can be, so a wide face stops here.
    let mut width = 2.0 * f.area / length;
    if !(width.is_finite() && width < limit) {
        return None;
    }
    let joined = |i: usize, j: usize| {
        let ((a, b), (c, d)) = (rim[i].0, rim[j].0);
        a == c || a == d || b == c || b == d
    };
    if cluster(rim.len(), joined).len() == 1 {
        // A face more compact than a square has no long side: it reads as a square.
        let disc = (length * length - 16.0 * f.area).max(0.0);
        width = (length - disc.sqrt()) / 4.0;
    }
    (width < limit).then_some(width)
}
