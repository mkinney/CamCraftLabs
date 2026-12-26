//! Solids of flat faces written as STEP, so that the plugin's reader makes the mesh of them: an outline
//! drawn along y, and a rectangular tray (CamCraftLabs#1365).
//! Provenance: our own test geometry; the entities are those of ISO 10303-42.

#[path = "../../../machinability-web/tests/stepgen/mod.rs"]
#[allow(dead_code)] // each test file compiles the module for itself
mod stepgen;

use std::collections::BTreeMap;
use stepgen::{P, Step};

pub type Loops = Vec<Vec<P>>;

/// The STEP of a solid of flat faces, each of loops of points, the outer one counter-clockwise from
/// outside, turned by `turn` degrees about y.
pub fn solid_step(faces: &[Loops], turn: f64) -> String {
    let (sn, cs) = turn.to_radians().sin_cos();
    let at = |p: P| [p[0] * cs + p[2] * sn, p[1], p[2] * cs - p[0] * sn];
    let key = |p: P| p.map(|x| (x * 1e5).round() as i64);
    let mut s = Step::new();
    let mut ends = BTreeMap::new();
    let mut edges = BTreeMap::new();
    let mut out = Vec::new();
    for f in faces {
        let mut loops = Vec::new();
        for l in f {
            let l: Vec<P> = l.iter().map(|&p| at(p)).collect();
            let mut lp = Vec::new();
            for (k, &a) in l.iter().enumerate() {
                let b = l[(k + 1) % l.len()];
                let va = *ends.entry(key(a)).or_insert_with(|| s.vertex(a));
                let vb = *ends.entry(key(b)).or_insert_with(|| s.vertex(b));
                if let Some(&e) = edges.get(&(key(b), key(a))) {
                    lp.push((e, false));
                } else {
                    let e = s.line(va, vb);
                    edges.insert((key(a), key(b)), e);
                    lp.push((e, true));
                }
            }
            loops.push(lp);
        }
        let l: Vec<P> = f[0].iter().map(|&p| at(p)).collect();
        let mut n = [0.0; 3];
        for (k, a) in l.iter().enumerate() {
            let b = l[(k + 1) % l.len()];
            for (i, sum) in n.iter_mut().enumerate() {
                let (j, m) = ((i + 1) % 3, (i + 2) % 3);
                *sum += a[j] * b[m] - a[m] * b[j];
            }
        }
        let d = |v: P| {
            let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            v.map(|x| x / l)
        };
        let x = d([l[1][0] - l[0][0], l[1][1] - l[0][1], l[1][2] - l[0][2]]);
        let plane = s.plane(l[0], d(n), x);
        let refs: Vec<&[(usize, bool)]> = loops.iter().map(Vec::as_slice).collect();
        out.push(s.face_with_holes(plane, true, &refs));
    }
    s.text(&out)
}

/// The faces of the counter-clockwise outline of (x, z) points drawn from y 0 to `y`.
pub fn prism(o: &[[f64; 2]], y: f64) -> Vec<Loops> {
    let mut faces = Vec::new();
    for (e, p) in o.iter().enumerate() {
        let q = o[(e + 1) % o.len()];
        let at = |p: &[f64; 2], y: f64| [p[0], y, p[1]];
        faces.push(vec![vec![at(p, 0.0), at(p, y), at(&q, y), at(&q, 0.0)]]);
    }
    faces.push(vec![o.iter().map(|p| [p[0], 0.0, p[1]]).collect()]);
    faces.push(vec![o.iter().rev().map(|p| [p[0], y, p[1]]).collect()]);
    faces
}

/// A tray with a solid floor: the outline (offset, z) from the floor's underside to its top.
pub fn tray(o: &[[f64; 2]], ax: f64, ay: f64) -> Vec<Loops> {
    let at = |p: [f64; 2], k: usize| {
        let s = [[1.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0]][k % 4];
        [s[0] * (ax + p[0]), s[1] * (ay + p[0]), p[1]]
    };
    let ring = |p: [f64; 2], back: bool| -> Vec<P> {
        let mut l: Vec<P> = (0..4).map(|k| at(p, k)).collect();
        if back {
            l.reverse();
        }
        l
    };
    let mut faces = vec![vec![ring(o[0], true)], vec![ring(o[o.len() - 1], false)]];
    for w in o.windows(2) {
        let (p, q) = (w[0], w[1]);
        if (p[1] - q[1]).abs() < 1e-9 {
            // Down where it runs out, up where it runs in.
            let out = q[0] > p[0];
            let (big, small) = if out { (q, p) } else { (p, q) };
            faces.push(vec![ring(big, out), ring(small, !out)]);
        } else {
            for k in 0..4 {
                faces.push(vec![vec![at(p, k), at(p, k + 1), at(q, k + 1), at(q, k)]]);
            }
        }
    }
    faces
}
