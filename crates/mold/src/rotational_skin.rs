//! Which faces of a rotationally molded part (CamCraftLabs#618) are its outside skin, the side
//! that the mold forms; the other skin is formed by the powder. A closed hollow part has two
//! skins that do not touch. An open part (a bin, a tray, a case, a tank cut open) has one skin,
//! joined at its rim: there the side of each wall that faces the surroundings is the mold side.
//! Provenance: our own geometry (docs/decisions/618-rotational-molding.md).

use crate::sample::{Field, WALL_BALL_SHARE, WALL_OPPOSITE};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, cross, dot, scale, unit};
use std::collections::{BTreeMap, BTreeSet};

/// Mesh points closer than this (mm) are one point when skins are told apart.
const SAME_POINT: f64 = 1e-4;
/// Rays of the open test at each point: the normal, and this many around it at `TILT_DEG`.
const AROUND: usize = 8;
/// Angle of the tilted rays from the normal, degrees (our own choice: a wide fan that a bin's
/// floor sees mostly as wall and its outside bottom sees as open).
const TILT_DEG: f64 = 60.0;
/// Points of a face that the open and hollow tests use, spread over its samples.
const POINTS: usize = 3;
/// A surface point rises above a point's plane when it lies more than this (mm) beyond it
/// along the point's normal (our own choice: above the sag of a meshed curve, below a wall).
const RISE: f64 = 0.5;
/// A face is the inside skin of its wall when its score (its share of open rays plus its share
/// of points not in a hollow, 0 to 2) is at least this much below the score of the face across
/// the wall (our own choice). The two faces of a solid fin or web score about the same and stay
/// outside skin; so do the two faces of a plate with a boss on one side.
const MARGIN: f64 = 0.5;
/// The lower faces are an inside skin only when they are at least this share of the skin's
/// area (our own choice): the inside of an open hollow part is about as large as its outside,
/// and a bore or a pocket of a solid part is much smaller.
const SKIN_SHARE: f64 = 0.25;

/// The faces of the outside skin. The faces joined, by an edge or a shared mesh point, to the
/// face with the part's highest point along X are one skin; a closed hollow part's inside skin
/// (and any other closed void) is not joined to it. In that skin, a wall whose both faces are in
/// it and whose one face scores much lower than the other (it is less open to the surroundings
/// and in a hollow of the part: the inside of a bin, a tray, a case or a hollow rib) has that face
/// on the powder side. Those faces are left out when they are `SKIN_SHARE` of the skin's area;
/// else the skin is all outside.
pub fn outside_faces(brep: &Brep, mesh: &Mesh, field: &Field) -> BTreeSet<usize> {
    let joined = joined_skin(brep);
    let inside: BTreeSet<usize> = lower_side(brep, mesh, field, &joined);
    let area = |keep: &dyn Fn(usize) -> bool| -> f64 {
        brep.faces
            .iter()
            .filter(|f| keep(f.id))
            .map(|f| f.area)
            .sum()
    };
    if area(&|f| inside.contains(&f)) < SKIN_SHARE * area(&|f| joined.contains(&f)) {
        return joined;
    }
    joined.into_iter().filter(|f| !inside.contains(f)).collect()
}

/// The faces joined to the face with the highest point along X.
fn joined_skin(brep: &Brep) -> BTreeSet<usize> {
    let n = brep.faces.len();
    let mut root: Vec<usize> = (0..n).collect();
    fn find(root: &mut [usize], mut i: usize) -> usize {
        while root[i] != i {
            root[i] = root[root[i]];
            i = root[i];
        }
        i
    }
    let join = |root: &mut Vec<usize>, a: usize, b: usize| {
        let (x, y) = (find(root, a), find(root, b));
        root[x] = y;
    };
    for e in &brep.edges {
        if let [a, b] = e.faces.as_slice()
            && *a < n
            && *b < n
        {
            join(&mut root, *a, *b);
        }
    }
    let key = |v: &V| v.map(|x| (x / SAME_POINT).round() as i64);
    let mut first: BTreeMap<[i64; 3], usize> = BTreeMap::new();
    let mut top: Option<(f64, usize)> = None;
    for (i, f) in brep.faces.iter().enumerate() {
        for v in &f.vertices {
            if top.is_none_or(|(x, _)| v[0] > x) {
                top = Some((v[0], i));
            }
            match first.get(&key(v)) {
                Some(&j) if j != i => join(&mut root, i, j),
                Some(_) => {}
                None => {
                    first.insert(key(v), i);
                }
            }
        }
    }
    let Some((_, t)) = top else {
        return BTreeSet::new();
    };
    let r = find(&mut root, t);
    (0..n)
        .filter(|&i| find(&mut root, i) == r)
        .filter_map(|i| brep.faces.get(i).map(|f| f.id))
        .collect()
}

/// The powder side of `skin`. The seeds are the faces that score `MARGIN` lower than the face
/// across their wall. From them the side spreads to each neighbour (by an edge or a shared mesh
/// point) that scores lower than the face across its own wall, when neither that face nor the
/// neighbour is the face across an inside face. So one skin gets one side up to the rim, and a
/// small face (a corner round) that scores only a little lower than its outside joins the
/// inside with its neighbours instead of being left on the outside.
fn lower_side(brep: &Brep, mesh: &Mesh, field: &Field, skin: &BTreeSet<usize>) -> BTreeSet<usize> {
    let (across, scores) = across_and_scores(brep, mesh, field, skin);
    let score = |f: &usize| scores.get(f).copied().unwrap_or(f64::MAX);
    let mut inside: BTreeSet<usize> = across
        .iter()
        .filter(|(f, g)| score(f) + MARGIN <= score(g))
        .map(|(f, _)| *f)
        .collect();
    let near = neighbours(brep);
    let mut todo: Vec<usize> = inside.iter().copied().collect();
    while let Some(f) = todo.pop() {
        for h in near.get(&f).into_iter().flatten() {
            let Some(g) = across.get(h) else {
                continue;
            };
            let outer_of_inside = inside.iter().any(|i| across.get(i) == Some(h));
            if inside.contains(h) || inside.contains(g) || outer_of_inside || score(h) >= score(g) {
                continue;
            }
            inside.insert(*h);
            todo.push(*h);
        }
    }
    inside
}

/// The faces of each face: joined by an edge, or sharing a mesh point.
fn neighbours(brep: &Brep) -> BTreeMap<usize, BTreeSet<usize>> {
    let id = |i: usize| brep.faces.get(i).map(|f| f.id);
    let mut near: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    let mut pair = |a: usize, b: usize| {
        if a != b {
            near.entry(a).or_default().insert(b);
            near.entry(b).or_default().insert(a);
        }
    };
    for e in &brep.edges {
        if let [a, b] = e.faces.as_slice()
            && let (Some(a), Some(b)) = (id(*a), id(*b))
        {
            pair(a, b);
        }
    }
    let key = |v: &V| v.map(|x| (x / SAME_POINT).round() as i64);
    let mut at: BTreeMap<[i64; 3], BTreeSet<usize>> = BTreeMap::new();
    for f in &brep.faces {
        for v in &f.vertices {
            at.entry(key(v)).or_default().insert(f.id);
        }
    }
    for fs in at.values() {
        for a in fs {
            for b in fs {
                pair(*a, *b);
            }
        }
    }
    near
}

/// For each face of `skin` whose face across its wall is in `skin` too: that face, and the
/// scores of both. The face across is the one that most of the face's wall measures (sample rays
/// that meet a face looking back, with a ball as for a wall) reach.
type Across = (BTreeMap<usize, usize>, BTreeMap<usize, f64>);
fn across_and_scores(brep: &Brep, mesh: &Mesh, field: &Field, skin: &BTreeSet<usize>) -> Across {
    let mut across: BTreeMap<usize, BTreeMap<usize, usize>> = BTreeMap::new();
    let mut points: BTreeMap<usize, Vec<(V, V)>> = BTreeMap::new();
    for (i, sm) in field.samples.iter().enumerate() {
        points.entry(sm.face).or_default().push((sm.p, sm.n));
        let (Some(Some((d, g))), Some(facing), Some(ball)) =
            (field.ray.get(i), field.facing.get(i), field.ball.get(i))
        else {
            continue;
        };
        if *g != sm.face && *facing <= WALL_OPPOSITE && *ball >= WALL_BALL_SHARE * d {
            *across.entry(sm.face).or_default().entry(*g).or_insert(0) += 1;
        }
    }
    // The surface points: the mesh corners and the samples between them (a large plane has
    // corners only at its edges).
    let corners: Vec<V> = brep
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter().copied())
        .chain(field.samples.iter().map(|sm| sm.p))
        .collect();
    let mut scores: BTreeMap<usize, f64> = BTreeMap::new();
    let mut score = |f: usize| -> f64 {
        *scores.entry(f).or_insert_with(|| {
            let pts = spread(points.get(&f).map_or(&[], Vec::as_slice));
            openness(mesh, &pts) + 1.0 - hollow(&corners, &pts)
        })
    };
    let mut pairs = BTreeMap::new();
    for (f, to) in &across {
        let Some((g, _)) = to.iter().max_by_key(|(g, k)| (**k, std::cmp::Reverse(**g))) else {
            continue;
        };
        if skin.contains(f) && skin.contains(g) {
            score(*f);
            score(*g);
            pairs.insert(*f, *g);
        }
    }
    (pairs, scores)
}

/// Up to `POINTS` of the samples, spread over them.
fn spread(pts: &[(V, V)]) -> Vec<(V, V)> {
    let step = pts.len().div_ceil(POINTS).max(1);
    pts.iter().step_by(step).copied().collect()
}

/// The share of the points that lie in a hollow of the part: in each of `AROUND` directions
/// along the point's plane, some surface point of the part rises `RISE` above that plane. The floor and
/// the inside walls of a bin or a tray are in a hollow; a face on the part's hull, or a plate
/// beside a boss, is not. No points count as not in a hollow.
fn hollow(corners: &[V], pts: &[(V, V)]) -> f64 {
    if pts.is_empty() {
        return 0.0;
    }
    let inside = pts
        .iter()
        .filter(|(p, n)| {
            let n = unit(*n);
            let (u, v) = basis(n);
            let mut seen = [false; AROUND];
            for c in corners {
                let d = [c[0] - p[0], c[1] - p[1], c[2] - p[2]];
                if dot(d, n) <= RISE {
                    continue;
                }
                let phi = dot(d, v).atan2(dot(d, u)).rem_euclid(std::f64::consts::TAU);
                let k = (phi / std::f64::consts::TAU * AROUND as f64) as usize;
                if let Some(s) = seen.get_mut(k.min(AROUND - 1)) {
                    *s = true;
                }
            }
            seen.iter().all(|s| *s)
        })
        .count();
    inside as f64 / pts.len() as f64
}

/// The share of rays from the points that leave the part: along the normal and fanned around
/// it. No points count as open.
fn openness(mesh: &Mesh, pts: &[(V, V)]) -> f64 {
    if pts.is_empty() {
        return 1.0;
    }
    let (mut free, mut all) = (0usize, 0usize);
    for (p, n) in pts {
        let n = unit(*n);
        let o = add(*p, scale(n, 1e-3));
        for d in fan(n) {
            all += 1;
            if !mesh.blocked(o, d) {
                free += 1;
            }
        }
    }
    free as f64 / all.max(1) as f64
}

/// Two unit directions square to the unit normal `n` and to each other.
fn basis(n: V) -> (V, V) {
    let a = if n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(n, a));
    (u, cross(n, u))
}

/// The normal `n` and `AROUND` directions at `TILT_DEG` from it.
fn fan(n: V) -> Vec<V> {
    let (u, v) = basis(n);
    let (c, s) = (TILT_DEG.to_radians().cos(), TILT_DEG.to_radians().sin());
    let mut out = vec![n];
    for k in 0..AROUND {
        let phi = std::f64::consts::TAU * k as f64 / AROUND as f64;
        let side = add(scale(u, phi.cos()), scale(v, phi.sin()));
        out.push(unit(add(scale(n, c), scale(side, s))));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fan_is_the_normal_and_rays_at_the_tilt() {
        for n in [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], unit([1.0, -2.0, 0.5])] {
            let f = fan(n);
            assert_eq!(f.len(), AROUND + 1);
            assert!((dot(f[0], n) - 1.0).abs() < 1e-12);
            for d in &f[1..] {
                assert!((dot(*d, n) - TILT_DEG.to_radians().cos()).abs() < 1e-9);
            }
        }
    }
}
