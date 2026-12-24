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

/// One side of a face's outline: from `a` along the unit direction `d` for `l` mm. `inward` is
/// the unit direction in the face, square to the side, that points to the material.
struct Side {
    a: V,
    d: V,
    l: f64,
    inward: V,
}

/// The outline of a face: the triangle sides that only one of its triangles has. The third
/// corner of that triangle tells on which side of the line the material is, so the order of
/// the triangle's corners does not matter.
fn outline(f: &Face) -> Vec<Side> {
    let mut sides: Vec<[usize; 3]> = Vec::new();
    for t in &f.triangles {
        for k in 0..3 {
            let (a, b, third) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
            let same = |s: &[usize; 3]| (s[0], s[1]) == (b, a) || (s[0], s[1]) == (a, b);
            if let Some(i) = sides.iter().position(same) {
                sides.swap_remove(i);
            } else {
                sides.push([a, b, third]);
            }
        }
    }
    sides
        .into_iter()
        .filter_map(|[a, b, third]| {
            let (a, b) = (*f.vertices.get(a)?, *f.vertices.get(b)?);
            let third = sub(*f.vertices.get(third)?, a);
            let l = len(sub(b, a));
            if l < 1e-9 {
                return None;
            }
            let d = scale(sub(b, a), 1.0 / l);
            let inward = sub(third, scale(d, dot(third, d)));
            (len(inward) > 1e-9).then(|| Side {
                a,
                d,
                l,
                inward: unit(inward),
            })
        })
        .collect()
}

/// The narrowest width of a flat face: the least gap between two parallel sides of its outline
/// with the material between them. Two sides with air between them (the slot of a U, the
/// counter of an O) are not a stroke. With no such pair, twice the area over the outline: exact
/// for a ring, but only the radius for a round dot, which then measures too narrow.
pub fn stroke_width(f: &Face) -> Option<f64> {
    // The outline and the side pairs take time in the square of the sides: a face meshed
    // finer than a letter's cap is not lettering.
    if f.triangles.len() > MAX_CAP_TRIANGLES {
        return None;
    }
    let sides = outline(f);
    let mut best: Option<f64> = None;
    for (i, s) in sides.iter().enumerate() {
        for o in sides.iter().skip(i + 1) {
            // Parallel, with the material of each towards the other.
            if dot(s.d, o.d).abs() < 0.996 || dot(s.inward, o.inward) >= 0.0 {
                continue;
            }
            let to = sub(o.a, s.a);
            let t0 = dot(to, s.d);
            let t1 = t0 + o.l * dot(o.d, s.d);
            let overlap = t0.max(t1).min(s.l) - t0.min(t1).max(0.0);
            if overlap <= 1e-4_f64.max(0.05 * s.l.min(o.l)) {
                continue;
            }
            let gap = dot(to, s.inward);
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
    let rim: f64 = sides.iter().map(|s| s.l).sum();
    (rim > 1e-9 && area > 0.0).then_some(2.0 * area / rim)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat cap made of cells with the widths `w` and heights `h`: '#' is material, the rows
    /// from the top down. With `flip`, the corners of each triangle run the other way round.
    fn cap(rows: &[&str], w: &[f64], h: &[f64], flip: bool) -> Face {
        let nx = w.len() + 1;
        let at = |d: &[f64], k: usize| d[..k].iter().sum::<f64>();
        let mut vertices = Vec::new();
        for r in 0..=h.len() {
            for c in 0..nx {
                vertices.push([at(w, c), -at(h, r), 0.0]);
            }
        }
        let mut triangles = Vec::new();
        for (r, row) in rows.iter().enumerate() {
            for (c, cell) in row.chars().enumerate() {
                if cell == '#' {
                    let (a, b) = (r * nx + c, (r + 1) * nx + c);
                    triangles.extend([[b, b + 1, a + 1], [b, a + 1, a]]);
                }
            }
        }
        if flip {
            triangles.iter_mut().for_each(|t| t.reverse());
        }
        Face {
            tolerance: 0.0,
            id: 0,
            kind: "plane".into(),
            area: 0.0,
            normal: [0.0, 0.0, 1.0],
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            vertices,
            triangles,
        }
    }

    fn assert_stroke(rows: &[&str], w: &[f64], h: &[f64], want: f64) {
        for flip in [false, true] {
            let got = stroke_width(&cap(rows, w, h, flip));
            assert!(
                got.is_some_and(|g| (g - want).abs() < 1e-9),
                "{rows:?} flip {flip}: {got:?}, not {want}"
            );
        }
    }

    #[test]
    fn a_gap_of_air_in_a_letter_is_not_its_stroke() {
        // A U with arms of 0.6 mm and a slot of 0.3 mm.
        assert_stroke(&["#.#", "###"], &[0.6, 0.3, 0.6], &[1.9, 0.6], 0.6);
        // An E 2.5 mm high: three arms of 0.6 mm, gaps of 0.35 mm.
        let e = ["##", "#.", "##", "#.", "##"];
        assert_stroke(&e, &[0.6, 0.9], &[0.6, 0.35, 0.6, 0.35, 0.6], 0.6);
        // A box O with a counter 0.2 mm wide.
        let o = ["###", "#.#", "###"];
        assert_stroke(&o, &[0.6, 0.2, 0.6], &[0.6, 1.3, 0.6], 0.6);
    }

    #[test]
    fn a_letter_with_one_thin_arm_measures_that_arm() {
        // The slot (0.3 mm) is narrower than both arms; the right arm is the narrowest material.
        assert_stroke(&["#.#", "###"], &[0.6, 0.3, 0.4], &[1.9, 0.6], 0.4);
    }
}
