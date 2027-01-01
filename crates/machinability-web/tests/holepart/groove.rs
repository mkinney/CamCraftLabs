//! A block with grooves along Y in its top, and an upright hole from its bottom that comes out in a
//! round one (CamCraftLabs#1686). Provenance: our own code on `stepgen`.

use super::bore::{Frame, back};
use super::{Bore, Loop, Work};
use crate::stepgen::{P, X, Y, Z};

/// A piece of the outline of the top from the point (x, z) before it, towards +x.
#[derive(Clone, Copy, Debug)]
pub enum Top {
    Line([f64; 2]),
    /// A round groove of this radius about `middle`, open upwards.
    Hollow {
        to: [f64; 2],
        middle: [f64; 2],
        r: f64,
    },
}

#[derive(Clone, Debug)]
pub struct Grooved {
    /// The length along X and along Y.
    pub size: [f64; 2],
    /// The top from (0, `high`) on.
    pub high: f64,
    pub top: Vec<Top>,
    /// The hollow that the hole comes out in.
    pub into: usize,
    pub at: [f64; 2],
    /// Its depths are heights.
    pub bore: Bore,
}

/// The STEP text of the part.
pub fn grooved(g: &Grooved) -> String {
    let mut w = Work::new(0.0);
    let Top::Hollow { middle: m, r, .. } = g.top[g.into] else {
        return String::new();
    };
    let (at, hole) = (g.at, g.bore.wall[g.bore.wall.len() - 1][1]);
    let point = move |a: f64| -> P {
        let x = at[0] + hole * a.cos();
        let z = m[1] - (r * r - (x - m[0]).powi(2)).sqrt();
        [x, at[1] + hole * a.sin(), z]
    };
    let along = move |a: f64| {
        let (p, q) = (point(a - 1e-5), point(a + 1e-5));
        [0, 1, 2].map(|k| (q[k] - p[k]) / 2e-5)
    };
    let mouth = w.mouth(&point, &along);
    let o = [at[0], at[1], 0.0];
    let low = w.bore(Frame { o, out: Z, x: X }, &g.bore, mouth.clone());
    let mut line = vec![[0.0, 0.0], [0.0, g.high]];
    line.extend(g.top.iter().map(|t| match *t {
        Top::Line(to) | Top::Hollow { to, .. } => to,
    }));
    line.push([g.size[0], 0.0]);
    let n = line.len();
    let s = &mut w.s;
    let hollow = |i: usize| match i.checked_sub(1).and_then(|i| g.top.get(i)) {
        Some(Top::Hollow { middle, r, .. }) => Some((*middle, *r)),
        _ => None,
    };
    let depth = [0.0, g.size[1]];
    let v = depth.map(|y| {
        let all = line.iter().map(|p| s.vertex([p[0], y, p[1]]));
        all.collect::<Vec<_>>()
    });
    let down = Y.map(|x| -x);
    let ring = [0, 1].map(|k| {
        let edge = |i: usize| match hollow(i) {
            Some((m, r)) => s.arc(v[k][i], v[k][i + 1], [m[0], depth[k], m[1]], down, X, r),
            None => s.line(v[k][i], v[k][(i + 1) % n]),
        };
        (0..n).map(edge).collect::<Vec<_>>()
    });
    let deep: Vec<usize> = (0..n).map(|i| s.line(v[0][i], v[1][i])).collect();
    for i in 0..n {
        let (a, b) = (line[i], line[(i + 1) % n]);
        let (surface, same) = match hollow(i) {
            Some((m, r)) => (s.cylinder([m[0], 0.0, m[1]], Y, X, r), false),
            None => {
                let (x, z) = (b[0] - a[0], b[1] - a[1]);
                let far = x.hypot(z);
                (s.plane(v[0][i].1, [-z / far, 0.0, x / far], Y), true)
            }
        };
        let outer: Loop = vec![
            (ring[0][i], false),
            (deep[i], true),
            (ring[1][i], true),
            (deep[(i + 1) % n], false),
        ];
        let mut loops = vec![outer];
        if i == g.into + 1 {
            loops.push(back(&mouth.0));
        }
        if i == n - 1 {
            loops.extend(low.clone());
        }
        let loops: Vec<&[(usize, bool)]> = loops.iter().map(Vec::as_slice).collect();
        w.faces.push(s.face_with_holes(surface, same, &loops));
    }
    for (k, normal) in [(0, down), (1, Y)] {
        let surface = s.plane(v[k][0].1, normal, X);
        let round: Loop = ring[k].iter().map(|e| (*e, true)).collect();
        let round = if k == 0 { round } else { back(&round) };
        w.faces.push(s.face(surface, true, &round));
    }
    w.s.text(&w.faces)
}
