//! Parts from one closed outline, turned about z or drawn along y, one face per outline edge, for the
//! wall-variation tests (CamCraftLabs#1183).
//! Provenance: our own test geometry.

#![allow(dead_code)] // each test file compiles the module for itself
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, len, sub};

/// A face of triangles, each wound to look out of the part.
fn face(id: usize, tris: &[[V; 3]]) -> Face {
    let area = |t: &[V; 3]| len(cross(sub(t[1], t[0]), sub(t[2], t[0]))) / 2.0;
    let mut f = Face {
        id,
        kind: "plane".into(),
        area: tris.iter().map(area).sum(),
        normal: [0.0, 0.0, 1.0],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices: Vec::new(),
        triangles: Vec::new(),
    };
    for t in tris {
        let at = f.vertices.len();
        f.vertices.extend(t);
        f.triangles.push([at, at + 1, at + 2]);
    }
    f
}

/// The part of `faces`. A part inside out is a mistake of the test: the check finds no wall in it.
fn part(faces: Vec<Face>) -> Brep {
    let six = |f: &Face| -> f64 {
        let corner = |t: &[usize; 3], k: usize| f.vertices[t[k]];
        let of = |t| dot(corner(t, 0), cross(corner(t, 1), corner(t, 2)));
        f.triangles.iter().map(of).sum()
    };
    let volume = faces.iter().map(six).sum::<f64>() / 6.0;
    assert!(volume > 0.0, "the outline runs clockwise");
    Brep {
        volume,
        faces,
        edges: Vec::new(),
    }
}

/// The counter-clockwise outline of (radius, z) points turned about z in `steps`.
pub fn turned(outline: &[[f64; 2]], steps: usize) -> Brep {
    let at = |p: [f64; 2], k: usize| -> V {
        let a = std::f64::consts::TAU * (k % steps) as f64 / steps as f64;
        [p[0] * a.cos(), p[0] * a.sin(), p[1]]
    };
    let mut faces = Vec::new();
    for (e, &p) in outline.iter().enumerate() {
        let q = outline[(e + 1) % outline.len()];
        let mut tris = Vec::new();
        for k in 0..steps {
            let (a, b, c, d) = (at(p, k), at(p, k + 1), at(q, k + 1), at(q, k));
            tris.extend([[a, b, c], [a, c, d]]);
        }
        faces.push(face(e, &tris));
    }
    part(faces)
}

/// The counter-clockwise outline of (x, z) points drawn from y 0 to `long`.
pub fn prism(outline: &[[f64; 2]], long: f64) -> Brep {
    let at = |p: [f64; 2], y: f64| -> V { [p[0], y, p[1]] };
    let mut faces = Vec::new();
    for (e, &p) in outline.iter().enumerate() {
        let q = outline[(e + 1) % outline.len()];
        let (a, b, c, d) = (at(p, 0.0), at(q, 0.0), at(q, long), at(p, long));
        faces.push(face(e, &[[a, c, b], [a, d, c]]));
    }
    let mut near = Vec::new();
    let mut far = Vec::new();
    for [u, v, w] in ears(outline) {
        near.push([at(u, 0.0), at(v, 0.0), at(w, 0.0)]);
        far.push([at(u, long), at(w, long), at(v, long)]);
    }
    faces.push(face(outline.len(), &near));
    faces.push(face(outline.len() + 1, &far));
    part(faces)
}

/// The triangles of a closed counter-clockwise outline, cut off ear by ear.
fn ears(outline: &[[f64; 2]]) -> Vec<[[f64; 2]; 3]> {
    let turn = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let mut left = outline.to_vec();
    let mut out = Vec::new();
    while left.len() > 2 {
        let n = left.len();
        let corner = |k: usize| [left[(k + n - 1) % n], left[k], left[(k + 1) % n]];
        let is_ear = |k: &usize| {
            let [a, b, c] = corner(*k);
            let holds = |p: [f64; 2]| {
                let sides = [turn(a, b, p), turn(b, c, p), turn(c, a, p)];
                ![a, b, c].contains(&p) && sides.iter().all(|s| *s >= -1e-9)
            };
            turn(a, b, c) > 1e-9 && !left.iter().any(|&p| holds(p))
        };
        let k = (0..n)
            .find(is_ear)
            .expect("an outline that does not cross itself");
        out.push(corner(k));
        left.remove(k);
    }
    out
}
