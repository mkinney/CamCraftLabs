//! The stand-in for a face that cannot be read (CamCraftLabs#1630): flat pieces over its boundary, so
//! that the part stays closed for the rays of the checks and for the volume. It has the kind
//! `UNREAD`, and the analysis says about it only that it is not checked.
//! Provenance: our own code; the plane of a loop is Newell's method (textbook geometry).

use crate::mesh::{PlaneChart, mesh_face};
use crate::surfaces::{UNREAD_SURFACES, entity_table};
use machinability::brep::{Face, UNREAD};
use machinability::geom::{V, add, cross, len, scale, sub, unit};
use std::collections::BTreeSet;

/// The sum of the areas that the loop goes round, as a vector square to them.
fn round(lp: &[V]) -> V {
    let next = lp.iter().cycle().skip(1);
    let all = lp.iter().zip(next).map(|(a, b)| cross(*a, *b));
    scale(all.fold([0.0; 3], add), 0.5)
}

/// A flat piece over the loops, square to `n`.
fn cover(loops: &[Vec<V>], n: V) -> Option<(Vec<V>, Vec<[usize; 3]>)> {
    let first = *loops.first()?.first()?;
    let n = unit(n);
    let side = if n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let x = unit(cross(n, side));
    let chart = PlaneChart {
        o: first,
        x,
        y: cross(n, x),
    };
    let m = mesh_face(&chart, loops, 1.0, 1.0).ok()?;
    (!m.triangles.is_empty()).then_some((m.vertices, m.triangles))
}

/// The stand-in for face `id` with these boundary loops (model units; `k` makes them mm): one flat
/// piece with holes where it can be, else a piece over each loop (a band between two rims).
pub fn face(id: usize, loops: &[Vec<V>], k: f64) -> Face {
    let areas: Vec<V> = loops.iter().map(|l| round(l)).collect();
    let largest = areas.iter().copied();
    let largest = largest.max_by(|a, b| len(*a).total_cmp(&len(*b)));
    let all = largest.and_then(|n| cover(loops, n));
    let pieces = all.map(|x| vec![x]).unwrap_or_else(|| {
        let each = loops.iter().zip(&areas);
        each.filter_map(|(l, n)| cover(std::slice::from_ref(l), *n))
            .collect()
    });
    let (mut vertices, mut triangles) = (Vec::new(), Vec::new());
    let (mut area, mut normal) = (0.0, [0.0; 3]);
    for (points, tris) in pieces {
        let base = vertices.len();
        vertices.extend(points.iter().map(|p| scale(*p, k)));
        for t in tris {
            let t = t.map(|i| base + i);
            let [a, b, c] = t.map(|i| vertices[i]);
            let n = scale(cross(sub(b, a), sub(c, a)), 0.5);
            area += len(n);
            normal = add(normal, n);
            triangles.push(t);
        }
    }
    Face {
        id,
        kind: UNREAD.into(),
        area,
        normal: unit(normal),
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices,
        triangles,
    }
}

type Key = [i64; 3];

/// The sides of the triangles of a face, each in the direction it is gone along.
fn sides(f: &Face) -> impl Iterator<Item = (Key, Key)> + '_ {
    let key = |i: usize| {
        let p = f.vertices.get(i).copied().unwrap_or_default();
        p.map(|x| (x * 1e5).round() as i64)
    };
    let of = move |t: &[usize; 3]| {
        let [a, b, c] = t.map(key);
        [(a, b), (b, c), (c, a)]
    };
    f.triangles.iter().flat_map(of)
}

/// Turns each stand-in of the shell to the side of the faces round it: two triangles that share a
/// side go along it in opposite directions.
pub fn turn(faces: &mut [Face]) {
    if faces.iter().all(|f| f.kind != UNREAD) {
        return;
    }
    let read = faces.iter().filter(|f| f.kind != UNREAD);
    let known: BTreeSet<(Key, Key)> = read.flat_map(sides).collect();
    for f in faces.iter_mut().filter(|f| f.kind == UNREAD) {
        let same = sides(f).filter(|s| known.contains(s)).count();
        let against = sides(f).filter(|(a, b)| known.contains(&(*b, *a))).count();
        if same > against {
            f.triangles.iter_mut().for_each(|t| t.swap(1, 2));
            f.normal = scale(f.normal, -1.0);
        }
    }
}

/// The STEP text with a plane in place of each surface that the reader does not take, so that the
/// other faces of the shell are still read. The faces on such a plane get stand-ins.
pub fn planes(text: &str) -> String {
    let all = entity_table(text);
    let numbers = all.iter().filter_map(|(id, _, _)| id.parse::<u64>().ok());
    // A complex entity is not in the table; its number is only known to be another one.
    let refs = text.split('#').skip(1).filter_map(|s| {
        let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
        s[..end].parse::<u64>().ok()
    });
    let free = numbers.chain(refs).max().unwrap_or(0) + 1;
    let mut out = text.to_string();
    for (id, kind, args) in &all {
        if UNREAD_SURFACES.iter().any(|(k, _)| k == kind) {
            let old = format!("{kind}{args}");
            let at = out.match_indices(&old).map(|(i, _)| i).find(|i| {
                let before = out[..*i].trim_end().trim_end_matches('=').trim_end();
                before.ends_with(&format!("#{id}"))
            });
            if let Some(i) = at {
                out.replace_range(i..i + old.len(), &format!("PLANE('',#{})", free + 3));
            }
        }
    }
    let place = format!(
        "DATA;\n#{}=CARTESIAN_POINT('',(0.,0.,0.));\n#{}=DIRECTION('',(0.,0.,1.));\n\
         #{}=DIRECTION('',(1.,0.,0.));\n#{}=AXIS2_PLACEMENT_3D('',#{},#{},#{});",
        free,
        free + 1,
        free + 2,
        free + 3,
        free,
        free + 1,
        free + 2
    );
    out.replacen("DATA;", &place, 1)
}
