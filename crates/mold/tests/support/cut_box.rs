//! A box with boxes cut out of it, as a closed mesh (CamCraftLabs#961).
//! Provenance: our own test parts.

use machinability::brep::{Brep, Face};

pub type P = [f64; 3];
pub const UP: P = [0.0, 0.0, 1.0];

pub fn face(id: usize, vertices: Vec<P>, triangles: Vec<[usize; 3]>) -> Face {
    Face {
        id,
        kind: "other".into(),
        area: 0.0,
        normal: UP,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices,
        triangles,
    }
}

pub fn brep(faces: Vec<Face>) -> Brep {
    Brep {
        volume: 0.0,
        faces,
        edges: Vec::new(),
    }
}

/// A box from the origin to `size`, less the boxes `cuts`: every cell between the cut planes is
/// full or empty, and a full cell has a square on each side that is not full.
pub fn cut_box(size: P, cuts: &[(P, P)]) -> Brep {
    let planes: Vec<Vec<f64>> = (0..3)
        .map(|k| {
            let mut v = vec![0.0, size[k]];
            v.extend(cuts.iter().flat_map(|(a, b)| [a[k], b[k]]));
            v.retain(|x| (0.0..=size[k]).contains(x));
            v.sort_by(f64::total_cmp);
            v.dedup();
            v
        })
        .collect();
    let full = |c: [i64; 3]| {
        let mut mid = [0.0; 3];
        for k in 0..3 {
            if c[k] < 0 || c[k] as usize + 1 >= planes[k].len() {
                return false;
            }
            mid[k] = (planes[k][c[k] as usize] + planes[k][c[k] as usize + 1]) / 2.0;
        }
        !cuts
            .iter()
            .any(|(a, b)| (0..3).all(|k| mid[k] > a[k] && mid[k] < b[k]))
    };
    let mut faces = Vec::new();
    let n = [0, 1, 2].map(|k| planes[k].len() as i64 - 1);
    for x in 0..n[0] {
        for y in 0..n[1] {
            for z in 0..n[2] {
                let c = [x, y, z];
                for k in 0..3 {
                    for side in [0, 1i64] {
                        let mut next = c;
                        next[k] += 2 * side - 1;
                        if !full(c) || full(next) {
                            continue;
                        }
                        let (u, v) = ((k + 1) % 3, (k + 2) % 3);
                        let at = |du: i64, dv: i64| {
                            let mut p = [0.0; 3];
                            p[k] = planes[k][(c[k] + side) as usize];
                            p[u] = planes[u][(c[u] + du) as usize];
                            p[v] = planes[v][(c[v] + dv) as usize];
                            p
                        };
                        let mut q = vec![at(0, 0), at(1, 0), at(1, 1), at(0, 1)];
                        if side == 0 {
                            q.reverse();
                        }
                        faces.push(face(faces.len(), q, vec![[0, 1, 2], [0, 2, 3]]));
                    }
                }
            }
        }
    }
    brep(faces)
}
