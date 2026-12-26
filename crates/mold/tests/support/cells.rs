//! Solids made of the filled cells of a grid, straight or turned about z, so that a cup, a box or a channel
//! can have openings (CamCraftLabs#1365).
//! Provenance: our own test geometry.

use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, len, sub};
use std::collections::BTreeMap;

/// The grid lines of each axis, sorted. On a turned grid they are the radius, the angle in degrees and z.
pub struct Grid {
    pub lines: [Vec<f64>; 3],
    pub turned: bool,
}

impl Grid {
    pub fn new(mut lines: [Vec<f64>; 3], turned: bool) -> Grid {
        for l in &mut lines {
            l.sort_by(f64::total_cmp);
            l.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        }
        Grid { lines, turned }
    }

    fn at(&self, k: [usize; 3]) -> V {
        let [a, b, c] = [0, 1, 2].map(|i| self.lines[i][k[i]]);
        if self.turned {
            let (sin, cos) = (b % 360.0).to_radians().sin_cos();
            [a * cos, a * sin, c]
        } else {
            [a, b, c]
        }
    }

    /// The solid of the cells whose middle is `full`: one face for each side of each grid line.
    pub fn solid(&self, full: impl Fn(V) -> bool) -> Brep {
        let n = [0, 1, 2].map(|i| self.lines[i].len() - 1);
        let is = |k: [usize; 3]| {
            full([0, 1, 2].map(|i| (self.lines[i][k[i]] + self.lines[i][k[i] + 1]) / 2.0))
        };
        let mut sides: BTreeMap<(usize, usize, bool), Vec<[V; 3]>> = BTreeMap::new();
        for cell in 0..n[0] * n[1] * n[2] {
            let k = [cell % n[0], cell / n[0] % n[1], cell / n[0] / n[1]];
            if !is(k) {
                continue;
            }
            for axis in 0..3 {
                for high in [false, true] {
                    let round = self.turned && axis == 1;
                    let next = match (high, k[axis]) {
                        (true, at) if at + 1 < n[axis] => Some(at + 1),
                        (false, at) if at > 0 => Some(at - 1),
                        (true, _) if round => Some(0),
                        (false, _) if round => Some(n[axis] - 1),
                        _ => None,
                    };
                    let mut beside = k;
                    if next.is_some_and(|at| {
                        beside[axis] = at;
                        is(beside)
                    }) {
                        continue;
                    }
                    let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                    let corner = |du: usize, dv: usize| {
                        let mut c = k;
                        c[axis] += usize::from(high);
                        c[u] += du;
                        c[v] += dv;
                        self.at(c)
                    };
                    let q = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
                    let tris = if high {
                        [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]
                    } else {
                        [[q[0], q[2], q[1]], [q[0], q[3], q[2]]]
                    };
                    let line = k[axis] + usize::from(high);
                    sides.entry((axis, line, high)).or_default().extend(tris);
                }
            }
        }
        part(sides.into_values())
    }
}

fn part(sides: impl Iterator<Item = Vec<[V; 3]>>) -> Brep {
    let mut volume = 0.0;
    let mut faces = Vec::new();
    for (id, tris) in sides.enumerate() {
        let mut f = Face {
            id,
            kind: "plane".into(),
            area: 0.0,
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
            volume += dot(t[0], cross(t[1], t[2])) / 6.0;
            f.area += len(cross(sub(t[1], t[0]), sub(t[2], t[0]))) / 2.0;
            let at = f.vertices.len();
            f.vertices.extend(t);
            f.triangles.push([at, at + 1, at + 2]);
        }
        faces.push(f);
    }
    assert!(volume > 0.0, "a solid inside out");
    Brep {
        volume,
        faces,
        edges: Vec::new(),
    }
}
