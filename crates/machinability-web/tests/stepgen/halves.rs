//! A solid turned about the Z axis whose round faces are each written as two halves, as many CAD
//! systems do, as STEP text (CamCraftLabs#1619). Our own code; the entities are those of ISO
//! 10303-42.

use super::{P, Step, X, Z};

/// The solid of `outline`, (radius, height) points listed as for [`super::turned::turned`]: the
/// material lies to the left of each line. Each cylinder, cone and circle comes in two halves.
pub fn turned_in_halves(outline: &[(f64, f64)]) -> String {
    let mut s = Step::new();
    let n = outline.len();
    // The two corners of each point, at 0 and 180 degrees; one on the axis.
    let corners: Vec<[(usize, P); 2]> = outline
        .iter()
        .map(|(r, z)| {
            let a = s.vertex([*r, 0.0, *z]);
            let b = if *r > 0.0 { s.vertex([-r, 0.0, *z]) } else { a };
            [a, b]
        })
        .collect();
    let rings: Vec<Option<[usize; 2]>> = outline
        .iter()
        .zip(&corners)
        .map(|((r, z), [a, b])| {
            let o = [0.0, 0.0, *z];
            (*r > 0.0).then(|| [s.arc(*a, *b, o, Z, X, *r), s.arc(*b, *a, o, Z, X, *r)])
        })
        .collect();
    let mut faces = Vec::new();
    for i in 0..n {
        let j = (i + 1) % n;
        let ((r0, z0), (r1, z1)) = (outline[i], outline[j]);
        if r0 == 0.0 && r1 == 0.0 {
            continue; // along the axis: no face
        }
        let (dr, dz) = (r1 - r0, z1 - z0);
        if dz == 0.0 {
            let up = dr < 0.0;
            let plane = s.plane([0.0, 0.0, z0], [0.0, 0.0, if up { 1.0 } else { -1.0 }], X);
            let (wide, narrow) = if r0 > r1 { (i, j) } else { (j, i) };
            let round = |[a, b]: [usize; 2], on: bool| {
                if on {
                    [(a, true), (b, true)]
                } else {
                    [(b, false), (a, false)]
                }
            };
            let outer = round(rings[wide].expect("a wide ring"), up);
            let inner = rings[narrow].map(|ring| round(ring, !up));
            let mut loops: Vec<&[(usize, bool)]> = vec![&outer];
            loops.extend(inner.iter().map(|l| &l[..]));
            faces.push(s.face_with_holes(plane, true, &loops));
            continue;
        }
        let out = dz > 0.0;
        let (low, high) = if out { (i, j) } else { (j, i) };
        let up = [0, 1].map(|k| s.line(corners[low][k], corners[high][k]));
        for k in 0..2 {
            let surface = if dr == 0.0 {
                s.cylinder([0.0, 0.0, z0], Z, X, r0)
            } else {
                // Placed at its wide end, widening along its own axis.
                let (z, axis) = if (dr > 0.0) == (dz > 0.0) {
                    (z0.max(z1), Z)
                } else {
                    (z0.min(z1), [0.0, 0.0, -1.0])
                };
                let half = (dr / dz).abs().atan();
                s.cone([0.0, 0.0, z], axis, X, r0.max(r1), half)
            };
            let mut around = Vec::new();
            around.extend(rings[low].map(|e| (e[k], true)));
            around.push((up[1 - k], true));
            around.extend(rings[high].map(|e| (e[k], false)));
            around.push((up[k], false));
            if !out {
                around.reverse();
                for e in &mut around {
                    e.1 = !e.1;
                }
            }
            faces.push(s.face(surface, out, &around));
        }
    }
    s.text(&faces)
}
