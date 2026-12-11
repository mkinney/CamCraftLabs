//! Helpers of `mold make` (CamCraftLabs#234): the part's triangles for the shot and clamp sums,
//! a point-in-part test, where the gate and the vent meet the part, and the dowel clearance
//! check. Provenance: our own code.

use crate::make::Cut;
use crate::mesh::Tri;
use machinability::brep::Brep;
use machinability::geom::V;

/// The part's triangles, in mm, for `fit::check`.
pub fn tris(brep: &Brep) -> Vec<Tri> {
    brep.faces
        .iter()
        .flat_map(|f| {
            f.triangles.iter().filter_map(|t| {
                Some([
                    *f.vertices.get(t[0])?,
                    *f.vertices.get(t[1])?,
                    *f.vertices.get(t[2])?,
                ])
            })
        })
        .collect()
}

/// True when `p` lies inside the closed mesh: a ray along a slightly tilted +Z crosses it an
/// odd number of times (the tilt keeps the ray off edges that line up with the axes).
pub fn inside(tris: &[Tri], p: V) -> bool {
    let d = [0.000_123_7, 0.000_271_3, 1.0];
    let mut n = 0;
    for t in tris {
        if ray_hits(p, d, t) {
            n += 1;
        }
    }
    n % 2 == 1
}

/// Möller-Trumbore: does the ray from `o` along `d` cross the triangle (t > 0)?
fn ray_hits(o: V, d: V, t: &Tri) -> bool {
    use machinability::geom::{cross, dot, sub};
    let (e1, e2) = (sub(t[1], t[0]), sub(t[2], t[0]));
    let h = cross(d, e2);
    let a = dot(e1, h);
    if a.abs() < 1e-14 {
        return false;
    }
    let f = 1.0 / a;
    let s = sub(o, t[0]);
    let u = f * dot(s, h);
    if !(0.0..=1.0).contains(&u) {
        return false;
    }
    let q = cross(s, e1);
    let v = f * dot(d, q);
    if v < 0.0 || u + v > 1.0 {
        return false;
    }
    f * dot(e2, q) > 1e-12
}

/// Where a gate (`sign` -1, the -X side) or a vent (+1, the +X side) meets the part at the
/// parting plane `p`: the part's extreme along X among its surface points of height p to
/// `top`, at the middle of the points that share that extreme, if that middle is on the part.
pub fn edge_point(brep: &Brep, tris: &[Tri], p: f64, top: f64, sign: f64) -> Option<V> {
    let pts: Vec<V> = brep
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter().copied())
        .filter(|v| v[2] >= p - 1e-9 && v[2] <= top + 1e-9)
        .collect();
    let ext = pts.iter().map(|v| sign * v[0]).fold(f64::MIN, f64::max);
    let at: Vec<&V> = pts.iter().filter(|v| sign * v[0] >= ext - 1e-3).collect();
    let first = **at.first()?;
    let (y0, y1) = at
        .iter()
        .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v[1]), b.max(v[1])));
    let mid = [first[0], (y0 + y1) / 2.0, p];
    let probe = [mid[0] - sign * 0.2, mid[1], p + ((top - p) / 2.0).min(0.1)];
    Some(if inside(tris, probe) { mid } else { first })
}

fn overlap_xy(a: (V, V), b: (V, V)) -> bool {
    (0..2).all(|k| a.0[k] < b.1[k] && b.0[k] < a.1[k])
}

/// A dowel hole must clear the cavity and every other cut, seen along the pull.
pub fn dowels_clear(cuts: &[Cut], cavity: (V, V)) -> Result<(), String> {
    for d in cuts.iter().filter(|c| c.rule == "MOLD-ALIGN") {
        let db = d.shape.bounds();
        let hits = overlap_xy(db, cavity)
            || cuts
                .iter()
                .filter(|c| c.rule != "MOLD-ALIGN")
                .any(|c| overlap_xy(db, c.shape.bounds()));
        if hits {
            return Err(format!(
                "mold make: a dowel hole at ({:.1}, {:.1}) meets the cavity or the feed system; the part is too close to the block's corner",
                (db.0[0] + db.1[0]) / 2.0,
                (db.0[1] + db.1[1]) / 2.0
            ));
        }
    }
    Ok(())
}
