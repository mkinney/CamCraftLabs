//! Where the high points of a part join the columns of `air_columns` (CamCraftLabs#961). A crown, a
//! tip or a thin rib can lie between the grid lines. Each gets columns of its own here, and joins
//! a grid column only where no surface of the part stands between the two. In the same way, two grid
//! columns across a corner of the grid are joined here: a thin rib that runs at an angle to the grid
//! has columns that are neighbours in no other way.
//! Provenance: our own geometry.

use crate::air_columns::{Columns, Side, Span};
use crate::air_mesh::{WELD_MM, crossing, snap};
use machinability::geom::{Mesh, Tri, V, add, scale, sub};
use std::collections::HashMap;

/// A crown's column stands this share of a grid step inside its triangle, clear of the edges.
const INSET: f64 = 0.1;
/// And no farther in than this share of the way to the triangle's middle.
const MOST_INSET: f64 = 0.5;
/// A crown joins the columns this near, and the squares of `Near` are this wide, in grid steps.
const REACH: f64 = 1.5;
const SQUARE: f64 = 4.0;
/// Two heights closer than this are one, mm.
const SAME_MM: f64 = 1e-6;
/// The ends of a cut closer than this share of the line's length stand one over the other.
const STEEP: f64 = 1e-12;
/// A plateau at least this many grid steps wide in every direction is covered by the grid's own
/// columns, and needs no crowns of its own (CamCraftLabs#1218).
const COVER: f64 = 4.0;

/// A column of its own at a high point.
pub(crate) struct Crown {
    /// The top of the column.
    pub top: f64,
    /// The grid's spans that it joins, each with the highest level at which it does.
    pub joins: Vec<(usize, f64)>,
}

/// Joins the spans across the corners of the grid squares, where they meet at a higher level than
/// by way of the two columns between them.
pub(crate) fn join_corners(c: &mut Columns, near: &Near) {
    let beside: Vec<Vec<(usize, f64)>> = (0..c.spans.len()).map(|s| c.beside(s)).collect();
    let mut found = Vec::new();
    for (s, round) in beside.iter().enumerate() {
        let (at, far) = c.corners(s);
        for (to, spans) in far {
            for o in spans {
                let (a, b) = (&c.spans[s], &c.spans[o]);
                let Some(most) = Columns::level(a, b, &[]) else {
                    continue;
                };
                let ways = round.iter().flat_map(|(m, first)| {
                    let on = beside[*m].iter().filter(|(e, _)| *e == o);
                    on.map(move |(_, then)| first.min(*then))
                });
                let have = ways.fold(f64::NEG_INFINITY, f64::max);
                if most <= have + SAME_MM {
                    continue;
                }
                let walls = between(near.at([at[0], at[1], 0.0]), at, to);
                let level = Columns::level(a, b, &walls);
                found.extend(level.filter(|z| *z > have + SAME_MM).map(|z| (s, o, z)));
            }
        }
    }
    for (a, b, level) in found {
        c.link(a, b, level);
    }
}

/// True for each plateau of `tops` that the grid's own columns cover: it is at least `COVER`
/// steps wide in every direction (its least width over its convex hull), so every point of it
/// stands over a column of the grid, whose spans carry its high point as exactly as a crown's
/// would (CamCraftLabs#1218).
pub(crate) fn covered(tops: &[Vec<V>], step: f64) -> Vec<bool> {
    let reach = COVER * step;
    tops.iter()
        .map(|top| {
            let width = narrow_width(top);
            width.is_finite() && width >= reach
        })
        .collect()
}

/// The narrowest width of a set of points seen from above: the smallest gap between two parallel
/// lines that hold every one of them, over its convex hull. Infinity when the hull has no area,
/// so the points say nothing of a width (CamCraftLabs#1218).
pub(crate) fn narrow_width(points: &[V]) -> f64 {
    let mut pts: Vec<[f64; 2]> = points.iter().map(|p| [p[0], p[1]]).collect();
    pts.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    pts.dedup();
    let turn = |o: &[f64; 2], a: &[f64; 2], b: &[f64; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    // The convex hull, monotone chain: lower then upper, each turn left only.
    let mut hull: Vec<[f64; 2]> = Vec::with_capacity(pts.len() + 1);
    for p in &pts {
        while hull.len() >= 2 && turn(&hull[hull.len() - 2], &hull[hull.len() - 1], p) <= 0.0 {
            hull.pop();
        }
        hull.push(*p);
    }
    let mut upper: Vec<[f64; 2]> = Vec::with_capacity(pts.len() + 1);
    for p in pts.iter().rev() {
        while upper.len() >= 2 && turn(&upper[upper.len() - 2], &upper[upper.len() - 1], p) <= 0.0 {
            upper.pop();
        }
        upper.push(*p);
    }
    hull.pop();
    upper.pop();
    hull.extend(upper);
    if hull.len() < 3 {
        return f64::INFINITY;
    }
    // The least over the hull's edges of the farthest point from the edge's line.
    let mut least = f64::MAX;
    for i in 0..hull.len() {
        let (a, b) = (hull[i], hull[(i + 1) % hull.len()]);
        let run = (b[0] - a[0]).hypot(b[1] - a[1]);
        if run <= 1e-12 {
            continue;
        }
        let far = hull
            .iter()
            .map(|p| ((p[0] - a[0]) * (b[1] - a[1]) - (p[1] - a[1]) * (b[0] - a[0])).abs() / run)
            .fold(0.0, f64::max);
        least = least.min(far);
    }
    least
}

/// The crowns of each plateau of `tops` (`silicone_vents::facing_plateaus`). A plateau that
/// `covered` marks gets no crowns: the grid's columns stand for it.
pub(crate) fn crowns(
    c: &Columns,
    (mesh, near): (&Mesh, &Near),
    side: Side,
    tops: &[Vec<V>],
    covered: &[bool],
) -> Vec<Vec<Crown>> {
    let key = |p: V| p.map(|x| (x / WELD_MM).round() as i64);
    let mut plateau: HashMap<[i64; 3], usize> = HashMap::new();
    for (id, top) in tops.iter().enumerate() {
        plateau.extend(top.iter().map(|p| (key(*p), id)));
    }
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
            if covered[id] {
                continue;
            }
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
                out[id].push(crown(c, near.at(at), side, at));
            }
        }
    }
    out
}

/// The triangles near each square of a coarse grid, so that a crown does not search the whole mesh.
pub(crate) struct Near<'a> {
    side: f64,
    lo: V,
    squares: HashMap<[i64; 2], Vec<&'a Tri>>,
}

impl<'a> Near<'a> {
    /// Each square lists the triangles whose box comes within a crown's reach of it.
    pub fn new(mesh: &'a Mesh, step: f64) -> Near<'a> {
        let (side, r) = (SQUARE * step, REACH * step);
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

/// The column that ends at the point `p` of a roof, and what it joins.
fn crown(c: &Columns, near: &[&Tri], side: Side, p: V) -> Crown {
    // Often right over the diagonal of the face below: one of its two triangles must count.
    let foot = [snap(p[0]), snap(p[1])];
    let floors = near.iter().filter_map(|t| Some(crossing(t, foot)?.0));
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
        for (at, spans) in c.columns_near(p, REACH * c.step) {
            let walls = between(near, [p[0], p[1]], at);
            for s in spans {
                let level = Columns::level(&own, &c.spans[s], &walls);
                joins.extend(level.map(|z| (s, z)));
            }
        }
    }
    Crown { top: p[2], joins }
}

/// The height ranges of the surface between two places, highest first.
fn between(near: &[&Tri], p: [f64; 2], q: [f64; 2]) -> Vec<(f64, f64)> {
    let mut walls: Vec<(f64, f64)> = near.iter().filter_map(|t| cut(t, p, q)).collect();
    walls.sort_by(|a, b| b.1.total_cmp(&a.1));
    walls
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
