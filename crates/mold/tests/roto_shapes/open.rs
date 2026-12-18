//! Test boxes whose two skins are joined (CamCraftLabs#618): the closed box with one edge from
//! its outside skin to its inside skin, and the box cut open at the top as a bin, its two skins
//! joined at the rim. Our own code.
#![allow(dead_code)]

use super::hollow_box;
use machinability::brep::{Brep, Edge};

/// The height (mm) above which `open_bin` cuts the box: the top rounds and caps of both skins
/// lie above it, the sides below.
const CUT: f64 = 190.0;

/// The faces of the outside skin of `hollow_box`, which is built first: face 0 and the faces
/// joined to it by edges, `0..outer_count`.
pub fn outer_count(b: &Brep) -> usize {
    let mut seen = vec![false; b.faces.len()];
    let mut todo = vec![0];
    while let Some(f) = todo.pop() {
        if std::mem::replace(&mut seen[f], true) {
            continue;
        }
        for e in &b.edges {
            if let [x, y] = e.faces.as_slice() {
                if *x == f && !seen[*y] {
                    todo.push(*y);
                } else if *y == f && !seen[*x] {
                    todo.push(*x);
                }
            }
        }
    }
    let k = seen.iter().filter(|s| **s).count();
    assert!(
        seen[..k].iter().all(|s| *s),
        "the outside skin is built first"
    );
    k
}

fn join(b: &mut Brep, f: usize, g: usize) {
    let p = b.faces[f].vertices[0];
    b.edges.push(Edge {
        faces: vec![f, g],
        line: true,
        a: p,
        b: p,
        mid: p,
    });
}

/// `hollow_box(r, rib, dome)` with one more edge, from the first side of the outside skin to the
/// first side of the inside skin.
pub fn joined_box(r: f64, rib: f64, dome: f64) -> Brep {
    let mut b = hollow_box(r, rib, dome);
    let k = outer_count(&b);
    join(&mut b, 0, k);
    b
}

/// `hollow_box(r, rib, dome)` cut open at the top: the faces above `CUT` left out, and each side
/// of the outside skin joined to a side of the inside skin at the rim. Also the ids of
/// the outside skin's faces that are left.
pub fn open_bin(r: f64, rib: f64, dome: f64) -> (Brep, Vec<usize>) {
    let b = hollow_box(r, rib, dome);
    let k = outer_count(&b);
    let keep: Vec<bool> = b
        .faces
        .iter()
        .map(|f| f.vertices.iter().any(|v| v[2] < CUT))
        .collect();
    let mut new_id = vec![usize::MAX; b.faces.len()];
    let mut faces = Vec::new();
    for (i, mut f) in b.faces.into_iter().enumerate() {
        if keep[i] {
            new_id[i] = faces.len();
            f.id = faces.len();
            faces.push(f);
        }
    }
    let edges = b
        .edges
        .into_iter()
        .filter(|e| e.faces.iter().all(|&f| keep[f]))
        .map(|mut e| {
            e.faces = e.faces.iter().map(|&f| new_id[f]).collect();
            e
        })
        .collect();
    let mut bin = Brep {
        volume: b.volume,
        faces,
        edges,
    };
    // Each outline piece makes three faces (side, top round, bottom round); the sides are
    // every third face of each skin. The inside outline can have fewer pieces.
    for i in (0..k).step_by(3).filter(|i| k + i < keep.len()) {
        if keep[i] && keep[k + i] {
            join(&mut bin, new_id[i], new_id[k + i]);
        }
    }
    let outside = (0..k).filter(|&i| keep[i]).map(|i| new_id[i]).collect();
    (bin, outside)
}
