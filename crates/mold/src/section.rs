//! A flat cut through the part near one point: the outline there as straight pieces, the largest
//! circle inside it and the walls that leave that circle (the inscribed-circle method of
//! CAST-JUNCTION, CamCraftLabs#646). The distances are to the outline itself, not to samples or
//! voxels, so a circle 1.25 x the wall can be told from one 1.2 x.
//! Provenance: our own geometry.

use machinability::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};

/// A point or direction in the plane of the cut.
pub type P = [f64; 2];

/// A wall reaches at least this many circle radii from the circle's centre (our own choice: past
/// the fillets of the junction; a shorter stub is not a wall of it).
const ARM_REACH: f64 = 2.5;
/// A run of open directions whose width falls below this share of itself on the way out ends in an
/// outside corner of the outline and is no wall (our own choice: a drafted wall keeps far more).
const NARROWS: f64 = 0.5;
/// Rays round the circle that look for the walls.
const RAYS: usize = 120;
/// Points a side of the search grid, and how often it closes in.
const GRID: i32 = 4;
const ROUNDS: usize = 16;

pub struct Section {
    segs: Vec<[P; 2]>,
    origin: V,
    u: V,
    v: V,
}

/// A wall that leaves the circle: its direction and its thickness in mm.
#[derive(Debug, Clone, Copy)]
pub struct Arm {
    pub dir: P,
    pub wall: f64,
}

fn minus(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

fn along(p: P, d: P, t: f64) -> P {
    [p[0] + d[0] * t, p[1] + d[1] * t]
}

fn segment_dist(p: P, s: &[P; 2]) -> f64 {
    let (d, w) = (minus(s[1], s[0]), minus(p, s[0]));
    let l2 = d[0] * d[0] + d[1] * d[1];
    let k = if l2 > 1e-18 {
        ((w[0] * d[0] + w[1] * d[1]) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (w[0] - k * d[0]).hypot(w[1] - k * d[1])
}

impl Section {
    /// The outline within `reach` of `origin`, in the plane through it square to `axis`.
    pub fn cut(mesh: &Mesh, origin: V, axis: V, reach: f64) -> Section {
        let a = unit(axis);
        let k = (0..3)
            .min_by(|i, j| a[*i].abs().total_cmp(&a[*j].abs()))
            .unwrap_or(0);
        let mut e = [0.0; 3];
        e[k] = 1.0;
        let u = unit(cross(a, e));
        let v = cross(a, u);
        let mut s = Section {
            segs: Vec::new(),
            origin,
            u,
            v,
        };
        for t in &mesh.tris {
            let c = [t.a, t.b, t.c];
            let h = c.map(|p| dot(sub(p, origin), a));
            let mut ends = Vec::with_capacity(2);
            for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                // A corner on the plane counts as above it, so each cut triangle has two ends.
                let (lo, hi) = if h[i] < 0.0 { (i, j) } else { (j, i) };
                if h[lo] < 0.0 && h[hi] >= 0.0 {
                    let k = h[lo] / (h[lo] - h[hi]);
                    ends.push(s.flat(add(c[lo], scale(sub(c[hi], c[lo]), k))));
                }
            }
            if let [p, q] = ends[..]
                && segment_dist([0.0; 2], &[p, q]) <= reach
            {
                s.segs.push([p, q]);
            }
        }
        s
    }

    /// A point of space, seen along the axis.
    pub fn flat(&self, p: V) -> P {
        let d = sub(p, self.origin);
        [dot(d, self.u), dot(d, self.v)]
    }

    /// The direction in the plane nearest to `d` (None when `d` runs along the axis).
    pub fn flat_dir(&self, d: V) -> Option<P> {
        let q = [dot(d, self.u), dot(d, self.v)];
        let l = q[0].hypot(q[1]);
        (l > 1e-6).then(|| [q[0] / l, q[1] / l])
    }

    /// The point of space of a point of the plane.
    pub fn space(&self, p: P) -> V {
        add(self.origin, add(scale(self.u, p[0]), scale(self.v, p[1])))
    }

    /// The distance from `p` to the outline (infinite with no outline in reach).
    pub fn dist(&self, p: P) -> f64 {
        self.segs
            .iter()
            .map(|s| segment_dist(p, s))
            .fold(f64::INFINITY, f64::min)
    }

    /// How far it is from `p` along the unit direction `d` to the outline.
    pub fn ray(&self, p: P, d: P) -> f64 {
        let mut best = f64::INFINITY;
        for [a, b] in &self.segs {
            let (e, w) = (minus(*b, *a), minus(*a, p));
            let det = e[0] * d[1] - e[1] * d[0];
            if det.abs() < 1e-12 {
                continue;
            }
            let t = (e[0] * w[1] - e[1] * w[0]) / det;
            let k = (d[0] * w[1] - d[1] * w[0]) / det;
            if t > 0.0 && (-1e-9..=1.0 + 1e-9).contains(&k) {
                best = best.min(t);
            }
        }
        best
    }

    /// The largest circle inside the outline near `corner`, an inside corner whose material lies
    /// along `into`: the best start along `into`, then a grid round the best centre so far that
    /// closes in on it. The centre never steps across the outline. `size` is the length to look
    /// over first, about a wall. None when no circle is found.
    pub fn circle(&self, corner: P, into: P, size: f64) -> Option<(P, f64)> {
        let open = self.ray(along(corner, into, 1e-6 * size), into);
        let far = open.min(2.0 * size);
        let (mut c, mut r) = (1..20)
            .map(|i| along(corner, into, far * f64::from(i) / 20.0))
            .map(|p| (p, self.dist(p)))
            .max_by(|a, b| a.1.total_cmp(&b.1))?;
        let mut w = size / 2.0;
        for _ in 0..ROUNDS {
            let from = c;
            for i in -GRID..=GRID {
                for j in -GRID..=GRID {
                    let d = [
                        w * f64::from(i) / f64::from(GRID),
                        w * f64::from(j) / f64::from(GRID),
                    ];
                    let l = d[0].hypot(d[1]);
                    let p = along(from, d, 1.0);
                    let rp = self.dist(p);
                    if l > 0.0 && rp > r + 1e-9 && self.ray(from, [d[0] / l, d[1] / l]) > l {
                        (c, r) = (p, rp);
                    }
                }
            }
            w *= 0.65;
        }
        (r.is_finite() && r > 1e-6).then_some((c, r))
    }

    /// The walls that leave the circle at `c` of radius `r`: the directions in which the inside
    /// is open for `ARM_REACH` radii, one wall for each run of them, with the wall's least
    /// thickness past the circle. A run that narrows to an outside corner is left out: a block a
    /// little shorter than the reach is open towards its corners only. Empty when every direction
    /// is open (no wall, a block).
    pub fn arms(&self, c: P, r: f64) -> Vec<Arm> {
        let dir = |k: f64| {
            let t = (k + 0.37) * std::f64::consts::TAU / RAYS as f64;
            [t.cos(), t.sin()]
        };
        let open: Vec<bool> = (0..RAYS)
            .map(|k| self.ray(c, dir(k as f64)) >= ARM_REACH * r)
            .collect();
        let Some(shut) = open.iter().position(|o| !o) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut run = 0usize;
        for k in shut + 1..=shut + RAYS {
            if open[k % RAYS] {
                run += 1;
                continue;
            }
            if run > 0 {
                let d = dir(k as f64 - (run as f64 + 1.0) / 2.0);
                let [near, mid, far] =
                    [0.6, 0.8, 0.98].map(|f| self.across(along(c, d, f * ARM_REACH * r), d));
                if far >= NARROWS * near {
                    let wall = near.min(mid).min(far);
                    out.push(Arm { dir: d, wall });
                }
            }
            run = 0;
        }
        out
    }

    /// The thickness of the wall that runs along `d` at `q`: the circle at the middle of the
    /// line across it.
    fn across(&self, q: P, d: P) -> f64 {
        let n = [-d[1], d[0]];
        let (a, b) = (self.ray(q, n), self.ray(q, [d[1], -d[0]]));
        if !(a + b).is_finite() {
            return f64::INFINITY;
        }
        2.0 * self.dist(along(q, n, (a - b) / 2.0))
    }
}

/// The part of `d` square to the unit direction `a`, and its length.
pub fn square_to(d: V, a: V) -> f64 {
    len(sub(d, scale(a, dot(d, a))))
}
