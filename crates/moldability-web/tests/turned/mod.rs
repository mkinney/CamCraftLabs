//! Turned test solids with true rounds (CamCraftLabs#1081): a profile (r, z) from the axis back to
//! the axis, each corner with its radius, turned about Z as two half turns of planes, cylinders,
//! cones and tori. Provenance: our own test geometry; the entities are those of ISO 10303-42.

use crate::stepgen::{P, Step, X, Z};

type P2 = [f64; 2];

/// A piece of the profile: from, to, and for a round its centre, radius and whether it turns to
/// the left (an outside round: the material is on the left of the profile).
struct Piece {
    from: P2,
    to: P2,
    round: Option<(P2, f64, bool)>,
}

fn unit(a: P2, b: P2) -> (P2, f64) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]);
    ([d[0] / l, d[1] / l], l)
}

/// The pieces of the chain of `corners` (point, radius; 0 for a sharp one).
fn pieces(corners: &[(P2, f64)]) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    let mut at = corners[0].0;
    for k in 1..corners.len() {
        let (p, r) = corners[k];
        if r <= 0.0 {
            out.push(Piece {
                from: at,
                to: p,
                round: None,
            });
            at = p;
            continue;
        }
        let ((u, _), (w, _)) = (unit(p, corners[k - 1].0), unit(p, corners[k + 1].0));
        let half = (u[0] * w[0] + u[1] * w[1]).acos() / 2.0;
        let (t, far) = (r / half.tan(), r / half.sin());
        let (m, _) = unit([0.0; 2], [u[0] + w[0], u[1] + w[1]]);
        let [a, b] = [u, w].map(|d| [p[0] + d[0] * t, p[1] + d[1] * t]);
        let centre = [p[0] + m[0] * far, p[1] + m[1] * far];
        out.push(Piece {
            from: at,
            to: a,
            round: None,
        });
        out.push(Piece {
            from: a,
            to: b,
            round: Some((centre, r, u[1] * w[0] - u[0] * w[1] > 0.0)),
        });
        at = b;
    }
    out
}

/// The STEP text of the solid that the profile `corners` makes, turned about Z.
pub fn turned(corners: &[(P2, f64)]) -> String {
    let mut s = Step::new();
    let faces = faces(&mut s, corners);
    s.text(&faces)
}

/// The faces of that solid, two for each piece of the profile, for a file of more than one solid.
pub fn faces(s: &mut Step, corners: &[(P2, f64)]) -> Vec<usize> {
    let all = pieces(corners);
    let on_axis = |p: P2| p[0] < 1e-9;
    // Each point of the profile: its two vertices, at x = r and x = -r, and the half circles.
    let points: Vec<P2> = (all.iter().map(|g| g.from))
        .chain(all.last().map(|g| g.to))
        .collect();
    let mut rings = Vec::new();
    for p in &points {
        let v = [1.0, -1.0].map(|c| [p[0] * c, 0.0, p[1]]);
        if on_axis(*p) {
            let v = s.vertex(v[0]);
            rings.push(([v, v], None));
        } else {
            let v = v.map(|v| s.vertex(v));
            let o = [0.0, 0.0, p[1]];
            let half = [
                s.arc(v[0], v[1], o, Z, X, p[0]),
                s.arc(v[1], v[0], o, Z, X, p[0]),
            ];
            rings.push((v, Some(half)));
        }
    }
    let mut faces = Vec::new();
    for (g, ends) in all.iter().zip(rings.windows(2)) {
        let (a, b) = (&ends[0], &ends[1]);
        let sides = [0, 1].map(|h| match g.round {
            None => s.line(a.0[h], b.0[h]),
            Some((o, r, left)) => {
                let c = [1.0, -1.0][h];
                let axis: P = [0.0, if left { -c } else { c }, 0.0];
                let x = [(g.from[0] - o[0]) / r * c, 0.0, (g.from[1] - o[1]) / r];
                s.arc(a.0[h], b.0[h], [o[0] * c, 0.0, o[1]], axis, x, r)
            }
        });
        let [dr, dz] = [g.to[0] - g.from[0], g.to[1] - g.from[1]];
        let foot = [0.0, 0.0, g.from[1]];
        for h in 0..2 {
            let (surface, same) = match g.round {
                Some((o, r, left)) => (s.torus([0.0, 0.0, o[1]], Z, X, o[0], r), left),
                None if dz.abs() < 1e-9 => {
                    let n = [0.0, 0.0, if dr > 0.0 { -1.0 } else { 1.0 }];
                    (s.plane(foot, n, X), true)
                }
                None if dr.abs() < 1e-9 => (s.cylinder(foot, Z, X, g.from[0]), dz > 0.0),
                None => {
                    let up = [0.0, 0.0, (dr / dz).signum()];
                    let half = (dr / dz).abs().atan();
                    (s.cone(foot, up, X, g.from[0], half), dz > 0.0)
                }
            };
            let mut round = Vec::new();
            round.extend(a.1.map(|e| (e[h], true)));
            round.push((sides[1 - h], true));
            round.extend(b.1.map(|e| (e[h], false)));
            round.push((sides[h], false));
            faces.push(s.face(surface, same, &round));
        }
    }
    faces
}
