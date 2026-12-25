//! A block with every one of its twelve edges broken by a chamfer at 45 degrees (CamCraftLabs#1293),
//! as B-rep facts with a mesh. All sizes in mm.
//! Provenance: our own geometry.
#![allow(dead_code)]

use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, cross, dot, len, sub, unit};

/// A flat face through `points`, which are its corners in order, that looks along `normal`.
fn flat(faces: &mut Vec<Face>, normal: V, mut points: Vec<V>) {
    let turn = |p: &[V], i: usize| cross(sub(p[i], p[0]), sub(p[i + 1], p[0]));
    if dot(turn(&points, 1), normal) < 0.0 {
        points.reverse();
    }
    let inner = 1..points.len() - 1;
    faces.push(Face {
        id: faces.len(),
        kind: "plane".into(),
        area: inner.clone().map(|i| len(turn(&points, i)) / 2.0).sum(),
        normal: unit(normal),
        origin: Some(points[0]),
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        triangles: inner.map(|i| [0, i, i + 1]).collect(),
        vertices: points,
    });
}

/// The block of the sizes `size`, with chamfers that take `c` off each side.
pub fn block(size: V, c: f64) -> Brep {
    let half = size.map(|x| x / 2.0);
    let mut faces = Vec::new();
    for k in 0..3 {
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        let at = |a: f64, b: f64, d: f64| {
            let mut p = [0.0; 3];
            (p[k], p[i], p[j]) = (a, b, d);
            p
        };
        let (hi, hj) = (half[i] - c, half[j] - c);
        for s in [-1.0, 1.0] {
            let x = s * half[k];
            let side = vec![
                at(x, -hi, -hj),
                at(x, hi, -hj),
                at(x, hi, hj),
                at(x, -hi, hj),
            ];
            flat(&mut faces, at(s, 0.0, 0.0), side);
            // The chamfer between this side and the next one, along the third axis.
            for t in [-1.0, 1.0] {
                let (inner, y) = (s * (half[k] - c), t * half[i]);
                let edge = vec![
                    at(x, t * hi, -hj),
                    at(x, t * hi, hj),
                    at(inner, y, hj),
                    at(inner, y, -hj),
                ];
                flat(&mut faces, at(s, t, 0.0), edge);
            }
        }
    }
    for n in 0..8 {
        let s = [0, 1, 2].map(|k| if n >> k & 1 == 1 { 1.0 } else { -1.0 });
        let on = |k: usize| {
            let mut p = [0, 1, 2].map(|m| s[m] * (half[m] - c));
            p[k] = s[k] * half[k];
            p
        };
        flat(&mut faces, s, vec![on(0), on(1), on(2)]);
    }
    let edges = edges(&faces);
    let volume = faces
        .iter()
        .map(|f| f.area * dot(f.normal, f.vertices[0]) / 3.0);
    let volume = volume.sum();
    Brep {
        volume,
        faces,
        edges,
    }
}

/// An edge where two faces have two corners in common.
fn edges(faces: &[Face]) -> Vec<Edge> {
    let mut out = Vec::new();
    for (n, f) in faces.iter().enumerate() {
        for g in &faces[n + 1..] {
            let shared = |v: &&V| g.vertices.iter().any(|w| len(sub(**v, *w)) < 1e-9);
            let both: Vec<V> = f.vertices.iter().filter(shared).copied().collect();
            if let [a, b] = both[..] {
                out.push(Edge {
                    faces: vec![f.id, g.id],
                    line: true,
                    a,
                    b,
                    mid: [0, 1, 2].map(|k| (a[k] + b[k]) / 2.0),
                    normals: None,
                });
            }
        }
    }
    out
}
