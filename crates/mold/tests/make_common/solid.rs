//! A point-in-solid test on a reader output, for the void test of the stored molds.
//! Provenance: our own code.

use machinability::brep::Brep;

type V = [f64; 3];

/// The triangles of a reader output, bucketed by their shadow on a grid of `cell` mm, for
/// vertical ray parity.
pub struct Solid {
    tris: Vec<[V; 3]>,
    lo: [f64; 2],
    cell: f64,
    n: [usize; 2],
    buckets: Vec<Vec<usize>>,
}

impl Solid {
    pub fn new(b: &Brep) -> Solid {
        let tris: Vec<[V; 3]> = b
            .faces
            .iter()
            .flat_map(|f| {
                f.triangles
                    .iter()
                    .map(|t| [f.vertices[t[0]], f.vertices[t[1]], f.vertices[t[2]]])
            })
            .collect();
        let (lo, hi) = b.bbox();
        let cell = 2.0;
        let n = [
            ((hi[0] - lo[0]) / cell) as usize + 1,
            ((hi[1] - lo[1]) / cell) as usize + 1,
        ];
        let mut buckets = vec![Vec::new(); n[0] * n[1]];
        for (i, t) in tris.iter().enumerate() {
            let xs = t.iter().map(|p| p[0]);
            let ys = t.iter().map(|p| p[1]);
            let (x0, x1) = (
                xs.clone().fold(f64::MAX, f64::min),
                xs.fold(f64::MIN, f64::max),
            );
            let (y0, y1) = (
                ys.clone().fold(f64::MAX, f64::min),
                ys.fold(f64::MIN, f64::max),
            );
            let c = |v: f64, l: f64, k: usize| (((v - l) / cell).max(0.0) as usize).min(n[k] - 1);
            for a in c(x0, lo[0], 0)..=c(x1, lo[0], 0) {
                for b in c(y0, lo[1], 1)..=c(y1, lo[1], 1) {
                    buckets[a * n[1] + b].push(i);
                }
            }
        }
        Solid {
            tris,
            lo: [lo[0], lo[1]],
            cell,
            n,
            buckets,
        }
    }

    /// Odd number of crossings of the ray from `p` straight up.
    pub fn contains(&self, p: V) -> bool {
        let (fx, fy) = (
            (p[0] - self.lo[0]) / self.cell,
            (p[1] - self.lo[1]) / self.cell,
        );
        if fx < 0.0 || fy < 0.0 || fx as usize >= self.n[0] || fy as usize >= self.n[1] {
            return false;
        }
        let mut n = 0;
        for &i in &self.buckets[fx as usize * self.n[1] + fy as usize] {
            let [a, b, c] = self.tris[i];
            let d = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
            if d.abs() < 1e-12 {
                continue;
            }
            let u = ((p[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (p[1] - a[1])) / d;
            let v = ((b[0] - a[0]) * (p[1] - a[1]) - (p[0] - a[0]) * (b[1] - a[1])) / d;
            if u < 0.0 || v < 0.0 || u + v > 1.0 {
                continue;
            }
            let z = a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2]);
            if z > p[2] {
                n += 1;
            }
        }
        n % 2 == 1
    }
}
