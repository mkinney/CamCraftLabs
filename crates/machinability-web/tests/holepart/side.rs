//! A block whose side near x = 0 has any outline: leaning, stepped, with chamfers and rounds.
//! Provenance: our own code on `stepgen`.

use super::{Cut, Loop, Work};
use crate::stepgen::{P, X, Y, Z};

/// A piece of the outline from the point before it, seen along +y.
#[derive(Clone, Copy, Debug)]
pub enum Piece {
    Line([f64; 2]),
    /// A round about `middle` that bulges out.
    Round {
        to: [f64; 2],
        middle: [f64; 2],
    },
}

impl Piece {
    pub fn to(&self) -> [f64; 2] {
        match *self {
            Piece::Line(to) | Piece::Round { to, .. } => to,
        }
    }
}

/// The STEP text of the block up to x = `size[0]`: the outline goes from (`start`, 0) up to the top.
pub fn sided(size: P, start: f64, outline: &[Piece], cuts: &[Cut]) -> String {
    let mut w = Work::new(0.0);
    for c in cuts {
        w.cut(c, size);
    }
    w.outlined(size, start, outline);
    w.s.text(&w.faces)
}

impl Work {
    /// A flat face with the loops of the cuts in it.
    pub(super) fn side(&mut self, surface: usize, outer: Loop, inner: &[Loop]) {
        let loops: Vec<&[(usize, bool)]> = std::iter::once(&outer)
            .chain(inner)
            .map(Vec::as_slice)
            .collect();
        let face = self.s.face_with_holes(surface, true, &loops);
        self.faces.push(face);
    }

    pub(super) fn outlined(&mut self, size: P, start: f64, outline: &[Piece]) {
        let [l, wide, h] = size;
        let mut line = vec![[start, 0.0]];
        line.extend(outline.iter().map(Piece::to));
        let up = outline.len();
        line.extend([[l, h], [l, 0.0]]);
        let n = line.len();
        let s = &mut self.s;
        let v = [0.0, wide].map(|y| {
            let all = line.iter().map(|p| s.vertex([p[0], y, p[1]]));
            all.collect::<Vec<_>>()
        });
        let ring = [0, 1].map(|k| {
            let y = [0.0, wide][k];
            let all = (0..n).map(|i| match outline.get(i) {
                Some(Piece::Round { to, middle: m }) => {
                    let r = (to[0] - m[0]).hypot(to[1] - m[1]);
                    s.arc(v[k][i], v[k][i + 1], [m[0], y, m[1]], Y, Z, r)
                }
                _ => s.line(v[k][i], v[k][(i + 1) % n]),
            });
            all.collect::<Vec<_>>()
        });
        let deep: Vec<usize> = (0..n).map(|i| s.line(v[0][i], v[1][i])).collect();
        let strip = |i: usize| -> Loop {
            vec![
                (ring[0][i], false),
                (deep[i], true),
                (ring[1][i], true),
                (deep[(i + 1) % n], false),
            ]
        };
        // The outline and the far side; the top and the bottom come last, with their holes.
        for i in (0..up).chain([up + 1]) {
            let (a, b) = (line[i], line[(i + 1) % n]);
            let surface = match outline.get(i) {
                Some(Piece::Round { to, middle: m }) => {
                    let r = (to[0] - m[0]).hypot(to[1] - m[1]);
                    s.cylinder([m[0], 0.0, m[1]], Y, Z, r)
                }
                _ => {
                    let (x, z) = (b[0] - a[0], b[1] - a[1]);
                    let far = x.hypot(z);
                    s.plane(v[0][i].1, [-z / far, 0.0, x / far], Y)
                }
            };
            self.faces.push(s.face(surface, true, &strip(i)));
        }
        for (k, normal) in [(0, [0.0, -1.0, 0.0]), (1, Y)] {
            let surface = s.plane(v[k][0].1, normal, X);
            let round: Loop = ring[k].iter().map(|e| (*e, true)).collect();
            let turned: Loop = round.iter().rev().map(|e| (e.0, false)).collect();
            let round = if k == 0 { round } else { turned };
            self.faces.push(s.face(surface, true, &round));
        }
        self.ends([[0.0; 3], [0.0, 0.0, h]], [strip(up + 2), strip(up)]);
    }
}
