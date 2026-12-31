//! A round post whose top edge is rounded, about Z, with each round face in one piece as a CAD
//! program writes it: a seam, and circles from the seam round to it. Provenance: our own test
//! geometry; the entities are those of ISO 10303-42.

use super::{P, Step, X, Z};

/// The STEP text of a post of diameter `d`, `high` tall, with its top edge rounded by `r`.
pub fn post(d: f64, high: f64, r: f64) -> String {
    let mut s = Step::new();
    let (big, low) = (d / 2.0, high - r);
    let flat = big - r;
    let up = |z: f64| [0.0, 0.0, z];
    let down: P = [0.0, 0.0, -1.0];
    let foot = s.vertex([big, 0.0, 0.0]);
    let side = s.vertex([big, 0.0, low]);
    let rim = s.vertex([flat, 0.0, high]);
    let circle = [
        s.arc(foot, foot, up(0.0), Z, X, big),
        s.arc(side, side, up(low), Z, X, big),
        s.arc(rim, rim, up(high), Z, X, flat),
    ];
    let straight = s.line(foot, side);
    let bend = s.arc(side, rim, [flat, 0.0, low], [0.0, -1.0, 0.0], X, r);
    let wall = s.cylinder(up(0.0), Z, X, big);
    let tube = s.torus(up(low), Z, X, flat, r);
    let floor = s.plane(up(0.0), down, X);
    let lid = s.plane(up(high), Z, X);
    let band =
        |a: usize, seam: usize, b: usize| [(a, true), (seam, true), (b, false), (seam, false)];
    let faces = [
        s.face(wall, true, &band(circle[0], straight, circle[1])),
        s.face(tube, true, &band(circle[1], bend, circle[2])),
        s.face(floor, true, &[(circle[0], false)]),
        s.face(lid, true, &[(circle[2], true)]),
    ];
    s.text(&faces)
}
