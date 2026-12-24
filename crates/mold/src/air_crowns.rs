//! Where the high points of a part join the columns of `air_columns` (CamCraftLabs#961). A crown, a
//! tip or a thin rib can lie between the grid lines. Each gets columns of its own here, and joins
//! a grid column only where no surface of the part stands between the two.
//! Provenance: our own geometry.

use crate::air_columns::{Columns, Side, Span};
use crate::air_mesh::WELD_MM;
use machinability::geom::{Mesh, Tri, V, add, scale, sub};
use std::collections::HashMap;

/// A crown's column stands this share of a grid step inside its triangle, clear of the edges.
const INSET: f64 = 0.1;
/// And no farther in than this share of the way to the triangle's middle.
const MOST_INSET: f64 = 0.5;
/// A crown joins the columns this near, and the squares of `Near` are this wide, in grid steps.
const REACH: f64 = 1.5;
const SQUARE: f64 = 8.0;
/// Two heights closer than this are one, mm.
const SAME_MM: f64 = 1e-6;
/// The ends of a cut closer than this share of the line's length stand one over the other.
const STEEP: f64 = 1e-12;

/// A column of its own at a high point.
pub(crate) struct Crown {
    /// The top of the column.
    pub top: f64,
    /// The grid's spans that it joins, each with the highest level at which it does.
    pub joins: Vec<(usize, f64)>,
}

/// The crowns of each plateau of `tops` (`silicone_vents::facing_plateaus`).
pub(crate) fn crowns(c: &Columns, mesh: &Mesh, side: Side, tops: &[Vec<V>]) -> Vec<Vec<Crown>> {
    let key = |p: V| p.map(|x| (x / WELD_MM).round() as i64);
    let mut plateau: HashMap<[i64; 3], usize> = HashMap::new();
    for (id, top) in tops.iter().enumerate() {
        plateau.extend(top.iter().map(|p| (key(*p), id)));
    }
    let r = REACH * c.step;
    let near = Near::new(mesh, SQUARE * c.step, r);
    let mut out: Vec<Vec<Crown>> = tops.iter().map(|_| Vec::new()).collect();
    for t in &mesh.tris {
        // The liquid is under an upper side of the part, or under a lower side round it.
        let roof = match side {
            Side::Inside => t.n[2] > 0.0,
            Side::Outside => t.n[2] < 0.0,
        };
        if !roof {
            continue;
        }
        let p = [t.a, t.b, t.c];
        let on = p.map(|q| plateau.get(&key(q)).copied());
        let middle = scale(add(add(p[0], p[1]), p[2]), 1.0 / 3.0);
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let Some(id) = on[a] else { continue };
            // Along a level edge, one point for each step of the grid.
            let run = sub(p[b], p[a]);
            let parts = if on[b] == Some(id) {
                (run[0].hypot(run[1]) / c.step).ceil().max(1.0)
            } else {
                1.0
            };
            for k in 0..parts as usize {
                let q = add(p[a], scale(run, k as f64 / parts));
                let into = sub(middle, q);
                let share = INSET * c.step / into[0].hypot(into[1]);
                let at = add(q, scale(into, share.min(MOST_INSET)));
                out[id].push(crown(c, near.at(at), side, at, r));
            }
        }
    }
    out
}

/// The triangles near each square of a coarse grid, so that a crown does not search the whole mesh.
struct Near<'a> {
    side: f64,
    lo: V,
    squares: HashMap<[i64; 2], Vec<&'a Tri>>,
}

impl<'a> Near<'a> {
    /// Each square lists the triangles whose box comes within `r` of it.
    fn new(mesh: &'a Mesh, side: f64, r: f64) -> Near<'a> {
        let (lo, mut squares) = (mesh.lo, HashMap::<[i64; 2], Vec<&Tri>>::new());
        for t in &mesh.tris {
            let ends = |k: usize| {
                let v = [t.a[k], t.b[k], t.c[k]].map(|x| x - lo[k]);
                let low = v.iter().copied().fold(f64::MAX, f64::min) - r;
                let high = v.iter().copied().fold(f64::MIN, f64::max) + r;
                (low / side).floor() as i64..=(high / side).floor() as i64
            };
            for i in ends(0) {
                for j in ends(1) {
                    squares.entry([i, j]).or_default().push(t);
                }
            }
        }
        Near { side, lo, squares }
    }

    fn at(&self, p: V) -> &[&'a Tri] {
        let to = |k: usize| ((p[k] - self.lo[k]) / self.side).floor() as i64;
        self.squares.get(&[to(0), to(1)]).map_or(&[], Vec::as_slice)
    }
}

/// The column that ends at the point `p` of a roof, and what it joins within `r`.
fn crown(c: &Columns, near: &[&Tri], side: Side, p: V, r: f64) -> Crown {
    let floors = near.iter().filter_map(|t| height(t, p));
    let floor = floors.filter(|z| *z < p[2] - SAME_MM);
    let own = Span {
        lo: floor.fold(f64::NEG_INFINITY, f64::max),
        hi: p[2],
        roof: None,
        out: f64::NEG_INFINITY,
    };
    let mut joins = Vec::new();
    // Inside the part a column always has a floor.
    if side == Side::Outside || own.lo.is_finite() {
        for (at, spans) in c.columns_near(p, r) {
            let cuts = near.iter().filter_map(|t| cut(t, [p[0], p[1]], at));
            let mut walls: Vec<(f64, f64)> = cuts.collect();
            walls.sort_by(|a, b| b.1.total_cmp(&a.1));
            for s in spans {
                let level = Columns::level(&own, &c.spans[s], &walls);
                joins.extend(level.map(|z| (s, z)));
            }
        }
    }
    Crown { top: p[2], joins }
}

/// The height of the triangle on the vertical line through `p`, its edges included.
fn height(t: &Tri, p: V) -> Option<f64> {
    let v = [t.a, t.b, t.c];
    let w = [(1, 2), (2, 0), (0, 1)].map(|(a, b): (usize, usize)| {
        let (a, b) = (v[a], v[b]);
        (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
    });
    let sum = w[0] + w[1] + w[2];
    let inside = w.iter().all(|x| *x >= 0.0) || w.iter().all(|x| *x <= 0.0);
    (inside && sum != 0.0).then(|| (0..3).map(|k| w[k] * v[k][2]).sum::<f64>() / sum)
}

/// The height range of the triangle over the straight line from `p` to `q`, seen from above.
fn cut(t: &Tri, p: [f64; 2], q: [f64; 2]) -> Option<(f64, f64)> {
    let d = [q[0] - p[0], q[1] - p[1]];
    let long = d[0] * d[0] + d[1] * d[1];
    // Beside the line, along it (0 at `p`, 1 at `q`), and the height.
    let v = [t.a, t.b, t.c].map(|a| {
        let (x, y) = (a[0] - p[0], a[1] - p[1]);
        [d[0] * y - d[1] * x, (d[0] * x + d[1] * y) / long, a[2]]
    });
    let mut ends: Vec<[f64; 2]> = Vec::with_capacity(2);
    for (a, b) in [(0, 1), (1, 2), (2, 0)] {
        let (a, b) = (v[a], v[b]);
        if (a[0] < 0.0) != (b[0] < 0.0) {
            let k = a[0] / (a[0] - b[0]);
            ends.push([a[1] + k * (b[1] - a[1]), a[2] + k * (b[2] - a[2])]);
        }
    }
    let [mut s, mut e] = ends[..] else {
        return None;
    };
    if s[0] > e[0] {
        (s, e) = (e, s);
    }
    if e[0] < 0.0 || s[0] > 1.0 {
        return None;
    }
    let run = e[0] - s[0];
    let at = |u: f64| s[1] + (e[1] - s[1]) * (u - s[0]) / run;
    let (a, b) = if run < STEEP {
        (s[1], e[1])
    } else {
        (at(s[0].max(0.0)), at(e[0].min(1.0)))
    };
    Some((a.min(b), a.max(b)))
}
