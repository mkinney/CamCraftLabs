//! A block as SolidCraft lists it, for the tests of `check-part`.
//! Provenance: our own geometry.

use moldability_plugin::direct::Listed;
use serde_json::{Value, json};

const SIZE: [f64; 3] = [40.0, 30.0, 10.0];

/// A block from the origin as SolidCraft lists it: six flat faces, two triangles each, in the order
/// of the faces.
pub fn block() -> Listed {
    let corner = |i: usize| [0, 1, 2].map(|k| if i >> k & 1 == 1 { SIZE[k] } else { 0.0 });
    // The corners of each side, right-handed outwards.
    let sides: [([usize; 4], [f64; 3]); 6] = [
        ([0, 2, 3, 1], [0.0, 0.0, -1.0]),
        ([4, 5, 7, 6], [0.0, 0.0, 1.0]),
        ([0, 1, 5, 4], [0.0, -1.0, 0.0]),
        ([2, 6, 7, 3], [0.0, 1.0, 0.0]),
        ([0, 4, 6, 2], [-1.0, 0.0, 0.0]),
        ([1, 3, 7, 5], [1.0, 0.0, 0.0]),
    ];
    let mid = |a: [f64; 3], b: [f64; 3]| [0, 1, 2].map(|k| (a[k] + b[k]) / 2.0);
    let dist = |a: [f64; 3], b: [f64; 3]| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt();
    let (mut faces, mut triangles, mut edges) = (Vec::new(), Vec::new(), Vec::new());
    for (i, (q, n)) in sides.iter().enumerate() {
        let c = q.map(corner);
        faces.push(json!({
            "index": i, "name": format!("Block:{i}"), "surface_type": "plane", "exact": true,
            "area": dist(c[0], c[1]) * dist(c[1], c[2]), "plane_normal": n,
            "centroid": mid(c[0], c[2]), "point": mid(c[0], c[2])
        }));
        triangles.push(json!([q[0], q[1], q[2]]));
        triangles.push(json!([q[0], q[2], q[3]]));
        for k in 0..4 {
            let (a, b) = (q[k], q[(k + 1) % 4]);
            if a < b {
                let (a, b) = (corner(a), corner(b));
                edges.push(json!({"start": a, "end": b, "mid": mid(a, b), "length": dist(a, b)}));
            }
        }
    }
    let positions: Vec<Value> = (0..8).map(|i| json!(corner(i))).collect();
    Listed {
        faces: json!({ "faces": faces }),
        edges: json!({ "edges": edges }),
        mesh: json!({"positions": positions, "triangles": triangles}),
    }
}
