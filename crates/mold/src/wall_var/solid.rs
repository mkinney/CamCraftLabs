//! MOLD-WALL-VAR (CamCraftLabs#1034): tells a main wall from a length through a solid part, by the
//! ball inside the part that touches both skins; and (CamCraftLabs#1068) tells the thick end of a
//! wall that rises behind a taper from the same length, by the pair of skins and the taper next
//! to it.
//! Provenance: our own geometry; the shares are our own choices.

use super::{LIKE_MOST, PARALLEL, Part};
use crate::sample::{Field, WALL_OPPOSITE, ball_fits, dist};
use machinability::brep::Brep;
use machinability::geom::{V, dot};
use std::collections::{BTreeMap, BTreeSet};

/// The thicknesses each face carries back to the face its rays meet, sorted: the two skins of a
/// wall face each other across it (CamCraftLabs#1053); and the pairs of faces that share an edge.
pub(super) struct Pairs {
    rays: BTreeMap<(usize, usize), Vec<f64>>,
    touch: BTreeSet<(usize, usize)>,
}

/// Two mesh vertices within this many mm are one point (our own choice: far below a sample).
const SAME_POINT: f64 = 1e-4;

/// The pairs of the field's rays, by the face they come from and the face they meet; and the
/// faces that share an edge: an edge of the B-rep, or two vertices of the mesh.
pub(super) fn pairs(field: &Field, brep: &Brep) -> Pairs {
    let mut rays: BTreeMap<(usize, usize), Vec<f64>> = BTreeMap::new();
    for (i, sm) in field.samples.iter().enumerate() {
        if let Some((t, f)) = field.ray[i] {
            rays.entry((sm.face, f)).or_default().push(t);
        }
    }
    for list in rays.values_mut() {
        list.sort_by(f64::total_cmp);
    }
    let key = |v: V| v.map(|x| (x / SAME_POINT).round() as i64);
    let mut at: BTreeMap<[i64; 3], BTreeSet<usize>> = BTreeMap::new();
    for f in &brep.faces {
        for &v in &f.vertices {
            at.entry(key(v)).or_default().insert(f.id);
        }
    }
    let mut shared: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for faces in at.values() {
        for &a in faces {
            for &b in faces.range(a + 1..) {
                *shared.entry((a, b)).or_default() += 1;
            }
        }
    }
    let mut touch: BTreeSet<(usize, usize)> = shared
        .into_iter()
        .filter(|&(_, n)| n >= 2)
        .map(|(k, _)| k)
        .collect();
    for e in &brep.edges {
        for &a in &e.faces {
            for &b in e.faces.iter().filter(|&&b| b > a) {
                touch.insert((a, b));
            }
        }
    }
    Pairs { rays, touch }
}

impl Pairs {
    /// True when faces `a` and `b` share an edge.
    fn touch(&self, a: usize, b: usize) -> bool {
        self.touch.contains(&(a.min(b), a.max(b)))
    }
}

/// True when the measure at sample `i` (thickness `t`) is the thick end of a wall that rises
/// behind a taper (CamCraftLabs#1068): every ray of the sample's face meets the face across at
/// this one thickness, within LIKE_MOST, so the two skins face each other across a wall of it; and
/// a leaning face next to the sample's face -- a taper, whose own rays are too angled for the wall
/// list, sharing an edge with it -- carries a ray of about the same thickness back to the skin the
/// region's rays meet. The pair is the wall; the taper says the region is the end of the wall it
/// rises from, not a length through a solid part. A taper elsewhere on the part leads no wall up
/// to this face and certifies nothing (review of CamCraftLabs#1080).
pub(super) fn behind_a_taper(p: &Part, i: usize, t: f64, pairs: &Pairs) -> bool {
    let f = p.field;
    let Some((_, g)) = f.ray[i] else {
        return false;
    };
    let face = f.samples[i].face;
    let one = pairs.rays.get(&(face, g)).is_some_and(|list| {
        let near = |t_o: f64| (t_o - t).abs() <= LIKE_MOST * t;
        list.first().is_some_and(|&t_o| near(t_o)) && list.last().is_some_and(|&t_o| near(t_o))
    });
    one && (0..f.samples.len()).any(|j| {
        let sm = &f.samples[j];
        (sm.face != face && sm.face != g)
            && f.facing[j] > PARALLEL
            && f.facing[j] <= WALL_OPPOSITE
            && f.ray[j].is_some_and(|(tj, gj)| gj == g && (tj - t).abs() <= LIKE_MOST * t)
            && pairs.touch(sm.face, face)
    })
}

/// In a main wall the inside ball reaches at least this share of the ray: it touches both skins.
/// Where it nowhere does, the ray is a length through a solid part (our own choice).
const FILLS: f64 = 0.9;

/// True when the region of (sample, thickness) is a wall: the inside ball fills it at one
/// sample or more, or fills the part right beside it. One is enough: in a part about as wide as
/// it is thick the ball fits only under the middle, where few samples are. The mesh decides, so
/// a stray sample does not pass: the ball of the field is too large on wide samples.
pub(super) fn is_wall(p: &Part, region: &[(usize, f64)]) -> bool {
    region.iter().any(|&(i, t)| fills(p, i, t)) || filled_beside(p, region)
}

/// True when the ball at sample `i` reaches the share FILLS of the thickness `t`.
fn fills(p: &Part, i: usize, t: f64) -> bool {
    let s = &p.field.samples[i];
    p.field.ball[i] >= FILLS * t && ball_fits(p.mesh, s.p, s.n, FILLS * t)
}

/// True when a ball that fills the thickness of the region touches the same skin beside it, not
/// farther than its own radius, at any sample spacing. A thick edge behind a taper is such a wall:
/// its end face keeps the ball out of the narrow edge, and the ball sits under the taper. The ball
/// must fill the region's thickness and not only the wall where it is: a thin wall beside a solid
/// length does not make the length a wall.
fn filled_beside(p: &Part, region: &[(usize, f64)]) -> bool {
    let f = p.field;
    let least = region.iter().map(|r| r.1).fold(f64::MAX, f64::min);
    (0..f.samples.len())
        .filter(|&j| f.ball[j] >= FILLS * least && region.iter().all(|r| r.0 != j))
        .any(|j| {
            let s = &f.samples[j];
            // The thinnest measure of the region that the ball at `j` is beside.
            let t = region
                .iter()
                .filter(|&&(i, t)| {
                    let o = &f.samples[i];
                    dot(o.n, s.n) >= -PARALLEL && dist(o.p, s.p) <= t / 2.0
                })
                .map(|r| r.1)
                .fold(f64::MAX, f64::min);
            t < f64::MAX && fills(p, j, t)
        })
}
