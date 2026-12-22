//! The silicone core of a part at a plane (CamCraftLabs#966): would the silicone in a cavity of
//! the part stand loose when the block ends at that plane? A split mold ends each half at the
//! parting plane, and the one-piece open mold ends its block at the part's flat base.
//!
//! The answer is exact for the part's mesh, to the distance at which two of its points are one
//! (`WELD_SHARE`), so no wider or deeper cavity is missed. The mesh is cut just off the plane,
//! nearer than its next vertex: the cut changes its form only at a vertex, so it is the cut at the
//! plane itself. The closed curves of the cut bound the regions of silicone in it: the outside,
//! and one region for each cavity. A connected piece of the part's surface beyond the plane has
//! one body of silicone along it, so it joins the regions whose curves it carries. A cavity that
//! no chain of pieces joins to the outside is a loose core.
//! Provenance: our own code; the reasoning is in docs/decisions/966-open-silicone-mold.md.

use crate::catalog::{f1, tr};
use crate::make::r4;
use machinability::brep::Brep;
use machinability::geom::V;
use std::collections::HashMap;

/// The cut lies at most this far off the plane, mm, so that the point named for a cavity is near
/// its mouth. A vertex nearer than twice this brings the cut nearer still. Our own choice.
const OFF_MAX: f64 = 0.01;
/// Vertices of two faces nearer than this share of the part's size are one point, and a vertex
/// nearer than this to the plane lies on it: round-off, not a shape. Our own choice.
const WELD_SHARE: f64 = 1e-7;

/// The side of a plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Above,
    Below,
}

/// An edge of the mesh, by its two points, the lower index first.
type Edge = (usize, usize);

/// Disjoint sets.
struct Sets(Vec<usize>);

impl Sets {
    fn find(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        self.0[a] = b;
    }
}

/// The mesh with one index for each point, so that faces share the points of their edges.
fn weld(brep: &Brep, tol: f64) -> (Vec<V>, Vec<[usize; 3]>) {
    let mut points: Vec<V> = Vec::new();
    let mut cells: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    let mut tris = Vec::new();
    for t in crate::make_checks::tris(brep) {
        let ids = t.map(|v| {
            let c = v.map(|x| (x / (2.0 * tol)).round() as i64);
            for i in 0..27 {
                let near = [c[0] + i % 3 - 1, c[1] + i / 3 % 3 - 1, c[2] + i / 9 - 1];
                let found = cells.get(&near).and_then(|ids| {
                    ids.iter()
                        .find(|&&j| (0..3).all(|k| (points[j][k] - v[k]).abs() <= tol))
                });
                if let Some(&j) = found {
                    return j;
                }
            }
            points.push(v);
            cells.entry(c).or_default().push(points.len() - 1);
            points.len() - 1
        });
        if ids[0] != ids[1] && ids[1] != ids[2] && ids[2] != ids[0] {
            tris.push(ids);
        }
    }
    (points, tris)
}

fn edge(a: usize, b: usize) -> Edge {
    (a.min(b), a.max(b))
}

/// A closed curve of the cut: its points, a triangle it runs through, and its signed area. The
/// part lies on its left, so the curve round a cavity has a negative area.
struct Curve {
    points: Vec<[f64; 2]>,
    tri: usize,
    area: f64,
}

fn area(p: &[[f64; 2]]) -> f64 {
    let Some(o) = p.first() else { return 0.0 };
    p.windows(2)
        .map(|w| (w[0][0] - o[0]) * (w[1][1] - o[1]) - (w[1][0] - o[0]) * (w[0][1] - o[1]))
        .sum::<f64>()
        / 2.0
}

/// True when the curve goes round `q` (the even-odd rule).
fn round(curve: &[[f64; 2]], q: [f64; 2]) -> bool {
    let mut inside = false;
    for (i, a) in curve.iter().enumerate() {
        let b = curve[(i + 1) % curve.len()];
        if (a[1] > q[1]) != (b[1] > q[1])
            && q[0] < (b[0] - a[0]) * (q[1] - a[1]) / (b[1] - a[1]) + a[0]
        {
            inside = !inside;
        }
    }
    inside
}

/// The closed curves in which the plane at height `h` cuts the mesh; None when one does not
/// close.
fn curves(points: &[V], tris: &[[usize; 3]], h: f64) -> Option<Vec<Curve>> {
    // In each triangle the cut runs from the edge that goes down through the plane to the edge
    // that goes up, seen from outside: the part is then on the left. The next triangle has that
    // edge the other way round, so the curve goes on there.
    let mut next: HashMap<Edge, (Edge, usize)> = HashMap::new();
    let mut starts = Vec::new();
    for (i, t) in tris.iter().enumerate() {
        let (mut down, mut up) = (None, None);
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            match (points[a][2] > h, points[b][2] > h) {
                (true, false) => down = Some(edge(a, b)),
                (false, true) => up = Some(edge(a, b)),
                _ => {}
            }
        }
        if let (Some(d), Some(u)) = (down, up) {
            if next.insert(d, (u, i)).is_some() {
                return None;
            }
            starts.push(d);
        }
    }
    let at = |e: Edge| {
        let (a, b) = (points[e.0], points[e.1]);
        let s = (h - a[2]) / (b[2] - a[2]);
        [a[0] + s * (b[0] - a[0]), a[1] + s * (b[1] - a[1])]
    };
    let mut out = Vec::new();
    for start in starts {
        let Some(&(_, tri)) = next.get(&start) else {
            continue; // An earlier curve ran through it.
        };
        let (mut e, mut line) = (start, Vec::new());
        while let Some((to, _)) = next.remove(&e) {
            line.push(at(e));
            e = to;
        }
        if e != start {
            return None;
        }
        out.push(Curve {
            area: area(&line),
            points: line,
            tri,
        });
    }
    Some(out)
}

/// The height of the cut above the plane at `h`: past the vertices that lie on the plane within
/// `tol`, and at most half way to the next vertex, so no floor or ledge lies between.
fn cut_height(points: &[V], h: f64, tol: f64) -> f64 {
    let on = h + tol;
    let next = points
        .iter()
        .map(|v| v[2])
        .filter(|&z| z > on)
        .fold(f64::INFINITY, f64::min);
    on + ((next - on) / 2.0).min(OFF_MAX)
}

/// A point of a cavity whose silicone stands loose when the block on the given side of the plane
/// at `p` ends at that plane; None when all the silicone there is one body. An error when the
/// mesh is not closed at the plane: then a loose core cannot be ruled out.
pub fn loose_core(brep: &Brep, p: f64, side: Side) -> Result<Option<V>, String> {
    let (lo, hi) = brep.bbox();
    let size = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max);
    if !(size.is_finite() && size > 0.0) {
        return Ok(None);
    }
    let tol = size * WELD_SHARE;
    let (mut points, mut tris) = weld(brep, tol);
    let mut h = p;
    if side == Side::Below {
        // The mirror image has the same bodies, and the side below is then the side above.
        h = -p;
        points.iter_mut().for_each(|v| v[2] = -v[2]);
        tris.iter_mut().for_each(|t| t.swap(1, 2));
    }
    h = cut_height(&points, h, tol);
    let cut =
        curves(&points, &tris, h).ok_or_else(|| tr!("silicone.core.unresolved", z = f1(p)))?;

    // The sets: the triangles, the outside, then the region inside each curve round a cavity.
    let outside = tris.len();
    let region = |i: usize| outside + 1 + i;
    let mut sets = Sets((0..region(cut.len())).collect());
    let mut edges: HashMap<Edge, Vec<usize>> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            if points[a][2] > h || points[b][2] > h {
                edges.entry(edge(a, b)).or_default().push(i);
            }
        }
    }
    // An edge with more than two triangles is where two walls touch: it joins nothing.
    for two in edges.values().filter(|v| v.len() == 2) {
        sets.join(two[0], two[1]);
    }
    for (i, c) in cut.iter().enumerate() {
        let of = if c.area < 0.0 {
            region(i)
        } else {
            // The silicone round an outer curve is that of the smallest cavity round it.
            cut.iter()
                .enumerate()
                .filter(|(_, d)| d.area < 0.0 && round(&d.points, c.points[0]))
                .max_by(|a, b| a.1.area.total_cmp(&b.1.area))
                .map_or(outside, |(j, _)| region(j))
        };
        sets.join(c.tri, of);
    }
    let out = sets.find(outside);
    for (i, c) in cut.iter().enumerate() {
        if c.area < 0.0 && sets.find(region(i)) != out {
            // The middle of the curve's extent.
            let mid = |k: usize| {
                let (lo, hi) = c
                    .points
                    .iter()
                    .fold((f64::MAX, f64::MIN), |m, q| (m.0.min(q[k]), m.1.max(q[k])));
                (lo + hi) / 2.0
            };
            return Ok(Some([mid(0), mid(1), p]));
        }
    }
    Ok(None)
}

/// A point of a cavity whose silicone a split at `p` would cut off from both halves.
pub fn cavity_at_parting(brep: &Brep, p: f64) -> Result<Option<V>, String> {
    Ok(match loose_core(brep, p, Side::Above)? {
        Some(q) => Some(q),
        None => loose_core(brep, p, Side::Below)?,
    })
}

/// The area of the part's flat faces on the plane `p`, mm2: planar faces whose normal is along
/// the pull and whose vertices all lie on the plane.
pub fn flat_area(brep: &Brep, p: f64) -> f64 {
    brep.faces
        .iter()
        .filter(|f| {
            f.kind == "plane"
                && f.normal[2].abs() > 0.999
                && !f.vertices.is_empty()
                && f.vertices.iter().all(|v| (v[2] - p).abs() < 1e-3)
        })
        .map(|f| f.area)
        .sum()
}

/// The end of the part at which the one-piece open mold opens: its height, and the side of it on
/// which the block lies. It is an end with a flat face where no core stands loose, so the silicone
/// past the other end joins every core to the block; of two such ends, the one with the larger
/// flat face, then the lower one.
pub fn open_end(brep: &Brep) -> Result<(f64, Side), String> {
    let (lo, hi) = brep.bbox();
    let mut ends: Vec<(f64, f64, Side)> = [(lo[2], Side::Above), (hi[2], Side::Below)]
        .into_iter()
        .map(|(z, side)| (flat_area(brep, z), z, side))
        .filter(|e| e.0 > 0.0)
        .collect();
    if ends.is_empty() {
        return Err(tr!("silicone.open.no_base"));
    }
    ends.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, z, side) in ends {
        if loose_core(brep, z, side)?.is_none() {
            return Ok((z, side));
        }
    }
    Err(tr!("silicone.open.loose"))
}

/// The radius of the open mold's cylindrical block, mm: the part's largest radius about the
/// origin's axis over the part's own triangles (so a curved face counts between its vertices),
/// scaled, plus the RESIN-BOX wall (CamCraftLabs#966). Our own choice for the shape (a cylinder
/// round the part); the wall is RESIN-BOX.
pub fn block_radius(brep: &Brep, origin: V, factor: f64, wall: f64) -> f64 {
    let r = crate::make_checks::tris(brep)
        .iter()
        .flatten()
        .map(|v| {
            let (dx, dy) = (v[0] - origin[0], v[1] - origin[1]);
            (dx * dx + dy * dy).sqrt()
        })
        .fold(0.0, f64::max);
    r4(factor * r + wall)
}
