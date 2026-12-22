//! Face neighbours, connected groups of faces, and the shape of an edge (concave, sharp) from
//! the mesh next to it. Provenance: our own geometry on the B-rep of machinability's reader.

use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};

/// The point of triangle `abc` closest to `p` (by the regions of the triangle: corners,
/// sides, inside). Our own code of the textbook construction.
pub fn closest_on_triangle(p: V, a: V, b: V, c: V) -> V {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return add(a, scale(ab, d1 / (d1 - d3)));
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return add(a, scale(ac, d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return add(b, scale(sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6))));
    }
    let denom = 1.0 / (va + vb + vc);
    add(a, add(scale(ab, vb * denom), scale(ac, vc * denom)))
}

/// The triangle of `f` nearest to `p`: a point of it just inside the face next to `p`, and
/// its normal.
pub fn near(f: &Face, p: V) -> Option<(V, V)> {
    f.triangles
        .iter()
        .filter_map(|t| {
            let a = *f.vertices.get(t[0])?;
            let b = *f.vertices.get(t[1])?;
            let c = *f.vertices.get(t[2])?;
            let x = cross(sub(b, a), sub(c, a));
            let l = len(x);
            if l < 1e-12 {
                return None;
            }
            let q = closest_on_triangle(p, a, b, c);
            let centre = scale(add(add(a, b), c), 1.0 / 3.0);
            let inward = sub(centre, q);
            let step = len(inward).min(1e-2);
            let inside = if step > 0.0 {
                add(q, scale(inward, step / len(inward)))
            } else {
                q
            };
            Some((len(sub(q, p)), inside, scale(x, 1.0 / l)))
        })
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .map(|(_, c, n)| (c, n))
}

/// True when face `b` bends towards the front of face `a` at `mid`: an inside corner.
pub fn is_concave(a: &Face, b: &Face, mid: V) -> bool {
    match (near(a, mid), near(b, mid)) {
        (Some((_, na)), Some((cb, _))) => dot(sub(cb, mid), na) > 1e-7,
        _ => false,
    }
}

/// The fewest distinct mesh points a sphere is fitted to: 4 fit any sphere through them, 5 leave
/// one check; 6 leave two (the coarsest sphere octant, a 2 by 2 grid, has 7 distinct points).
const SPHERE_MIN_POINTS: usize = 6;

/// The centre of the sphere that the mesh points of `f` lie on (within 1e-3 mm), or None when the
/// face is not a piece of a sphere. The reader's mesh has some points in the middle of a chord,
/// inside the surface, so up to a quarter of the points may be left out, the innermost first.
/// Any 4 points that are not in one plane lie on some sphere, so the fit must keep at least
/// `SPHERE_MIN_POINTS` distinct points: a slightly warped 4-point face is no sphere.
fn sphere_centre(f: &Face) -> Option<V> {
    let mut points = f.vertices.clone();
    points.sort_by(|a, b| {
        (a[0].total_cmp(&b[0]))
            .then(a[1].total_cmp(&b[1]))
            .then(a[2].total_cmp(&b[2]))
    });
    points.dedup();
    if points.len() < SPHERE_MIN_POINTS {
        return None;
    }
    // Left out in batches, so a large face that is no sphere costs a few fits, not one per point.
    let batch = (points.len() / 32).max(1);
    let fewest = (points.len() - points.len() / 4).max(SPHERE_MIN_POINTS);
    loop {
        let centre = fit_sphere(&points)?;
        let off = |p: &V| len(sub(*p, centre));
        points.sort_by(|a, b| off(a).total_cmp(&off(b)));
        let (lo, middle, hi) = (
            off(points.first()?),
            off(points.get(points.len() / 2)?),
            off(points.last()?),
        );
        if (middle - lo).max(hi - middle) < 1e-3 {
            return Some(centre);
        }
        if points.len() <= fewest {
            return None;
        }
        points.drain(..batch.min(points.len() - fewest));
    }
}

/// The least-squares sphere centre of `points`, from `2 c.p + k = p.p`; None when they name no
/// sphere (in one plane, or too few).
fn fit_sphere(points: &[V]) -> Option<V> {
    let first = *points.first()?;
    // Rows of the normal equations, with points taken from the first one (better conditioned).
    let mut m = [[0.0f64; 5]; 4];
    for v in points {
        let q = sub(*v, first);
        let row = [2.0 * q[0], 2.0 * q[1], 2.0 * q[2], 1.0, dot(q, q)];
        for i in 0..4 {
            for j in 0..5 {
                m[i][j] += row[i] * row[j];
            }
        }
    }
    for c in 0..4 {
        let best = (c..4).max_by(|a, b| m[*a][c].abs().total_cmp(&m[*b][c].abs()))?;
        m.swap(c, best);
        if m[c][c].abs() < 1e-9 {
            return None;
        }
        let pivot = m[c];
        for (r, row) in m.iter_mut().enumerate() {
            if r != c {
                let k = row[c] / pivot[c];
                for (x, p) in row.iter_mut().zip(pivot) {
                    *x -= k * p;
                }
            }
        }
    }
    let q = [m[0][4] / m[0][0], m[1][4] / m[1][1], m[2][4] / m[2][2]];
    Some(add(first, q))
}

/// The outward normal of `f` at its point `p`. A cylinder's own normal, along the radius: its
/// nearest triangle leans by up to half a mesh step, which made the tangent rounding of an inside
/// corner look sharp (CamCraftLabs#428). The same for a sphere, the patch where three roundings
/// meet (CamCraftLabs#565), with its centre from the mesh points. Any other face: the normal of
/// the nearest triangle.
fn normal_at(f: &Face, p: V) -> Option<V> {
    if !matches!(f.kind.as_str(), "plane" | "cylinder" | "cone" | "torus")
        && let Some(c) = sphere_centre(f)
        && let Some((_, mesh)) = near(f, p)
    {
        let out = unit(sub(p, c));
        // The mesh says which side is outward.
        return Some(if dot(out, mesh) < 0.0 {
            scale(out, -1.0)
        } else {
            out
        });
    }
    if let ("cylinder", Some(a), Some(o), Some(concave)) =
        (f.kind.as_str(), f.axis, f.origin, f.concave)
    {
        let (a, d) = (unit(a), sub(p, o));
        let out = unit(sub(d, scale(a, dot(d, a))));
        if len(out) > 0.5 {
            return Some(if concave { scale(out, -1.0) } else { out });
        }
    }
    near(f, p).map(|(_, n)| n)
}

/// True when the two faces meet at an angle at `mid` (not tangent).
pub fn is_sharp(a: &Face, b: &Face, mid: V) -> bool {
    match (normal_at(a, mid), normal_at(b, mid)) {
        (Some(na), Some(nb)) => len(cross(na, nb)) > 0.02,
        _ => false,
    }
}

/// The two faces of an edge, when it has two.
pub fn pair<'a>(brep: &'a Brep, e: &Edge) -> Option<(&'a Face, &'a Face)> {
    match e.faces.as_slice() {
        [a, b] if a != b => Some((brep.faces.get(*a)?, brep.faces.get(*b)?)),
        _ => None,
    }
}

/// The neighbours of each face (faces that share an edge with it).
pub fn adjacency(brep: &Brep) -> Vec<Vec<usize>> {
    let mut adj = vec![Vec::new(); brep.faces.len()];
    for e in &brep.edges {
        if let [a, b] = e.faces.as_slice()
            && a != b
            && *a < adj.len()
            && *b < adj.len()
        {
            if !adj[*a].contains(b) {
                adj[*a].push(*b);
            }
            if !adj[*b].contains(a) {
                adj[*b].push(*a);
            }
        }
    }
    adj
}

/// The faces of `ids` in groups that are connected through faces of `ids`.
pub fn connected(ids: &[usize], adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut left: Vec<usize> = ids.to_vec();
    left.sort_unstable();
    left.dedup();
    let mut out = Vec::new();
    while let Some(start) = left.pop() {
        let mut group = vec![start];
        let mut i = 0;
        while i < group.len() {
            let f = group[i];
            for n in adj.get(f).into_iter().flatten() {
                if let Some(k) = left.iter().position(|x| x == n) {
                    group.push(left.remove(k));
                }
            }
            i += 1;
        }
        group.sort_unstable();
        out.push(group);
    }
    out.sort();
    out
}

/// Groups of items that are joined when `joined(i, j)` holds (union-find).
pub fn cluster(n: usize, joined: impl Fn(usize, usize) -> bool) -> Vec<Vec<usize>> {
    cluster_later(n, |i| (i + 1..n).filter(|&j| joined(i, j)).collect())
}

/// [`cluster`] from the items after `i`, in order, that `i` is joined to.
pub(crate) fn cluster_later(n: usize, later: impl Fn(usize) -> Vec<usize>) -> Vec<Vec<usize>> {
    let mut root: Vec<usize> = (0..n).collect();
    fn find(root: &mut [usize], mut i: usize) -> usize {
        while root[i] != i {
            root[i] = root[root[i]];
            i = root[i];
        }
        i
    }
    for i in 0..n {
        for j in later(i) {
            let (a, b) = (find(&mut root, i), find(&mut root, j));
            root[a] = b;
        }
    }
    let mut groups: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
    for i in 0..n {
        let r = find(&mut root, i);
        groups.entry(r).or_default().push(i);
    }
    groups.into_values().collect()
}

/// A point on the face: the centre of its largest triangle (inside the face even when the
/// face has holes or is not convex).
pub fn face_point(f: &Face) -> V {
    let mut best: Option<(f64, V)> = None;
    for t in &f.triangles {
        let (Some(a), Some(b), Some(c)) = (
            f.vertices.get(t[0]),
            f.vertices.get(t[1]),
            f.vertices.get(t[2]),
        ) else {
            continue;
        };
        let area = len(cross(sub(*b, *a), sub(*c, *a)));
        if best.is_none_or(|(x, _)| area > x) {
            best = Some((area, scale(add(add(*a, *b), *c), 1.0 / 3.0)));
        }
    }
    best.map(|(_, p)| p).unwrap_or(f.origin.unwrap_or([0.0; 3]))
}

/// The middle of a set of points (for the place of a finding).
pub fn middle(points: &[V]) -> V {
    if points.is_empty() {
        return [0.0; 3];
    }
    let s = points.iter().fold([0.0; 3], |s, p| add(s, *p));
    scale(s, 1.0 / points.len() as f64)
}
