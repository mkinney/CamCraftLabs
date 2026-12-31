//! A block whose top slopes, with an upright bore through that top, and a round bar whose top edge is
//! round (a torus). Provenance: our own code on `stepgen`.

use super::{Bore, Cut, Loop, Vertex, Work, band, bore::Frame, ring};
use crate::stepgen::{P, X, Y, Z};

/// The block: its size along X and Y, the height of its top at x = 0, and the slope of the top
/// (degrees), which rises along +x.
#[derive(Clone, Copy, Debug)]
pub struct Slope {
    pub size: [f64; 2],
    pub low: f64,
    pub degrees: f64,
}

impl Slope {
    /// The height of the top.
    pub fn top(&self, x: f64) -> f64 {
        self.low + x * self.degrees.to_radians().tan()
    }
}

/// The STEP text of the block. The bore goes up from its end: its depths are heights, and the last
/// part of its wall goes on to where the block ends.
pub fn sloped(block: Slope, at: [f64; 2], bore: &Bore) -> String {
    let mut w = Work::new(0.0);
    let [.., [t0, r0], [t1, r1]] = bore.wall[..] else {
        return String::new();
    };
    let (grows, tan) = ((r1 - r0) / (t1 - t0), block.degrees.to_radians().tan());
    // Where the line of the wall at the angle `a` meets the top.
    let point = move |a: f64| -> P {
        let (sin, cos) = a.sin_cos();
        let x = at[0] + (r0 - t0 * grows) * cos;
        let z = block.top(x) / (1.0 - grows * cos * tan);
        let r = r0 + (z - t0) * grows;
        [at[0] + r * cos, at[1] + r * sin, z]
    };
    let along = move |a: f64| {
        let (p, q) = (point(a - 1e-5), point(a + 1e-5));
        [0, 1, 2].map(|k| (q[k] - p[k]) / 2e-5)
    };
    let mouth: (Loop, Vertex) = w.mouth(&point, &along);
    let o = [at[0], at[1], 0.0];
    let through = w.bore(Frame { o, out: Z, x: X }, bore, mouth.clone());
    let top: Loop = mouth.0.iter().rev().map(|e| (e.0, !e.1)).collect();
    w.wedge(block, &top, through.as_ref());
    w.s.text(&w.faces)
}

/// The STEP text of a cone about Z, `r` at its bottom and at its top, `high` high, with an upright
/// through bore at (-`x`, 0), away from the seam, that comes out in its round side. The last part of the bore is a cylinder.
pub fn on_a_cone(r: [f64; 2], high: f64, x: f64, bore: &Bore) -> String {
    let mut w = Work::new(r[0]);
    let hole = bore.wall[bore.wall.len() - 1][1];
    let point = move |a: f64| -> P {
        let (px, py) = (hole * a.cos() - x, hole * a.sin());
        [px, py, (r[0] - px.hypot(py)) * high / (r[0] - r[1])]
    };
    let along = move |a: f64| {
        let (p, q) = (point(a - 1e-5), point(a + 1e-5));
        [0, 1, 2].map(|k| (q[k] - p[k]) / 2e-5)
    };
    let mouth: (Loop, Vertex) = w.mouth(&point, &along);
    let o = [-x, 0.0, 0.0];
    let through = w.bore(Frame { o, out: Z, x: X }, bore, mouth.clone());
    w.skin
        .push(mouth.0.iter().rev().map(|e| (e.0, !e.1)).collect());
    w.bottom.extend(through);
    w.round(r, high);
    w.s.text(&w.faces)
}

/// The STEP text of a round bar about Z, radius `r`, whose top edge is round with the radius `edge`.
pub fn round_edged(r: f64, high: f64, edge: f64, cuts: &[Cut]) -> String {
    let mut w = Work::new(r);
    for c in cuts {
        w.cut(c, [0.0, 0.0, high]);
    }
    let at = |z: f64| [0.0, 0.0, z];
    let levels = [(0.0, r), (high - edge, r), (high, r - edge)];
    let rings = levels.map(|(z, r)| ring(&mut w.s, at(z), Z, X, r));
    let wall = band(
        &mut w.s,
        (at(0.0), r),
        (at(high - edge), r),
        [rings[0], rings[1]],
        false,
    );
    w.faces.push(wall);
    let middle = [r - edge, 0.0, high - edge];
    let seam =
        w.s.arc(rings[1].1, rings[2].1, middle, [0.0, -1.0, 0.0], X, edge);
    let torus = w.s.torus(at(high - edge), Z, X, r - edge, edge);
    let round = [
        (rings[1].0, true),
        (seam, true),
        (rings[2].0, false),
        (seam, false),
    ];
    let face = w.s.face(torus, true, &round);
    w.faces.push(face);
    w.ends(
        [at(0.0), at(high)],
        [vec![(rings[0].0, false)], vec![(rings[2].0, true)]],
    );
    w.s.text(&w.faces)
}

impl Work {
    /// The outside of the block, with the loop of the bore in its top and in its bottom.
    fn wedge(&mut self, block: Slope, top: &Loop, bottom: Option<&Loop>) {
        let ([l, wide], s) = (block.size, &mut self.s);
        // Seen along +y (x to the right, z up) this runs clockwise.
        let line = [
            [0.0, 0.0],
            [0.0, block.top(0.0)],
            [l, block.top(l)],
            [l, 0.0],
        ];
        let v = [0.0, wide].map(|y| line.map(|p| s.vertex([p[0], y, p[1]])));
        let edges = [0, 1].map(|k| [0, 1, 2, 3].map(|i| s.line(v[k][i], v[k][(i + 1) % 4])));
        let deep = [0, 1, 2, 3].map(|i| s.line(v[0][i], v[1][i]));
        let (sin, cos) = block.degrees.to_radians().sin_cos();
        let normals = [[-1.0, 0.0, 0.0], [-sin, 0.0, cos], X, [0.0, 0.0, -1.0]];
        for (i, normal) in normals.into_iter().enumerate() {
            let outer: Loop = vec![
                (edges[0][i], false),
                (deep[i], true),
                (edges[1][i], true),
                (deep[(i + 1) % 4], false),
            ];
            let inner: Option<&Loop> = match i {
                1 => Some(top),
                3 => bottom,
                _ => None,
            };
            let loops: Vec<&[(usize, bool)]> = std::iter::once(&outer)
                .chain(inner)
                .map(Vec::as_slice)
                .collect();
            let plane = s.plane(v[0][i].1, normal, Y);
            self.faces.push(s.face_with_holes(plane, true, &loops));
        }
        for (k, normal) in [(0, [0.0, -1.0, 0.0]), (1, Y)] {
            let plane = s.plane(v[k][0].1, normal, X);
            let round: Loop = edges[k].iter().map(|e| (*e, true)).collect();
            let turned: Loop = round.iter().rev().map(|e| (e.0, false)).collect();
            let face = s.face(plane, true, if k == 0 { &round } else { &turned });
            self.faces.push(face);
        }
    }
}
