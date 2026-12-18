//! Finds molded lettering on a part (CamCraftLabs#620): small raised or sunk islands of one
//! height on one flat face, grouped so that a logo or a label is one group, not one per letter.
//! Provenance: our own geometry; the sizes that count as lettering are our own finder levels.

use crate::topo::{adjacency, face_point, middle};
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, len, scale, sub, unit};

/// An island stands at most this far from its face to count as lettering, in mm (our own level:
/// well above the 0.25 mm of the rule, well below a rib or a boss).
pub const FIND_HEIGHT_MM: f64 = 1.5;
/// The stroke of an island is at most this wide to count as lettering, in mm (our own level).
pub const FIND_STROKE_MM: f64 = 2.5;
/// Lettering is at least this many islands of one height on one face; a single pad is not.
pub const MIN_ISLANDS: usize = 2;
/// A cap of more triangles than this is not measured as a stroke (our own level, far above
/// the mesh of a letter's flat top).
pub const MAX_CAP_TRIANGLES: usize = 2000;
/// Two faces are parallel within this cosine.
const PARALLEL: f64 = 0.999;
/// Two planes or heights are the same within this distance, in mm.
const SAME_MM: f64 = 0.01;

/// One raised or sunk stroke: its flat cap (the top of a raised stroke, the floor of a sunk
/// one) and the side walls that join it to the face it stands on.
#[derive(Debug, Clone)]
pub struct Island {
    pub cap: usize,
    pub walls: Vec<usize>,
    /// Height of the cap over the face along the cap's normal: above 0 raised, below 0 sunk.
    pub height: f64,
    /// The narrowest width of the cap, in mm.
    pub stroke: f64,
    /// The least draft of the side walls against the cap's normal, in degrees.
    pub wall_deg: f64,
    pub normal: V,
    /// The face's plane: `dot(p, normal)` for its points.
    pub plane: f64,
    pub base: usize,
    pub at: V,
}

/// A group of islands of one height on one face: one piece of lettering.
#[derive(Debug, Clone)]
pub struct Lettering {
    pub islands: Vec<Island>,
    /// The base face (the face that the strokes stand on or are sunk into).
    pub base: usize,
    /// The deepest height (absolute), the narrowest stroke and the steepest wall of the group.
    pub height: f64,
    pub raised: bool,
    pub stroke: f64,
    pub wall_deg: f64,
    pub at: V,
}

impl Lettering {
    /// The caps and walls of every stroke (not the base face).
    pub fn faces(&self) -> Vec<usize> {
        let mut f: Vec<usize> = self
            .islands
            .iter()
            .flat_map(|i| std::iter::once(i.cap).chain(i.walls.iter().copied()))
            .collect();
        f.sort_unstable();
        f.dedup();
        f
    }
}

fn is_plane(f: &Face) -> bool {
    f.kind == "plane" && len(f.normal) > 1e-9
}

/// The triangles of a face as corner triples.
fn tris(f: &Face) -> impl Iterator<Item = [V; 3]> + '_ {
    f.triangles.iter().filter_map(|t| {
        Some([
            *f.vertices.get(t[0])?,
            *f.vertices.get(t[1])?,
            *f.vertices.get(t[2])?,
        ])
    })
}

/// The outline of a face: the triangle sides that only one of its triangles has.
fn outline(f: &Face) -> Vec<(V, V)> {
    let mut sides: Vec<(usize, usize)> = Vec::new();
    for t in &f.triangles {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            if let Some(i) = sides.iter().position(|s| *s == (b, a) || *s == (a, b)) {
                sides.swap_remove(i);
            } else {
                sides.push((a, b));
            }
        }
    }
    sides
        .into_iter()
        .filter_map(|(a, b)| Some((*f.vertices.get(a)?, *f.vertices.get(b)?)))
        .collect()
}

/// The narrowest width of a flat face: the least gap between two parallel sides of its outline
/// that face each other; with no such pair, twice its area over its outline (exact for a ring).
pub fn stroke_width(f: &Face) -> Option<f64> {
    // The outline and the side pairs take time in the square of the sides: a face meshed
    // finer than a letter's cap is not lettering.
    if f.triangles.len() > MAX_CAP_TRIANGLES {
        return None;
    }
    let sides = outline(f);
    let mut best: Option<f64> = None;
    for (i, (a, b)) in sides.iter().enumerate() {
        let la = len(sub(*b, *a));
        if la < 1e-9 {
            continue;
        }
        let d = scale(sub(*b, *a), 1.0 / la);
        for (c, e) in sides.iter().skip(i + 1) {
            let lc = len(sub(*e, *c));
            if lc < 1e-9 || dot(sub(*e, *c), d).abs() < 0.996 * lc {
                continue;
            }
            let (t0, t1) = (dot(sub(*c, *a), d), dot(sub(*e, *a), d));
            let overlap = t0.max(t1).min(la) - t0.min(t1).max(0.0);
            if overlap <= 1e-4_f64.max(0.05 * la.min(lc)) {
                continue;
            }
            let gap = len(cross(sub(*c, *a), d));
            if gap > 1e-6 && best.is_none_or(|g| gap < g) {
                best = Some(gap);
            }
        }
    }
    if best.is_some() {
        return best;
    }
    let area: f64 = tris(f)
        .map(|[a, b, c]| 0.5 * len(cross(sub(b, a), sub(c, a))))
        .sum();
    let rim: f64 = sides.iter().map(|(a, b)| len(sub(*b, *a))).sum();
    (rim > 1e-9 && area > 0.0).then(|| 2.0 * area / rim)
}

/// The least draft of a wall against `n`, in degrees: a plane by its normal, another face by
/// its triangles (turned to agree with the face's normal).
fn wall_draft(f: &Face, n: V) -> Option<f64> {
    let deg = |v: V| dot(unit(v), n).clamp(-1.0, 1.0).asin().to_degrees();
    if is_plane(f) {
        return Some(deg(f.normal));
    }
    tris(f)
        .filter_map(|[a, b, c]| {
            let m = cross(sub(b, a), sub(c, a));
            (len(m) > 1e-12).then(|| {
                if dot(m, f.normal) < 0.0 {
                    scale(m, -1.0)
                } else {
                    m
                }
            })
        })
        .map(deg)
        .reduce(f64::min)
}

/// The island whose cap is face `c`, when `c` is the flat top (or floor) of a small stroke.
fn island(brep: &Brep, adj: &[Vec<usize>], c: &Face) -> Option<Island> {
    if !is_plane(c) {
        return None;
    }
    let n = unit(c.normal);
    let own = adj.get(c.id)?;
    let mut walls: Vec<usize> = Vec::new();
    for &w in own {
        let f = brep.faces.get(w)?;
        if is_plane(f) && dot(unit(f.normal), n).abs() > PARALLEL {
            return None;
        }
        walls.push(w);
    }
    if walls.is_empty() {
        return None;
    }
    let mut bases: Vec<usize> = Vec::new();
    for &w in &walls {
        for &u in adj.get(w)? {
            if u == c.id || walls.contains(&u) || bases.contains(&u) {
                continue;
            }
            let f = brep.faces.get(u)?;
            if !(is_plane(f) && dot(unit(f.normal), n) > PARALLEL) {
                return None;
            }
            bases.push(u);
        }
    }
    let base = *bases.first()?;
    let plane = dot(face_point(brep.faces.get(base)?), n);
    for &b in &bases {
        if (dot(face_point(brep.faces.get(b)?), n) - plane).abs() > SAME_MM {
            return None;
        }
    }
    let top = dot(face_point(c), n);
    let height = top - plane;
    if !(height.abs() > SAME_MM && height.abs() <= FIND_HEIGHT_MM) {
        return None;
    }
    // Each wall spans from the cap's plane to the face's plane, and no further.
    let (lo, hi) = (top.min(plane) - SAME_MM, top.max(plane) + SAME_MM);
    for &w in &walls {
        let f = brep.faces.get(w)?;
        if f.vertices.iter().any(|v| !(lo..=hi).contains(&dot(*v, n))) {
            return None;
        }
    }
    let stroke = stroke_width(c)?;
    if !(stroke.is_finite() && stroke <= FIND_STROKE_MM) {
        return None;
    }
    let mut wall_deg = f64::MAX;
    for &w in &walls {
        wall_deg = wall_deg.min(wall_draft(brep.faces.get(w)?, n)?);
    }
    Some(Island {
        cap: c.id,
        walls,
        height,
        stroke,
        wall_deg,
        normal: n,
        plane,
        base,
        at: face_point(c),
    })
}

/// The lettering of a part: islands of one height (and side) on one plane, in groups of at
/// least `MIN_ISLANDS`.
pub fn find(brep: &Brep) -> Vec<Lettering> {
    let adj = adjacency(brep);
    let islands: Vec<Island> = brep
        .faces
        .iter()
        .filter_map(|c| island(brep, &adj, c))
        .collect();
    let mut groups: Vec<Vec<Island>> = Vec::new();
    for i in islands {
        let same = |g: &Vec<Island>| {
            g.first().is_some_and(|f| {
                dot(f.normal, i.normal) > PARALLEL
                    && (f.plane - i.plane).abs() <= SAME_MM
                    && (f.height - i.height).abs() <= SAME_MM
            })
        };
        match groups.iter_mut().find(|g| same(g)) {
            Some(g) => g.push(i),
            None => groups.push(vec![i]),
        }
    }
    groups
        .into_iter()
        .filter(|g| g.len() >= MIN_ISLANDS)
        .filter_map(|g| {
            let first = g.first()?;
            let (base, raised) = (first.base, first.height > 0.0);
            let height = g.iter().map(|i| i.height.abs()).fold(0.0, f64::max);
            let stroke = g.iter().map(|i| i.stroke).fold(f64::MAX, f64::min);
            let wall_deg = g.iter().map(|i| i.wall_deg).fold(f64::MAX, f64::min);
            let at = middle(&g.iter().map(|i| i.at).collect::<Vec<_>>());
            Some(Lettering {
                islands: g,
                base,
                height,
                raised,
                stroke,
                wall_deg,
                at,
            })
        })
        .collect()
}
