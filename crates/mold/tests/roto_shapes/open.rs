//! Test boxes whose two skins are joined (CamCraftLabs#618): the closed box with one edge from
//! its outside skin to its inside skin, and the box cut open at the top as a bin, its two skins
//! joined at the rim. Our own code.
#![allow(dead_code)]

use super::{Builder, Skin, cross, hollow_box, len, sub};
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
        normals: None,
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

/// `bin` (from `open_bin`) made shallower: points above `KEEP` mm moved down so that its rim is
/// at `height`; the bottom rounds stay as they were. Face areas follow.
pub fn shallow(bin: &Brep, height: f64) -> Brep {
    const KEEP: f64 = 20.0;
    let top = bin
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter().map(|v| v[2]))
        .fold(f64::MIN, f64::max);
    let k = (height - KEEP) / (top - KEEP);
    let z = |v: [f64; 3]| {
        if v[2] > KEEP {
            [v[0], v[1], KEEP + (v[2] - KEEP) * k]
        } else {
            v
        }
    };
    let mut b = bin.clone();
    for f in &mut b.faces {
        for v in &mut f.vertices {
            *v = z(*v);
        }
        f.area = f
            .triangles
            .iter()
            .map(|t| {
                let (a, b, c) = (f.vertices[t[0]], f.vertices[t[1]], f.vertices[t[2]]);
                let (u, w) = (sub(b, a), sub(c, a));
                len(cross(u, w)) / 2.0
            })
            .sum();
    }
    for e in &mut b.edges {
        (e.a, e.b, e.mid) = (z(e.a), z(e.b), z(e.mid));
    }
    b
}

/// `bin` with a closed void in its 4 mm floor (a hollow boss or a foam pocket): a 40 x 40 x 2 mm
/// skin looking into it, joined to nothing else.
pub fn with_void(bin: &Brep) -> Brep {
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for v in bin.faces.iter().flat_map(|f| f.vertices.iter()) {
        for i in 0..2 {
            lo[i] = lo[i].min(v[i]);
            hi[i] = hi[i].max(v[i]);
        }
    }
    let c = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let pts: Vec<[f64; 2]> = [[-20.0, -20.0], [20.0, -20.0], [20.0, 20.0], [-20.0, 20.0]]
        .iter()
        .map(|p| [c[0] + p[0], c[1] + p[1]])
        .collect();
    let mut v = Builder::default();
    v.skin(&Skin {
        pts: &pts,
        radius: &[2.0; 4],
        z: (1.0, 3.0),
        round: 0.5,
        dome: 0.0,
        split: f64::MAX,
        inside: true,
    });
    let void = v.brep();
    let mut b = bin.clone();
    let n = b.faces.len();
    for mut f in void.faces {
        f.id += n;
        b.faces.push(f);
    }
    for mut e in void.edges {
        e.faces = e.faces.iter().map(|f| f + n).collect();
        b.edges.push(e);
    }
    b
}
