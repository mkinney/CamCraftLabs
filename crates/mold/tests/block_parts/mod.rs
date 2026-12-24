//! Parts built of upright blocks, for the MOLD-WALL-VAR tests of feet, ribs and notches
//! (CamCraftLabs#1100): blocks are added and cut away in turn, and the mesh is that of the grid of
//! all their sides, so it is closed and no corner lies inside an edge.
//! Provenance: our own test geometry.
use machinability::brep::{Brep, Face};
use machinability::geom::V;
use std::collections::{BTreeMap, BTreeSet};

/// A block from one corner to the other, added (true) or cut away (false).
pub type Block = (bool, V, V);

type Cell = [usize; 3];

/// The part that `blocks` leave, each applied after the ones before it.
pub fn blocks(blocks: &[Block]) -> Brep {
    // The lines of the grid along each axis.
    let lines: [Vec<f64>; 3] = [0, 1, 2].map(|k| {
        let mut x: Vec<f64> = blocks.iter().flat_map(|b| [b.1[k], b.2[k]]).collect();
        x.sort_by(f64::total_cmp);
        x.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        x
    });
    let size = [0, 1, 2].map(|k| lines[k].len() - 1);
    let full = |c: Cell| {
        let m = [0, 1, 2].map(|k| (lines[k][c[k]] + lines[k][c[k] + 1]) / 2.0);
        let holds = |b: &&Block| (0..3).all(|k| b.1[k] < m[k] && m[k] < b.2[k]);
        blocks.iter().rev().find(holds).is_some_and(|b| b.0)
    };
    // The free sides of the cells, by axis, way and place: each plane falls into its faces.
    let mut planes: BTreeMap<(usize, bool, usize), BTreeSet<Cell>> = BTreeMap::new();
    let mut volume = 0.0;
    let cells = (0..size[0])
        .flat_map(|x| (0..size[1]).flat_map(move |y| (0..size[2]).map(move |z| [x, y, z])));
    for c in cells.filter(|&c| full(c)) {
        let side = |k: usize| lines[k][c[k] + 1] - lines[k][c[k]];
        volume += side(0) * side(1) * side(2);
        for k in 0..3 {
            let mut next = [c, c];
            next[1][k] += 1;
            if c[k] + 1 == size[k] || !full(next[1]) {
                planes.entry((k, true, c[k])).or_default().insert(c);
            }
            next[0][k] = c[k].saturating_sub(1);
            if c[k] == 0 || !full(next[0]) {
                planes.entry((k, false, c[k])).or_default().insert(c);
            }
        }
    }
    let mut faces: Vec<Face> = Vec::new();
    for ((k, up, _), mut left) in planes {
        while let Some(first) = left.pop_first() {
            let mut todo = vec![first];
            let mut f = plane(faces.len(), k, up);
            while let Some(c) = todo.pop() {
                quad(&mut f, &lines, c, (k, up));
                for j in (0..3).filter(|&j| j != k) {
                    for at in [Some(c[j] + 1), c[j].checked_sub(1)].into_iter().flatten() {
                        let mut next = c;
                        next[j] = at;
                        if left.remove(&next) {
                            todo.push(next);
                        }
                    }
                }
            }
            faces.push(f);
        }
    }
    Brep {
        volume,
        faces,
        edges: Vec::new(),
    }
}

fn plane(id: usize, k: usize, up: bool) -> Face {
    let mut normal = [0.0; 3];
    normal[k] = if up { 1.0 } else { -1.0 };
    Face {
        tolerance: 0.0,
        id,
        kind: "plane".into(),
        area: 0.0,
        normal,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices: Vec::new(),
        triangles: Vec::new(),
    }
}

/// Adds the side of cell `c` across axis `k` to `f`, turned to its normal.
fn quad(f: &mut Face, lines: &[Vec<f64>; 3], c: Cell, (k, up): (usize, bool)) {
    let (i, j) = ((k + 1) % 3, (k + 2) % 3);
    let corner = |di: usize, dj: usize| {
        let mut v = [0.0; 3];
        v[k] = lines[k][c[k] + usize::from(up)];
        v[i] = lines[i][c[i] + di];
        v[j] = lines[j][c[j] + dj];
        v
    };
    let mut q = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
    if !up {
        q.reverse();
    }
    let at = f.vertices.len();
    f.vertices.extend(q);
    f.triangles.push([at, at + 1, at + 2]);
    f.triangles.push([at, at + 2, at + 3]);
    f.area += (lines[i][c[i] + 1] - lines[i][c[i]]) * (lines[j][c[j] + 1] - lines[j][c[j]]);
}
