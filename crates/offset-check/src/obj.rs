//! Reads the floor of a pocket from a Wavefront OBJ model: the faces that look
//! up (+Z) at one height, and the loops that bound them. Source: the public
//! OBJ format (`v` and `f` lines); the boundary rule is our own: an edge that
//! no other upward face at that height shares is on the boundary. An inner
//! loop is an island only where a wall rises above the floor; a bore that
//! goes down from the floor is not an obstacle to a tool that cuts above it.

use std::collections::{HashMap, HashSet};

use crate::geom::{Loop, P2, area};
use crate::offset::Region;

type Key = (i64, i64);
type Edge = (Key, Key);

const EPS: f64 = 1e-6;

fn key(p: P2) -> Key {
    // Snap to 1e-6 mm so that equal vertices compare equal.
    ((p[0] / EPS).round() as i64, (p[1] / EPS).round() as i64)
}

fn vertex(w: impl Iterator<Item = String>, n: usize) -> Result<[f64; 3], String> {
    let c: Vec<f64> = w
        .take(3)
        .map(|t| t.parse::<f64>())
        .collect::<Result<_, _>>()
        .map_err(|e| format!("obj line {n}: {e}"))?;
    match c[..] {
        [x, y, z] if c.iter().all(|v| v.is_finite()) => Ok([x, y, z]),
        _ => Err(format!("obj line {n}: bad vertex")),
    }
}

/// The region of the upward faces at height `z`: the largest loop is the
/// outer boundary, the other loops are islands when a wall rises above `z`
/// along one of their edges, and are filled (dropped) otherwise.
pub fn floor_region(obj: &str, z: f64) -> Result<Region, String> {
    let mut verts: Vec<[f64; 3]> = Vec::new();
    let mut edges: HashMap<Edge, (P2, P2)> = HashMap::new();
    // Edges (both ways round) at height `z` of a face that reaches above it.
    let mut up: HashSet<Edge> = HashSet::new();
    let mut faces = 0usize;
    for (i, line) in obj.lines().enumerate() {
        let n = i + 1;
        let mut w = line.split_whitespace();
        match w.next() {
            Some("v") => verts.push(vertex(w.map(String::from), n)?),
            Some("f") => {
                let mut poly: Vec<[f64; 3]> = Vec::new();
                for t in w {
                    // "i", "i/t" or "i/t/n"; indices count from 1.
                    let idx: usize = t
                        .split('/')
                        .next()
                        .and_then(|s| s.parse().ok())
                        .ok_or_else(|| format!("obj line {n}: bad face index"))?;
                    poly.push(
                        *idx.checked_sub(1)
                            .and_then(|k| verts.get(k))
                            .ok_or_else(|| format!("obj line {n}: face index out of range"))?,
                    );
                }
                let at_z = |p: &[f64; 3]| (p[2] - z).abs() <= EPS;
                if poly.len() < 3 {
                    continue;
                }
                if poly.iter().any(|p| p[2] > z + EPS) {
                    for k in 0..poly.len() {
                        let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                        if at_z(&a) && at_z(&b) {
                            let (ka, kb) = (key([a[0], a[1]]), key([b[0], b[1]]));
                            up.insert((ka, kb));
                            up.insert((kb, ka));
                        }
                    }
                }
                if !poly.iter().all(at_z) {
                    continue;
                }
                let flat: Loop = poly.iter().map(|p| [p[0], p[1]]).collect();
                if area(&flat) <= 0.0 {
                    continue; // faces down (or a sliver)
                }
                faces += 1;
                for k in 0..flat.len() {
                    let (a, b) = (flat[k], flat[(k + 1) % flat.len()]);
                    // A shared edge appears once each way: the pair cancels.
                    if edges.remove(&(key(b), key(a))).is_none() {
                        edges.insert((key(a), key(b)), (a, b));
                    }
                }
            }
            _ => {}
        }
    }
    if faces == 0 {
        return Err(format!("obj: no upward face at Z {z}"));
    }
    let mut next: HashMap<Key, Vec<(P2, P2)>> = HashMap::new();
    for (&(ka, _), &seg) in &edges {
        next.entry(ka).or_default().push(seg);
    }
    let mut used: HashSet<Edge> = HashSet::new();
    let mut loops: Vec<(Loop, bool)> = Vec::new();
    let mut starts: Vec<Edge> = edges.keys().copied().collect();
    starts.sort();
    for s in starts {
        if used.contains(&s) {
            continue;
        }
        let (mut l, mut wall) = (Loop::new(), false);
        let mut cur = edges[&s];
        loop {
            let id = (key(cur.0), key(cur.1));
            if !used.insert(id) {
                return Err("obj: the boundary does not close".into());
            }
            l.push(cur.0);
            wall |= up.contains(&id);
            if key(cur.1) == s.0 {
                break;
            }
            // At a vertex where loops touch, take any unused edge.
            cur = *next
                .get(&key(cur.1))
                .and_then(|v| v.iter().find(|e| !used.contains(&(key(e.0), key(e.1)))))
                .ok_or("obj: the boundary does not close")?;
        }
        loops.push((l, wall));
    }
    loops.sort_by(|a, b| area(&b.0).abs().total_cmp(&area(&a.0).abs()));
    let mut it = loops.into_iter();
    let outer = it.next().ok_or("obj: no boundary")?.0;
    Ok(Region {
        outer,
        holes: it.filter(|l| l.1).map(|l| l.0).collect(),
    })
}

/// The extreme of the model on one side (`+x`, `-x`, `+y`, `-y`): the axis,
/// the sign, and the largest value of `sign * coordinate` over all vertices.
pub fn extreme(obj: &str, side: &str) -> Result<(usize, f64, f64), String> {
    let axis = usize::from(side.ends_with('y'));
    let sign = if side.starts_with('-') { -1.0 } else { 1.0 };
    let mut best: Option<f64> = None;
    for (i, line) in obj.lines().enumerate() {
        let mut w = line.split_whitespace();
        if w.next() == Some("v") {
            let v = vertex(w.map(String::from), i + 1)?;
            let c = v[axis] * sign;
            best = Some(best.map_or(c, |e| e.max(c)));
        }
    }
    Ok((axis, sign, best.ok_or("obj: no vertex")?))
}

/// Opens one side of a pocket: the outer boundary points that lie on the
/// model's extreme at `side` move out by `extend` mm. A pocket that runs out
/// through the model's side has no wall there; the tool leaves the stock, so
/// the offset must not close the end.
pub fn open_side(mut r: Region, obj: &str, side: &str, extend: f64) -> Result<Region, String> {
    let (axis, sign, extreme) = extreme(obj, side)?;
    let mut moved = 0;
    for p in &mut r.outer {
        if (p[axis] * sign - extreme).abs() <= EPS {
            p[axis] += sign * extend;
            moved += 1;
        }
    }
    if moved == 0 {
        return Err(format!(
            "obj: the pocket does not reach the {side} side of the model"
        ));
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_open_side_moves_out_and_a_closed_side_is_an_error() {
        let plate = "v 0 0 5\nv 10 0 5\nv 10 10 5\nv 0 10 5\nv 0 0 0\nv 30 0 0\nf 1 2 3 4\n";
        let r = floor_region(plate, 5.0).unwrap();
        let o = open_side(r.clone(), plate, "-x", 20.0).unwrap();
        assert!((area(&o.outer).abs() - 300.0).abs() < 1e-9);
        // The model reaches x 30, the pocket only x 10: no wall to open.
        assert!(open_side(r, plate, "+x", 20.0).is_err());
    }

    /// A 10 x 10 floor with a 2 x 2 hole (no face there), and a down face.
    const PLATE: &str = "v 0 0 5\nv 10 0 5\nv 10 10 5\nv 0 10 5\n\
        v 4 4 5\nv 6 4 5\nv 6 6 5\nv 4 6 5\n\
        v 0 0 0\nv 10 0 0\nv 10 10 0\nv 0 10 0\n\
        f 1 2 6 5\nf 2 3 7 6\nf 3 4 8 7\nf 4 1 5 8\n\
        f 9 11 10 9\n";

    #[test]
    fn a_bore_that_goes_down_is_filled() {
        let r = floor_region(PLATE, 5.0).unwrap();
        assert!((area(&r.outer).abs() - 100.0).abs() < 1e-9);
        assert!(r.holes.is_empty());
    }

    #[test]
    fn a_wall_that_rises_makes_an_island() {
        // The same plate, with a wall that rises from one edge of the hole.
        let plate = format!("{PLATE}v 4 4 8\nv 6 4 8\nf 5 6 14 13\n");
        let r = floor_region(&plate, 5.0).unwrap();
        assert!((area(&r.outer).abs() - 100.0).abs() < 1e-9);
        assert_eq!(r.holes.len(), 1);
        assert!((area(&r.holes[0]).abs() - 4.0).abs() < 1e-9);
    }

    #[test]
    fn no_face_at_that_height_is_an_error() {
        assert!(floor_region(PLATE, 7.0).is_err());
    }

    #[test]
    fn bad_input_is_an_error_not_a_crash() {
        assert!(floor_region("v 1 x 3\n", 0.0).is_err());
        assert!(floor_region("v 1 2\n", 0.0).is_err());
        assert!(floor_region("v 0 0 0\nf 1 2 3\n", 0.0).is_err());
        assert!(floor_region("f 0 1 2\n", 0.0).is_err());
        assert!(floor_region("", 0.0).is_err());
    }
}
